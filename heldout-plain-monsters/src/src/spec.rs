//! Sector and line specials (spec/08).
use crate::fixed::*;
use crate::game::*;
use crate::sound::Origin;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpecState {
    Active,
    /// thinker function NULL: kept in the list but not run
    Stasis,
    Removed,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DoorType {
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
#[derive(Clone, Copy, Debug)]
pub struct Door {
    pub typ: DoorType,
    pub sector: usize,
    pub topheight: i32,
    pub speed: i32,
    pub direction: i32,
    pub topwait: i32,
    pub topcountdown: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    pub typ: FloorType,
    pub crush: i32,
    pub sector: usize,
    pub direction: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: i32,
    pub speed: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Ceiling {
    pub typ: CeilingType,
    pub sector: usize,
    pub bottomheight: i32,
    pub topheight: i32,
    pub speed: i32,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_STASIS: i32 = 3;
#[derive(Clone, Copy, Debug)]
pub struct Plat {
    pub sector: usize,
    pub speed: i32,
    pub low: i32,
    pub high: i32,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub crush: i32,
    pub tag: i32,
    pub typ: PlatType,
}
#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash { sector: usize, count: i32, maxlight: i32, minlight: i32, maxtime: i32, mintime: i32 },
    Strobe { sector: usize, count: i32, minlight: i32, maxlight: i32, darktime: i32, brighttime: i32 },
    Glow { sector: usize, minlight: i32, maxlight: i32, direction: i32 },
    Flicker { sector: usize, count: i32, maxlight: i32, minlight: i32 },
}
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub state: SpecState,
    pub kind: Kind,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Button {
    pub line: usize,
    pub place: i32, // 0 top, 1 middle, 2 bottom
    pub texture: i32,
    pub timer: i32,
    pub soundorg: Option<usize>,
}
pub struct Anim {
    pub istexture: bool,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}
#[derive(Default)]
pub struct SpecGlobals {
    pub scrollers: Vec<usize>,
    pub ceilings: [Option<usize>; 30],
    pub plats: [Option<usize>; 30],
    pub buttons: [Button; 16],
    pub switches: Vec<i32>,
    pub anims: Vec<Anim>,
    pub timer: Option<i32>,
    /// -timer minutes / -avg
    pub timer_minutes: Option<i32>,
}

const VDOORSPEED: i32 = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: i32 = FRACUNIT;
const CEILSPEED: i32 = FRACUNIT;
const PLATSPEED: i32 = FRACUNIT;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;

#[derive(PartialEq, Clone, Copy)]
enum Res {
    Ok,
    Crushed,
    PastDest,
}

impl Game {
    // ------------------------------------------------------------ startup tables
    pub fn p_init_specials(&mut self) {
        let cutoff = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Commercial => 3,
            _ => 2,
        };
        for &(a, b, ep) in SWITCHES.iter() {
            if ep == 0 {
                break;
            }
            if ep <= cutoff {
                for n in [a, b] {
                    self.sp.switches.push(self.res.texture_num(n));
                }
            }
        }
        for &(istexture, end, start, speed) in ANIMDEFS.iter() {
            let (pic, base) = if istexture {
                if self.res.check_texture(start.as_bytes()) == -1 {
                    continue;
                }
                (self.res.texture_num(end), self.res.texture_num(start))
            } else {
                if self.wad.check(start) == -1 {
                    continue;
                }
                (self.res.flat_num(&self.wad, end.as_bytes()), self.res.flat_num(&self.wad, start.as_bytes()))
            };
            let numpics = pic - base + 1;
            if numpics < 2 {
                fatal(&format!("P_InitPicAnims: bad cycle from {start} to {end}"));
            }
            self.sp.anims.push(Anim { istexture, basepic: base, numpics, speed });
        }
    }

    // ------------------------------------------------------------ utilities
    /// The sector's lines, in line index order.
    fn slines(&self, s: usize) -> std::ops::Range<usize> {
        let s = &self.sectors[s];
        s.firstline..s.firstline + s.linecount
    }
    fn next_sector(&self, l: usize, s: usize) -> Option<usize> {
        let li = &self.lines[l];
        if li.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if li.front == Some(s) { li.back } else { li.front }
    }
    fn neighbours(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.slines(s).filter_map(move |i| self.next_sector(self.sec_lines[i], s)).map(|o| &self.sectors[o])
    }
    fn lowest_floor(&self, s: usize) -> i32 {
        self.neighbours(s).fold(self.sectors[s].floorheight, |a, o| a.min(o.floorheight))
    }
    fn highest_floor(&self, s: usize) -> i32 {
        self.neighbours(s).fold(-500 * FRACUNIT, |a, o| a.max(o.floorheight))
    }
    fn next_highest_floor(&self, s: usize, current: i32) -> i32 {
        let mut height = current;
        let mut list: Vec<i32> = vec![];
        for o in self.neighbours(s) {
            if o.floorheight > height {
                match list.len() {
                    21 => height = o.floorheight,
                    22 => fatal("Sector with more than 22 adjoining sectors"),
                    _ => {}
                }
                list.push(o.floorheight);
            }
        }
        list.into_iter().min().unwrap_or(if self.version < Version::V15 { 0 } else { current })
    }
    fn lowest_ceiling(&self, s: usize) -> i32 {
        self.neighbours(s).fold(MAXINT, |a, o| a.min(o.ceilingheight))
    }
    fn highest_ceiling(&self, s: usize) -> i32 {
        self.neighbours(s).fold(0, |a, o| a.max(o.ceilingheight))
    }
    fn min_light(&self, s: usize, max: i32) -> i32 {
        self.neighbours(s).fold(max, |a, o| a.min(o.lightlevel))
    }
    fn next_tagged(&self, tag: i32, after: i32) -> Option<usize> {
        ((after + 1) as usize..self.sectors.len()).find(|&i| self.sectors[i].tag == tag)
    }
    fn tagged(&self, tag: i32) -> Vec<usize> {
        (0..self.sectors.len()).filter(|&i| self.sectors[i].tag == tag).collect()
    }
    fn sector_sound(&mut self, s: usize, sfx: i32) {
        self.s_start_sound(Origin::Sector(s), sfx);
    }
    fn add_spec(&mut self, kind: Kind) -> usize {
        self.specs.push(Spec { state: SpecState::Active, kind });
        let id = self.specs.len() - 1;
        self.thinkers.push(Thinker::Spec(id));
        id
    }
    fn add_mover(&mut self, s: usize, kind: Kind) -> usize {
        let id = self.add_spec(kind);
        self.sectors[s].specialdata = Some(id);
        id
    }
    fn end_mover(&mut self, id: usize, s: usize) {
        self.sectors[s].specialdata = None;
        self.specs[id].state = SpecState::Removed;
    }

    // ------------------------------------------------------------ thinkers
    pub fn run_spec(&mut self, id: usize) {
        // Movers work on a copy: nothing they call changes the thinker itself.
        match self.specs[id].kind {
            Kind::Door(d) => self.t_vertical_door(id, d),
            Kind::Floor(f) => self.t_move_floor(id, f),
            Kind::Ceiling(c) => self.t_move_ceiling(id, c),
            Kind::Plat(p) => self.t_plat_raise(id, p),
            Kind::Flash { sector, mut count, maxlight, minlight, maxtime, mintime } => {
                count -= 1;
                if count == 0 {
                    if self.sectors[sector].lightlevel == maxlight {
                        self.sectors[sector].lightlevel = minlight;
                        count = (self.p_random() & mintime) + 1;
                    } else {
                        self.sectors[sector].lightlevel = maxlight;
                        count = (self.p_random() & maxtime) + 1;
                    }
                }
                self.specs[id].kind = Kind::Flash { sector, count, maxlight, minlight, maxtime, mintime };
            }
            Kind::Strobe { sector, mut count, minlight, maxlight, darktime, brighttime } => {
                count -= 1;
                if count == 0 {
                    let l = &mut self.sectors[sector].lightlevel;
                    if *l == minlight {
                        *l = maxlight;
                        count = brighttime;
                    } else {
                        *l = minlight;
                        count = darktime;
                    }
                }
                self.specs[id].kind = Kind::Strobe { sector, count, minlight, maxlight, darktime, brighttime };
            }
            Kind::Glow { sector, minlight, maxlight, mut direction } => {
                let l = &mut self.sectors[sector].lightlevel;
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
                self.specs[id].kind = Kind::Glow { sector, minlight, maxlight, direction };
            }
            Kind::Flicker { sector, mut count, maxlight, minlight } => {
                count -= 1;
                if count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let l = &mut self.sectors[sector].lightlevel;
                    *l = if *l - amount < minlight { minlight } else { maxlight - amount };
                    count = 4;
                }
                self.specs[id].kind = Kind::Flicker { sector, count, maxlight, minlight };
            }
        }
    }

    fn set_plane(&mut self, s: usize, ceiling: bool, h: i32) {
        if ceiling {
            self.sectors[s].ceilingheight = h;
        } else {
            self.sectors[s].floorheight = h;
        }
    }
    fn t_move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Res {
        let last = if ceiling { self.sectors[s].ceilingheight } else { self.sectors[s].floorheight };
        let (past, next) = match dir {
            -1 => (last - speed < dest, last - speed),
            1 => (last + speed > dest, last + speed),
            _ => return Res::Ok,
        };
        self.set_plane(s, ceiling, if past { dest } else { next });
        let blocked = self.p_change_sector(s, crush);
        if past {
            if blocked {
                self.set_plane(s, ceiling, last);
                self.p_change_sector(s, crush);
            }
            return Res::PastDest;
        }
        if ceiling && dir == 1 {
            return Res::Ok;
        }
        if blocked {
            // Floors going down always back off; the other two keep going when crushing.
            if crush == 1 && (ceiling || dir == 1) {
                return Res::Crushed;
            }
            self.set_plane(s, ceiling, last);
            self.p_change_sector(s, crush);
            return Res::Crushed;
        }
        Res::Ok
    }

    // ------------------------------------------------------------ doors
    fn t_vertical_door(&mut self, id: usize, mut d: Door) {
        use DoorType::*;
        let s = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        BlazeRaise => {
                            d.direction = -1;
                            self.sector_sound(s, SFX_BDCLS);
                        }
                        Normal => {
                            d.direction = -1;
                            self.sector_sound(s, SFX_DORCLS);
                        }
                        Close30ThenOpen => {
                            d.direction = 1;
                            self.sector_sound(s, SFX_DOROPN);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == RaiseIn5Mins {
                    d.direction = 1;
                    d.typ = Normal;
                    self.sector_sound(s, SFX_DOROPN);
                }
            }
            -1 => {
                let dest = self.sectors[s].floorheight;
                match self.t_move_plane(s, d.speed, dest, 0, true, -1) {
                    Res::PastDest => match d.typ {
                        BlazeRaise | BlazeClose => {
                            self.end_mover(id, s);
                            self.sector_sound(s, SFX_BDCLS);
                        }
                        Normal | Close => self.end_mover(id, s),
                        Close30ThenOpen => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    },
                    Res::Crushed if d.typ != BlazeClose && d.typ != Close => {
                        d.direction = 1;
                        self.sector_sound(s, SFX_DOROPN);
                    }
                    _ => {}
                }
            }
            1 => {
                if self.t_move_plane(s, d.speed, d.topheight, 0, true, 1) == Res::PastDest {
                    match d.typ {
                        BlazeRaise | Normal => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        Close30ThenOpen | BlazeOpen | Open => self.end_mover(id, s),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        self.specs[id].kind = Kind::Door(d);
    }
    pub fn ev_do_door_tag(&mut self, tag: i32, typ: DoorType) -> bool {
        use DoorType::*;
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let ceil = self.sectors[s].ceilingheight;
            let top = if typ == Close30ThenOpen { ceil } else { self.lowest_ceiling(s) - 4 * FRACUNIT };
            let (dir, blaze) = match typ {
                BlazeClose => (-1, true),
                Close | Close30ThenOpen => (-1, false),
                BlazeRaise | BlazeOpen => (1, true),
                _ => (1, false),
            };
            let d = Door {
                typ,
                sector: s,
                topheight: top,
                speed: if blaze { VDOORSPEED * 4 } else { VDOORSPEED },
                direction: dir,
                topwait: VDOORWAIT,
                topcountdown: 0,
            };
            self.add_mover(s, Kind::Door(d));
            if dir == -1 {
                self.sector_sound(s, if blaze { SFX_BDCLS } else { SFX_DORCLS });
            } else if top != ceil {
                self.sector_sound(s, if blaze { SFX_BDOPN } else { SFX_DOROPN });
            }
        }
        rtn
    }
    fn ev_do_door(&mut self, l: usize, typ: DoorType) -> bool {
        self.ev_do_door_tag(self.lines[l].tag, typ)
    }
    /// color: 0 blue, 1 yellow, 2 red
    fn has_key(&mut self, p: usize, color: usize, msg: &str) -> bool {
        if self.players[p].cards[color] || self.players[p].cards[color + 3] {
            return true;
        }
        self.players[p].message = Some(self.string(msg));
        self.s_start_sound(Origin::None, SFX_OOF);
        false
    }
    fn ev_do_locked_door(&mut self, l: usize, typ: DoorType, mo: Mo) -> bool {
        let Some(p) = self.mobjs[mo].player else { return false };
        let ok = match self.lines[l].special {
            99 | 133 => self.has_key(p, 0, "PD_BLUEO"),
            134 | 135 => self.has_key(p, 2, "PD_REDO"),
            136 | 137 => self.has_key(p, 1, "PD_YELLOWO"),
            _ => true,
        };
        ok && self.ev_do_door(l, typ)
    }
    fn ev_vertical_door(&mut self, l: usize, mo: Mo) {
        let player = self.mobjs[mo].player;
        let special = self.lines[l].special;
        let key = match special {
            26 | 32 => Some((0, "PD_BLUEK")),
            27 | 34 => Some((1, "PD_YELLOWK")),
            28 | 33 => Some((2, "PD_REDK")),
            _ => None,
        };
        if let Some((c, msg)) = key {
            let Some(p) = player else { return };
            if !self.has_key(p, c, msg) {
                return;
            }
        }
        let Some(s) = self.lines[l].back else { fatal("EV_VerticalDoor: one-sided door line") };
        if let Some(id) = self.sectors[s].specialdata {
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                // Whatever mover it is, the field at door->direction's offset is used.
                let dir = match &mut self.specs[id].kind {
                    Kind::Door(d) => &mut d.direction,
                    Kind::Ceiling(c) => &mut c.speed,
                    Kind::Floor(f) => &mut f.newspecial,
                    Kind::Plat(p) => &mut p.wait,
                    _ => return,
                };
                if *dir == -1 {
                    *dir = 1;
                } else if player.is_some() {
                    *dir = -1;
                }
                return;
            }
        }
        self.sector_sound(s, if matches!(special, 117 | 118) { SFX_BDOPN } else { SFX_DOROPN });
        let (typ, speed) = match special {
            31..=34 => (DoorType::Open, VDOORSPEED),
            117 => (DoorType::BlazeRaise, VDOORSPEED * 4),
            118 => (DoorType::BlazeOpen, VDOORSPEED * 4),
            _ => (DoorType::Normal, VDOORSPEED),
        };
        if matches!(special, 31..=34 | 118) {
            self.lines[l].special = 0;
        }
        let topheight = self.lowest_ceiling(s) - 4 * FRACUNIT;
        self.add_mover(s, Kind::Door(Door { typ, sector: s, topheight, speed, direction: 1, topwait: VDOORWAIT, topcountdown: 0 }));
    }

    // ------------------------------------------------------------ floors
    fn t_move_floor(&mut self, id: usize, f: Floor) {
        let s = f.sector;
        let res = self.t_move_plane(s, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sector_sound(s, SFX_STNMOV);
        }
        if res == Res::PastDest {
            if (f.direction == 1 && f.typ == FloorType::DonutRaise) || (f.direction == -1 && f.typ == FloorType::LowerAndChange) {
                self.sectors[s].special = f.newspecial;
                self.sectors[s].floorpic = f.texture;
            }
            self.end_mover(id, s);
            if self.version > Version::V12 {
                self.sector_sound(s, SFX_PSTOP);
            }
        }
    }
    pub fn ev_do_floor_tag(&mut self, tag: i32, line: Option<usize>, typ: FloorType) -> bool {
        use FloorType::*;
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let floor = self.sectors[s].floorheight;
            let mut f = Floor {
                typ,
                crush: 0,
                sector: s,
                direction: 1,
                newspecial: 0,
                texture: 0,
                floordestheight: 0,
                speed: FLOORSPEED,
            };
            match typ {
                LowerFloor | DonutRaise => {
                    f.direction = -1;
                    f.floordestheight = self.highest_floor(s);
                }
                LowerFloorToLowest => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(s);
                }
                TurboLower => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.highest_floor(s);
                    if self.version <= Version::V12 || f.floordestheight != floor {
                        f.floordestheight += 8 * FRACUNIT;
                    }
                }
                RaiseFloor | RaiseFloorCrush => {
                    f.floordestheight = self.lowest_ceiling(s).min(self.sectors[s].ceilingheight);
                    if typ == RaiseFloorCrush {
                        f.crush = 1;
                        f.floordestheight -= 8 * FRACUNIT;
                    }
                }
                RaiseFloorTurbo => {
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.next_highest_floor(s, floor);
                }
                RaiseFloorToNearest => f.floordestheight = self.next_highest_floor(s, floor),
                RaiseFloor24 => f.floordestheight = floor + 24 * FRACUNIT,
                RaiseFloor512 => f.floordestheight = floor + 512 * FRACUNIT,
                RaiseFloor24AndChange => {
                    f.floordestheight = floor + 24 * FRACUNIT;
                    if let Some(src) = line.and_then(|l| self.lines[l].front) {
                        self.sectors[s].floorpic = self.sectors[src].floorpic;
                        self.sectors[s].special = self.sectors[src].special;
                    }
                }
                RaiseToTexture => {
                    let mut min = MAXINT;
                    for i in self.slines(s) {
                        let li = &self.lines[self.sec_lines[i]];
                        if li.flags & ML_TWOSIDED != 0 {
                            for n in li.sidenum {
                                if n >= 0 && self.sides[n as usize].bottomtexture >= 0 {
                                    min = min.min(self.res.textureheight[self.sides[n as usize].bottomtexture as usize]);
                                }
                            }
                        }
                    }
                    f.floordestheight = floor + min;
                }
                LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(s);
                    f.texture = self.sectors[s].floorpic;
                    let first = self.sectors[s].firstline;
                    let mut cur = s;
                    let mut i = 0;
                    // The bound follows the sector examined last; the index may run into the
                    // following sectors' part of the shared line buffer.
                    while i < self.sectors[cur].linecount && first + i < self.sec_lines.len() {
                        let li = &self.lines[self.sec_lines[first + i]];
                        if li.flags & ML_TWOSIDED != 0 {
                            cur = if li.front == Some(s) { li.back.unwrap() } else { li.front.unwrap() };
                            let c = &self.sectors[cur];
                            if self.version < Version::V15 || c.floorheight == f.floordestheight {
                                f.texture = c.floorpic;
                                f.newspecial = c.special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
            }
            self.add_mover(s, Kind::Floor(f));
        }
        rtn
    }
    fn ev_do_floor(&mut self, l: usize, typ: FloorType) -> bool {
        self.ev_do_floor_tag(self.lines[l].tag, Some(l), typ)
    }
    fn ev_build_stairs(&mut self, l: usize, turbo: bool) -> bool {
        let (speed, size) =
            if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let tag = self.lines[l].tag;
        let mut secnum = -1;
        let mut rtn = false;
        while let Some(start) = self.next_tagged(tag, secnum) {
            secnum = start as i32;
            let mut s = start;
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let step = |s: usize, h: i32| {
                Kind::Floor(Floor {
                    typ: FloorType::LowerFloor,
                    crush: 10,
                    sector: s,
                    direction: 1,
                    newspecial: 0,
                    texture: 0,
                    floordestheight: h,
                    speed,
                })
            };
            let mut height = self.sectors[s].floorheight + size;
            self.add_mover(s, step(s, height));
            let texture = self.sectors[s].floorpic;
            loop {
                let mut ok = false;
                for i in self.slines(s) {
                    let li = &self.lines[self.sec_lines[i]];
                    if li.flags & ML_TWOSIDED == 0 || li.front != Some(s) {
                        continue;
                    }
                    let Some(t) = li.back else { continue };
                    if self.sectors[t].floorpic != texture {
                        continue;
                    }
                    height += size;
                    if self.sectors[t].specialdata.is_some() {
                        continue;
                    }
                    s = t;
                    secnum = t as i32;
                    self.add_mover(s, step(s, height));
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
    fn ev_do_donut(&mut self, l: usize) -> bool {
        let mut rtn = false;
        for s1 in self.tagged(self.lines[l].tag) {
            if self.sectors[s1].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let Some(s2) = self.slines(s1).next().and_then(|i| self.next_sector(self.sec_lines[i], s1)) else { continue };
            for i in self.slines(s2) {
                let back = self.lines[self.sec_lines[i]].back;
                if back == Some(s1) {
                    continue;
                }
                // One-sided ring line: undefined in the original, treated as "no donut".
                let Some(s3) = back else { break };
                let (pic, h) = (self.sectors[s3].floorpic, self.sectors[s3].floorheight);
                let ring = Floor {
                    typ: FloorType::DonutRaise,
                    crush: 0,
                    sector: s2,
                    direction: 1,
                    newspecial: 0,
                    texture: pic,
                    floordestheight: h,
                    speed: FLOORSPEED / 2,
                };
                self.add_mover(s2, Kind::Floor(ring));
                let hole = Floor { typ: FloorType::LowerFloor, sector: s1, direction: -1, texture: 0, ..ring };
                self.add_mover(s1, Kind::Floor(hole));
                break;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ ceilings
    fn t_move_ceiling(&mut self, id: usize, mut c: Ceiling) {
        use CeilingType::*;
        let s = c.sector;
        if c.direction != 1 && c.direction != -1 {
            return;
        }
        let up = c.direction == 1;
        let res = self.t_move_plane(s, c.speed, if up { c.topheight } else { c.bottomheight }, if up { 0 } else { c.crush }, true, c.direction);
        if self.leveltime & 7 == 0 && c.typ != SilentCrushAndRaise {
            self.sector_sound(s, SFX_STNMOV);
        }
        let mut remove = false;
        if res == Res::PastDest {
            if c.typ == SilentCrushAndRaise {
                self.sector_sound(s, SFX_PSTOP);
            }
            if up {
                match c.typ {
                    RaiseToHighest => remove = true,
                    SilentCrushAndRaise | FastCrushAndRaise | CrushAndRaise => c.direction = -1,
                    _ => {}
                }
            } else {
                match c.typ {
                    SilentCrushAndRaise | CrushAndRaise => {
                        c.speed = CEILSPEED;
                        c.direction = 1;
                    }
                    FastCrushAndRaise => c.direction = 1,
                    LowerAndCrush | LowerToFloor => remove = true,
                    _ => {}
                }
            }
        } else if res == Res::Crushed && !up && matches!(c.typ, SilentCrushAndRaise | CrushAndRaise | LowerAndCrush) {
            c.speed = CEILSPEED / 8;
        }
        self.specs[id].kind = Kind::Ceiling(c);
        if remove {
            if let Some(slot) = self.sp.ceilings.iter().position(|&x| x == Some(id)) {
                self.sp.ceilings[slot] = None;
                self.end_mover(id, s);
            }
        }
    }
    fn ceiling_mut(&mut self, id: usize) -> &mut Ceiling {
        match &mut self.specs[id].kind {
            Kind::Ceiling(c) => c,
            _ => unreachable!(),
        }
    }
    fn ev_do_ceiling(&mut self, l: usize, typ: CeilingType) -> bool {
        use CeilingType::*;
        let tag = self.lines[l].tag;
        if matches!(typ, FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise) {
            for id in self.sp.ceilings.into_iter().flatten() {
                let c = self.ceiling_mut(id);
                if c.tag == tag && c.direction == 0 {
                    c.direction = c.olddirection;
                    self.specs[id].state = SpecState::Active;
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let (fl, ce) = (self.sectors[s].floorheight, self.sectors[s].ceilingheight);
            let mut c = Ceiling {
                typ,
                sector: s,
                bottomheight: 0,
                topheight: 0,
                speed: CEILSPEED,
                crush: 0,
                direction: -1,
                tag: self.sectors[s].tag,
                olddirection: 0,
            };
            match typ {
                FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise => {
                    c.crush = 1;
                    c.topheight = ce;
                    c.bottomheight = fl + 8 * FRACUNIT;
                    if typ == FastCrushAndRaise {
                        c.speed = CEILSPEED * 2;
                    }
                }
                LowerAndCrush => c.bottomheight = fl + 8 * FRACUNIT,
                LowerToFloor => c.bottomheight = fl,
                RaiseToHighest => {
                    c.topheight = self.highest_ceiling(s);
                    c.direction = 1;
                }
            }
            let id = self.add_mover(s, Kind::Ceiling(c));
            if let Some(slot) = self.sp.ceilings.iter_mut().find(|x| x.is_none()) {
                *slot = Some(id);
            }
        }
        rtn
    }
    fn ev_ceiling_crush_stop(&mut self, l: usize) -> bool {
        let tag = self.lines[l].tag;
        let mut rtn = false;
        for id in self.sp.ceilings.into_iter().flatten() {
            let c = self.ceiling_mut(id);
            if c.tag == tag && c.direction != 0 {
                c.olddirection = c.direction;
                c.direction = 0;
                self.specs[id].state = SpecState::Stasis;
                rtn = true;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ plats
    fn t_plat_raise(&mut self, id: usize, mut p: Plat) {
        use PlatType::*;
        let s = p.sector;
        let mut remove = false;
        match p.status {
            PLAT_UP => {
                let res = self.t_move_plane(s, p.speed, p.high, p.crush, false, 1);
                if matches!(p.typ, RaiseAndChange | RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                    self.sector_sound(s, SFX_STNMOV);
                }
                if res == Res::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.sector_sound(s, SFX_PSTART);
                } else if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sector_sound(s, SFX_PSTOP);
                    remove = match p.typ {
                        BlazeDWUS | DownWaitUpStay | RaiseAndChange => true,
                        RaiseToNearestAndChange => self.version > Version::V12,
                        PerpetualRaise => false,
                    };
                }
            }
            PLAT_DOWN => {
                if self.t_move_plane(s, p.speed, p.low, 0, false, -1) == Res::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sector_sound(s, SFX_PSTOP);
                }
            }
            PLAT_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[s].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                    self.sector_sound(s, SFX_PSTART);
                }
            }
            _ => {}
        }
        self.specs[id].kind = Kind::Plat(p);
        if remove {
            let Some(slot) = self.sp.plats.iter().position(|&x| x == Some(id)) else { fatal("P_RemoveActivePlat: can't find plat!") };
            self.sp.plats[slot] = None;
            self.end_mover(id, s);
        }
    }
    fn plat_mut(&mut self, id: usize) -> &mut Plat {
        match &mut self.specs[id].kind {
            Kind::Plat(p) => p,
            _ => unreachable!(),
        }
    }
    fn ev_do_plat(&mut self, l: usize, typ: PlatType, amount: i32) -> bool {
        use PlatType::*;
        let tag = self.lines[l].tag;
        if typ == PerpetualRaise {
            for id in self.sp.plats.into_iter().flatten() {
                let p = self.plat_mut(id);
                if p.tag == tag && p.status == PLAT_STASIS {
                    p.status = p.oldstatus;
                    self.specs[id].state = SpecState::Active;
                }
            }
        }
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.sectors[s].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let floor = self.sectors[s].floorheight;
            let mut p = Plat {
                sector: s,
                speed: PLATSPEED,
                low: 0,
                high: floor,
                wait: 0,
                count: 0,
                status: PLAT_UP,
                oldstatus: 0,
                crush: 0,
                tag,
                typ,
            };
            let srcpic = self.lines[l].front.map(|f| self.sectors[f].floorpic);
            let mut sound = SFX_PSTART;
            match typ {
                RaiseToNearestAndChange | RaiseAndChange => {
                    p.speed = PLATSPEED / 2;
                    if let Some(pic) = srcpic {
                        self.sectors[s].floorpic = pic;
                    }
                    if typ == RaiseToNearestAndChange {
                        p.high = self.next_highest_floor(s, floor);
                        self.sectors[s].special = 0;
                    } else {
                        p.high = floor + amount * FRACUNIT;
                    }
                    sound = SFX_STNMOV;
                }
                DownWaitUpStay | BlazeDWUS => {
                    p.speed = PLATSPEED * if typ == BlazeDWUS { 8 } else { 4 };
                    p.low = self.lowest_floor(s).min(floor);
                    p.wait = 105;
                    p.status = PLAT_DOWN;
                }
                PerpetualRaise => {
                    p.low = self.lowest_floor(s).min(floor);
                    p.high = self.highest_floor(s).max(floor);
                    p.wait = 105;
                    p.status = self.p_random() & 1;
                }
            }
            let id = self.add_mover(s, Kind::Plat(p));
            self.sector_sound(s, sound);
            match self.sp.plats.iter_mut().find(|x| x.is_none()) {
                Some(slot) => *slot = Some(id),
                None => fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }
    fn ev_stop_plat(&mut self, l: usize) {
        let tag = self.lines[l].tag;
        for id in self.sp.plats.into_iter().flatten() {
            let p = self.plat_mut(id);
            if p.status != PLAT_STASIS && p.tag == tag {
                p.oldstatus = p.status;
                p.status = PLAT_STASIS;
                self.specs[id].state = SpecState::Stasis;
            }
        }
    }

    // ------------------------------------------------------------ lights
    fn spawn_strobe(&mut self, s: usize, dark: i32, insync: bool) {
        let maxlight = self.sectors[s].lightlevel;
        let mut minlight = self.min_light(s, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.sectors[s].special = 0;
        let count = if insync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_spec(Kind::Strobe { sector: s, count, minlight, maxlight, darktime: dark, brighttime: 5 });
    }
    fn ev_light_turn_on(&mut self, l: usize, mut bright: i32) {
        for s in self.tagged(self.lines[l].tag) {
            if bright == 0 {
                bright = self.neighbours(s).fold(0, |a, o| a.max(o.lightlevel));
            }
            self.sectors[s].lightlevel = bright;
        }
    }
    fn ev_turn_tag_lights_off(&mut self, l: usize) {
        for s in self.tagged(self.lines[l].tag) {
            self.sectors[s].lightlevel = self.min_light(s, self.sectors[s].lightlevel);
        }
    }
    fn ev_start_light_strobing(&mut self, l: usize) {
        for s in self.tagged(self.lines[l].tag) {
            if self.sectors[s].specialdata.is_none() {
                self.spawn_strobe(s, SLOWDARK, false);
            }
        }
    }

    // ------------------------------------------------------------ switches
    fn p_change_switch_texture(&mut self, l: usize, again: bool) {
        if !again {
            self.lines[l].special = 0;
        }
        let side = self.lines[l].sidenum[0] as usize;
        let sound = if self.lines[l].special == 11 { SFX_SWTCHX } else { SFX_SWTCHN };
        for i in 0..self.sp.switches.len() {
            let (tex, other) = (self.sp.switches[i], self.sp.switches[i ^ 1]);
            let sd = &mut self.sides[side];
            let (slot, place) = if tex == sd.toptexture {
                (&mut sd.toptexture, 0)
            } else if tex == sd.midtexture {
                (&mut sd.midtexture, 1)
            } else if tex == sd.bottomtexture {
                (&mut sd.bottomtexture, 2)
            } else {
                continue;
            };
            *slot = other;
            let org = self.sp.buttons[0].soundorg.map_or(Origin::None, Origin::Sector);
            self.s_start_sound(org, sound);
            if again {
                self.p_start_button(l, place, tex);
            }
            return;
        }
    }
    fn p_start_button(&mut self, l: usize, place: i32, texture: i32) {
        if self.sp.buttons.iter().any(|b| b.timer != 0 && b.line == l) {
            return;
        }
        let soundorg = self.lines[l].front;
        match self.sp.buttons.iter_mut().find(|b| b.timer == 0) {
            Some(b) => *b = Button { line: l, place, texture, timer: 35, soundorg },
            None => fatal("P_StartButton: no button slots left!"),
        }
    }

    // ------------------------------------------------------------ teleport
    fn ev_teleport(&mut self, l: usize, side: i32, mo: Mo) -> bool {
        if self.mobjs[mo].flags & MF_MISSILE != 0 || side == 1 {
            return false;
        }
        for s in self.tagged(self.lines[l].tag) {
            let Some(m) = self.live_mobjs().find(|&m| self.mobjs[m].typ == MT_TELEPORTMAN && self.mo_sector(m) == s) else { continue };
            let t = &self.mobjs[mo];
            let (ox, oy, oz) = (t.x, t.y, t.z);
            let (dx, dy, da) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
            if !self.p_teleport_move(mo, dx, dy) {
                return false;
            }
            let t = &mut self.mobjs[mo];
            if self.version != Version::Final {
                t.z = t.floorz;
            }
            let z = t.z;
            if let Some(p) = t.player {
                self.players[p].viewz = z + self.players[p].viewheight;
            }
            let fog = self.p_spawn_mobj(ox, oy, oz, MT_TFOG);
            self.sound_mo(fog, SFX_TELEPT);
            let fog = self.p_spawn_mobj(dx + 20 * cos(da), dy + 20 * sin(da), z, MT_TFOG);
            self.sound_mo(fog, SFX_TELEPT);
            let t = &mut self.mobjs[mo];
            if t.player.is_some() {
                t.reactiontime = 18;
            }
            t.angle = da;
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
            return true;
        }
        false
    }

    // ------------------------------------------------------------ triggers
    pub fn p_cross_special_line(&mut self, l: usize, side: i32, mo: Mo) {
        use CeilingType as C;
        use DoorType as D;
        use FloorType as F;
        use PlatType as P;
        let sp = self.lines[l].special;
        let isplayer = self.mobjs[mo].player.is_some();
        if self.version <= Version::V12 {
            if sp > 98 && sp != 104 {
                return;
            }
        } else if !isplayer
            && matches!(
                self.mobjs[mo].typ,
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT
            )
        {
            return;
        }
        if !isplayer && !matches!(sp, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
            return;
        }
        let mut once = true;
        match sp {
            2 | 86 => drop(self.ev_do_door(l, D::Open)),
            3 | 75 => drop(self.ev_do_door(l, D::Close)),
            4 | 90 => drop(self.ev_do_door(l, D::Normal)),
            5 | 91 => drop(self.ev_do_floor(l, F::RaiseFloor)),
            6 | 77 => drop(self.ev_do_ceiling(l, C::FastCrushAndRaise)),
            8 => drop(self.ev_build_stairs(l, false)),
            10 | 88 => drop(self.ev_do_plat(l, P::DownWaitUpStay, 0)),
            12 | 80 => self.ev_light_turn_on(l, 0),
            13 | 81 => self.ev_light_turn_on(l, 255),
            16 | 76 => drop(self.ev_do_door(l, D::Close30ThenOpen)),
            17 => self.ev_start_light_strobing(l),
            19 | 83 => drop(self.ev_do_floor(l, F::LowerFloor)),
            22 | 95 => drop(self.ev_do_plat(l, P::RaiseToNearestAndChange, 0)),
            25 | 73 => drop(self.ev_do_ceiling(l, C::CrushAndRaise)),
            30 | 96 => drop(self.ev_do_floor(l, F::RaiseToTexture)),
            35 | 79 => self.ev_light_turn_on(l, 35),
            36 | 98 => drop(self.ev_do_floor(l, F::TurboLower)),
            37 | 84 => drop(self.ev_do_floor(l, F::LowerAndChange)),
            38 | 82 => drop(self.ev_do_floor(l, F::LowerFloorToLowest)),
            39 | 97 => drop(self.ev_teleport(l, side, mo)),
            40 => {
                self.ev_do_ceiling(l, C::RaiseToHighest);
                self.ev_do_floor(l, F::LowerFloorToLowest);
            }
            44 | 72 => drop(self.ev_do_ceiling(l, C::LowerAndCrush)),
            52 => self.g_exit_level(),
            53 | 87 => drop(self.ev_do_plat(l, P::PerpetualRaise, 0)),
            54 | 89 => self.ev_stop_plat(l),
            56 | 94 => drop(self.ev_do_floor(l, F::RaiseFloorCrush)),
            57 | 74 => drop(self.ev_ceiling_crush_stop(l)),
            58 | 92 => drop(self.ev_do_floor(l, F::RaiseFloor24)),
            59 | 93 => drop(self.ev_do_floor(l, F::RaiseFloor24AndChange)),
            100 => drop(self.ev_build_stairs(l, true)),
            104 => self.ev_turn_tag_lights_off(l),
            105 | 108 => drop(self.ev_do_door(l, D::BlazeRaise)),
            106 | 109 => drop(self.ev_do_door(l, D::BlazeOpen)),
            107 | 110 => drop(self.ev_do_door(l, D::BlazeClose)),
            119 | 128 => drop(self.ev_do_floor(l, F::RaiseFloorToNearest)),
            120 | 121 => drop(self.ev_do_plat(l, P::BlazeDWUS, 0)),
            124 => self.g_secret_exit_level(),
            125 | 126 => {
                if isplayer {
                    once = false;
                } else {
                    self.ev_teleport(l, side, mo);
                }
            }
            129 | 130 => drop(self.ev_do_floor(l, F::RaiseFloorTurbo)),
            141 => drop(self.ev_do_ceiling(l, C::SilentCrushAndRaise)),
            _ => once = false,
        }
        let w1 = matches!(sp, 2..=6 | 8 | 10 | 12 | 13 | 16 | 17 | 19 | 22 | 25 | 30 | 35..=40 | 44 | 53 | 54 | 56..=59
            | 100 | 104 | 108..=110 | 119 | 121 | 125 | 130 | 141);
        if once && w1 {
            self.lines[l].special = 0;
        }
    }

    pub fn p_use_special_line(&mut self, mo: Mo, l: usize, side: i32) -> bool {
        use CeilingType as C;
        use DoorType as D;
        use FloorType as F;
        use PlatType as P;
        let sp = self.lines[l].special;
        if side != 0 && sp != 124 {
            return false;
        }
        if self.mobjs[mo].player.is_none() && (self.lines[l].flags & ML_SECRET != 0 || !matches!(sp, 1 | 32 | 33 | 34)) {
            return false;
        }
        // (action result, repeatable)
        let (ok, again) = match sp {
            1 | 26 | 27 | 28 | 31..=34 | 117 | 118 => {
                self.ev_vertical_door(l, mo);
                return true;
            }
            11 => {
                self.p_change_switch_texture(l, false);
                self.g_exit_level();
                return true;
            }
            51 => {
                self.p_change_switch_texture(l, false);
                self.g_secret_exit_level();
                return true;
            }
            138 | 139 => {
                self.ev_light_turn_on(l, if sp == 138 { 255 } else { 35 });
                (true, true)
            }
            7 => (self.ev_build_stairs(l, false), false),
            9 => (self.ev_do_donut(l), false),
            14 => (self.ev_do_plat(l, P::RaiseAndChange, 32), false),
            15 => (self.ev_do_plat(l, P::RaiseAndChange, 24), false),
            18 => (self.ev_do_floor(l, F::RaiseFloorToNearest), false),
            20 => (self.ev_do_plat(l, P::RaiseToNearestAndChange, 0), false),
            21 => (self.ev_do_plat(l, P::DownWaitUpStay, 0), false),
            23 => (self.ev_do_floor(l, F::LowerFloorToLowest), false),
            29 => (self.ev_do_door(l, D::Normal), false),
            41 => (self.ev_do_ceiling(l, C::LowerToFloor), false),
            49 => (self.ev_do_ceiling(l, C::CrushAndRaise), false),
            50 => (self.ev_do_door(l, D::Close), false),
            55 => (self.ev_do_floor(l, F::RaiseFloorCrush), false),
            71 => (self.ev_do_floor(l, F::TurboLower), false),
            101 => (self.ev_do_floor(l, F::RaiseFloor), false),
            102 => (self.ev_do_floor(l, F::LowerFloor), false),
            103 => (self.ev_do_door(l, D::Open), false),
            111 => (self.ev_do_door(l, D::BlazeRaise), false),
            112 => (self.ev_do_door(l, D::BlazeOpen), false),
            113 => (self.ev_do_door(l, D::BlazeClose), false),
            122 => (self.ev_do_plat(l, P::BlazeDWUS, 0), false),
            127 => (self.ev_build_stairs(l, true), false),
            131 => (self.ev_do_floor(l, F::RaiseFloorTurbo), false),
            133 | 135 | 137 => (self.ev_do_locked_door(l, D::BlazeOpen, mo), false),
            140 => (self.ev_do_floor(l, F::RaiseFloor512), false),
            42 => (self.ev_do_door(l, D::Close), true),
            43 => (self.ev_do_ceiling(l, C::LowerToFloor), true),
            45 => (self.ev_do_floor(l, F::LowerFloor), true),
            60 => (self.ev_do_floor(l, F::LowerFloorToLowest), true),
            61 => (self.ev_do_door(l, D::Open), true),
            62 => (self.ev_do_plat(l, P::DownWaitUpStay, 1), true),
            63 => (self.ev_do_door(l, D::Normal), true),
            64 => (self.ev_do_floor(l, F::RaiseFloor), true),
            65 => (self.ev_do_floor(l, F::RaiseFloorCrush), true),
            66 => (self.ev_do_plat(l, P::RaiseAndChange, 24), true),
            67 => (self.ev_do_plat(l, P::RaiseAndChange, 32), true),
            68 => (self.ev_do_plat(l, P::RaiseToNearestAndChange, 0), true),
            69 => (self.ev_do_floor(l, F::RaiseFloorToNearest), true),
            70 => (self.ev_do_floor(l, F::TurboLower), true),
            99 | 134 | 136 => (self.ev_do_locked_door(l, D::BlazeOpen, mo), true),
            114 => (self.ev_do_door(l, D::BlazeRaise), true),
            115 => (self.ev_do_door(l, D::BlazeOpen), true),
            116 => (self.ev_do_door(l, D::BlazeClose), true),
            123 => (self.ev_do_plat(l, P::BlazeDWUS, 0), true),
            132 => (self.ev_do_floor(l, F::RaiseFloorTurbo), true),
            _ => (false, false),
        };
        if ok {
            self.p_change_switch_texture(l, again);
        }
        true
    }

    pub fn p_shoot_special_line(&mut self, mo: Mo, l: usize) {
        let sp = self.lines[l].special;
        if self.mobjs[mo].player.is_none() && sp != 46 {
            return;
        }
        match sp {
            24 => {
                self.ev_do_floor(l, FloorType::RaiseFloor);
                self.p_change_switch_texture(l, false);
            }
            46 => {
                self.ev_do_door(l, DoorType::Open);
                self.p_change_switch_texture(l, true);
            }
            47 => {
                self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0);
                self.p_change_switch_texture(l, false);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ sector specials
    pub fn p_player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let s = self.mo_sector(mo);
        if self.mobjs[mo].z != self.sectors[s].floorheight {
            return;
        }
        let hurt = self.leveltime & 0x1f == 0;
        let suit = self.players[p].powers[PW_IRONFEET] != 0;
        match self.sectors[s].special {
            5 if hurt && !suit => self.p_damage_mobj(mo, None, None, 10),
            7 if hurt && !suit => self.p_damage_mobj(mo, None, None, 5),
            5 | 7 => {}
            4 | 16 => {
                if (!suit || self.p_random() < 5) && hurt {
                    self.p_damage_mobj(mo, None, None, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.sectors[s].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if hurt {
                    self.p_damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.g_exit_level();
                }
            }
            n => fatal(&format!("P_PlayerInSpecialSector: unknown special {n}")),
        }
    }

    pub fn p_spawn_specials(&mut self) {
        self.sp.timer = if self.deathmatch != 0 { self.sp.timer_minutes.map(|m| m * 60 * 35) } else { None };
        for s in 0..self.sectors.len() {
            let light = self.sectors[s].lightlevel;
            match self.sectors[s].special {
                1 => {
                    self.sectors[s].special = 0;
                    let minlight = self.min_light(s, light);
                    let count = (self.p_random() & 64) + 1;
                    self.add_spec(Kind::Flash { sector: s, count, maxlight: light, minlight, maxtime: 64, mintime: 7 });
                }
                2 => self.spawn_strobe(s, FASTDARK, false),
                3 => self.spawn_strobe(s, SLOWDARK, false),
                4 => {
                    self.spawn_strobe(s, FASTDARK, false);
                    self.sectors[s].special = 4;
                }
                8 => {
                    let minlight = self.min_light(s, light);
                    self.sectors[s].special = 0;
                    self.add_spec(Kind::Glow { sector: s, minlight, maxlight: light, direction: -1 });
                }
                9 => self.totalsecret += 1,
                10 => {
                    self.sectors[s].special = 0;
                    self.add_mover(
                        s,
                        Kind::Door(Door {
                            typ: DoorType::Normal,
                            sector: s,
                            topheight: 0,
                            speed: VDOORSPEED,
                            direction: 0,
                            topwait: 0,
                            topcountdown: 30 * 35,
                        }),
                    );
                }
                12 => self.spawn_strobe(s, SLOWDARK, true),
                13 => self.spawn_strobe(s, FASTDARK, true),
                14 => {
                    self.sectors[s].special = 0;
                    let topheight = self.lowest_ceiling(s) - 4 * FRACUNIT;
                    self.add_mover(
                        s,
                        Kind::Door(Door {
                            typ: DoorType::RaiseIn5Mins,
                            sector: s,
                            topheight,
                            speed: VDOORSPEED,
                            direction: 2,
                            topwait: VDOORWAIT,
                            topcountdown: 5 * 60 * 35,
                        }),
                    );
                }
                17 if self.version > Version::V12 => {
                    self.sectors[s].special = 0;
                    let minlight = self.min_light(s, light) + 16;
                    self.add_spec(Kind::Flicker { sector: s, count: 4, maxlight: light, minlight });
                }
                _ => {}
            }
        }
        self.sp.scrollers = (0..self.lines.len()).filter(|&l| self.lines[l].special == 48).collect();
        if self.sp.scrollers.len() > if self.version <= Version::V12 { 66 } else { 64 } {
            fatal("Too many scrolling wall linedefs!");
        }
        self.sp.ceilings = [None; 30];
        self.sp.plats = [None; 30];
        self.sp.buttons = Default::default();
    }

    pub fn p_update_specials(&mut self) {
        if let Some(t) = &mut self.sp.timer {
            *t -= 1;
            if *t == 0 {
                self.g_exit_level();
            }
        }
        for a in &self.sp.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + (self.leveltime / a.speed + i) % a.numpics;
                if a.istexture {
                    self.res.texturetranslation[i as usize] = pic;
                } else {
                    self.res.flattranslation[i as usize] = pic;
                }
            }
        }
        for &l in &self.sp.scrollers {
            if self.lines[l].special == 48 {
                self.sides[self.lines[l].sidenum[0] as usize].textureoffset += FRACUNIT;
            }
        }
        for i in 0..self.sp.buttons.len() {
            if self.sp.buttons[i].timer == 0 {
                continue;
            }
            self.sp.buttons[i].timer -= 1;
            if self.sp.buttons[i].timer == 0 {
                let b = self.sp.buttons[i];
                let sd = &mut self.sides[self.lines[b.line].sidenum[0] as usize];
                match b.place {
                    0 => sd.toptexture = b.texture,
                    1 => sd.midtexture = b.texture,
                    _ => sd.bottomtexture = b.texture,
                }
                // Positioned at the slot itself, i.e. practically at the map origin.
                self.s_start_sound(Origin::Button(i), SFX_SWTCHN);
                self.sp.buttons[i] = Button::default();
            }
        }
    }
}
