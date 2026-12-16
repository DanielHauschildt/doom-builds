//! Sector and line specials (spec ch08, ch13 #9/#10/#23/#25, ch16).
use crate::game::*;
use crate::level::*;
use crate::math::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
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
#[repr(i32)]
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
#[repr(i32)]
pub enum CeilType {
    LowerToFloor,
    RaiseToHighest,
    LowerAndCrush,
    CrushAndRaise,
    FastCrushAndRaise,
    SilentCrushAndRaise,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(i32)]
pub enum PlatType {
    PerpetualRaise,
    DownWaitUpStay,
    RaiseAndChange,
    RaiseToNearestAndChange,
    BlazeDWUS,
}

pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_STASIS: i32 = 3;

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
    pub dest: i32,
    pub speed: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Ceiling {
    pub typ: CeilType,
    pub sector: usize,
    pub bottomheight: i32,
    pub topheight: i32,
    pub speed: i32,
    pub crush: i32,
    pub direction: i32,
    pub tag: i32,
    pub olddirection: i32,
}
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
/// Light flash (`a` = maxtime, `b` = mintime) and strobe (`a` = darktime, `b` = brighttime).
#[derive(Clone, Copy, Debug)]
pub struct Blink {
    pub sector: usize,
    pub count: i32,
    pub maxlight: i32,
    pub minlight: i32,
    pub a: i32,
    pub b: i32,
}
#[derive(Clone, Copy, Debug)]
pub struct Glow {
    pub sector: usize,
    pub minlight: i32,
    pub maxlight: i32,
    pub direction: i32,
}

#[derive(Clone, Copy, Debug)]
pub enum Kind {
    Door(Door),
    Floor(Floor),
    Ceiling(Ceiling),
    Plat(Plat),
    Flash(Blink),
    Strobe(Blink),
    Glow(Glow),
    Flicker(Blink),
}

#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub kind: Kind,
    pub removed: bool,
    /// thinker function temporarily NULL
    pub stasis: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Button {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub wher: usize,
    pub btexture: usize,
    pub btimer: i32,
    /// front sector, NIL = NULL
    pub sector: usize,
}

const NOBUTTON: Button = Button { line: NIL, wher: 0, btexture: 0, btimer: 0, sector: NIL };

#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: usize,
    pub basepic: usize,
    pub numpics: usize,
    pub speed: i32,
}

#[derive(Debug)]
pub struct SpecState {
    pub activeceilings: [usize; 30],
    pub activeplats: [usize; 30],
    pub buttons: [Button; 16],
    pub switchlist: Vec<usize>,
    pub anims: Vec<Anim>,
    pub scrollers: Vec<usize>,
    /// remaining tics of the deathmatch level timer
    pub timer: Option<i32>,
}

impl Default for SpecState {
    fn default() -> Self {
        SpecState {
            activeceilings: [NIL; 30],
            activeplats: [NIL; 30],
            buttons: [NOBUTTON; 16],
            switchlist: Vec::new(),
            anims: Vec::new(),
            scrollers: Vec::new(),
            timer: None,
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Res {
    Ok,
    Crushed,
    PastDest,
}

const FS: i32 = FRACUNIT; // FLOORSPEED = CEILSPEED = PLATSPEED
const VDOORSPEED: i32 = 2 * FRACUNIT;

impl Game {
    // ---------------------------------------------------------------- startup

    pub fn init_switches_and_anims(&mut self) {
        let cutoff = match self.gamemode {
            SHAREWARE => 1,
            COMMERCIAL => 3,
            _ => 2,
        };
        for &(a, b, e) in SWITCHES.iter().filter(|s| s.2 >= 1 && s.2 <= cutoff) {
            let _ = e;
            if let (Some(x), Some(y)) = (self.gfx.check_texture(a.as_bytes()), self.gfx.check_texture(b.as_bytes())) {
                self.sp.switchlist.extend([x, y]);
            }
        }
        for &(istexture, end, start, speed) in ANIMDEFS.iter() {
            let (picnum, basepic);
            if istexture {
                let Some(b) = self.gfx.check_texture(start.as_bytes()) else { continue };
                basepic = b;
                picnum = self.gfx.texture_num(end.as_bytes());
            } else {
                if self.wad.check(start).is_none() {
                    continue;
                }
                basepic = self.gfx.flat_num(&self.wad, start.as_bytes()) as usize;
                picnum = self.gfx.flat_num(&self.wad, end.as_bytes()) as usize;
            }
            if picnum <= basepic {
                panic!("P_InitPicAnims: bad cycle from {start} to {end}");
            }
            self.sp.anims.push(Anim { istexture, picnum, basepic, numpics: picnum - basepic + 1, speed });
        }
    }

    // ---------------------------------------------------------------- neighbours

    fn next_sector(&self, li: usize, s: usize) -> usize {
        let l = &self.lv.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            NIL
        } else if l.front == s {
            l.back
        } else {
            l.front
        }
    }

    fn neighbours(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        let sec = &self.lv.sectors[s];
        self.lv.linebuf[sec.lines..sec.lines + sec.linecount]
            .iter()
            .map(move |&l| self.next_sector(l, s))
            .filter(|&o| o != NIL)
            .map(move |o| &self.lv.sectors[o])
    }

    /// Lowest floor surrounding
    fn lfs(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.floorheight).fold(self.lv.sectors[s].floorheight, i32::min)
    }
    /// Highest floor surrounding
    fn hfs(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.floorheight).fold(-500 * FRACUNIT, i32::max)
    }
    /// Lowest ceiling surrounding
    fn lcs(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.ceilingheight).fold(i32::MAX, i32::min)
    }
    /// Highest ceiling surrounding
    fn hcs(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.ceilingheight).fold(0, i32::max)
    }
    /// Next highest floor (ch13 #9)
    fn nhf(&self, s: usize, current: i32) -> i32 {
        let mut height = current;
        let mut list: Vec<i32> = Vec::new();
        for o in self.neighbours(s) {
            if o.floorheight > height {
                if list.len() == 21 {
                    height = o.floorheight;
                } else if list.len() == 22 {
                    panic!("Sector with more than 22 adjoining sectors");
                }
                list.push(o.floorheight);
            }
        }
        list.into_iter().min().unwrap_or(if self.gameversion < EXE_1_5 { 0 } else { current })
    }
    fn min_light(&self, s: usize, max: i32) -> i32 {
        self.neighbours(s).map(|o| o.lightlevel).fold(max, i32::min)
    }

    fn find_tag(&self, tag: i32, start: usize) -> Option<usize> {
        (start..self.lv.sectors.len()).find(|&i| self.lv.sectors[i].tag == tag)
    }

    fn add_spec(&mut self, kind: Kind) -> usize {
        let id = self.specs.len();
        self.specs.push(Spec { kind, removed: false, stasis: false });
        self.thinkers.push(Th::Spec(id));
        id
    }

    /// Creates a mover thinker and locks its sector.
    fn add_mover(&mut self, s: usize, kind: Kind) -> usize {
        let id = self.add_spec(kind);
        self.lv.sectors[s].specialdata = id;
        id
    }

    fn end_mover(&mut self, id: usize, s: usize) {
        self.lv.sectors[s].specialdata = NIL;
        self.specs[id].removed = true;
    }

    // ---------------------------------------------------------------- planes

    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Res {
        fn h(g: &mut Game, s: usize, c: bool) -> &mut i32 {
            let sec = &mut g.lv.sectors[s];
            if c {
                &mut sec.ceilingheight
            } else {
                &mut sec.floorheight
            }
        }
        let last = *h(self, s, ceiling);
        let next = if dir < 0 { last - speed } else { last + speed };
        if (dir < 0 && next < dest) || (dir > 0 && next > dest) {
            *h(self, s, ceiling) = dest;
            if self.change_sector(s, crush) {
                *h(self, s, ceiling) = last;
                self.change_sector(s, crush);
            }
            return Res::PastDest;
        }
        if dir == 0 {
            return Res::Ok;
        }
        *h(self, s, ceiling) = next;
        if self.change_sector(s, crush) {
            if ceiling && dir > 0 {
                return Res::Ok;
            }
            let keeps = ceiling != (dir > 0); // floor up or ceiling down
            if keeps && crush == 1 {
                return Res::Crushed;
            }
            *h(self, s, ceiling) = last;
            self.change_sector(s, crush);
            return Res::Crushed;
        }
        Res::Ok
    }

    pub fn run_spec(&mut self, id: usize) {
        let mut k = self.specs[id].kind;
        match &mut k {
            Kind::Door(d) => self.t_door(id, d),
            Kind::Floor(f) => self.t_floor(id, f),
            Kind::Ceiling(c) => self.t_ceiling(id, c),
            Kind::Plat(p) => self.t_plat(id, p),
            Kind::Flash(b) => {
                b.count -= 1;
                if b.count != 0 {
                    return self.put(id, k);
                }
                let r = self.p_random();
                let l = &mut self.lv.sectors[b.sector].lightlevel;
                if *l == b.maxlight {
                    *l = b.minlight;
                    b.count = (r & b.b) + 1;
                } else {
                    *l = b.maxlight;
                    b.count = (r & b.a) + 1;
                }
            }
            Kind::Strobe(b) => {
                b.count -= 1;
                if b.count == 0 {
                    let l = &mut self.lv.sectors[b.sector].lightlevel;
                    if *l == b.minlight {
                        *l = b.maxlight;
                        b.count = b.b;
                    } else {
                        *l = b.minlight;
                        b.count = b.a;
                    }
                }
            }
            Kind::Glow(g) => {
                let l = &mut self.lv.sectors[g.sector].lightlevel;
                if g.direction == -1 {
                    *l -= 8;
                    if *l <= g.minlight {
                        *l += 8;
                        g.direction = 1;
                    }
                } else {
                    *l += 8;
                    if *l >= g.maxlight {
                        *l -= 8;
                        g.direction = -1;
                    }
                }
            }
            Kind::Flicker(b) => {
                b.count -= 1;
                if b.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let l = &mut self.lv.sectors[b.sector].lightlevel;
                    *l = if *l - amount < b.minlight { b.minlight } else { b.maxlight - amount };
                    b.count = 4;
                }
            }
        }
        self.put(id, k)
    }

    fn put(&mut self, id: usize, k: Kind) {
        self.specs[id].kind = k;
    }

    // ---------------------------------------------------------------- doors

    fn sec_sound(&mut self, s: usize, sfx: usize) {
        self.s_start(Org::Sector(s), sfx);
    }

    fn t_door(&mut self, id: usize, d: &mut Door) {
        use DoorType::*;
        let s = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        BlazeRaise => {
                            d.direction = -1;
                            self.sec_sound(s, sfx_bdcls);
                        }
                        Normal => {
                            d.direction = -1;
                            self.sec_sound(s, sfx_dorcls);
                        }
                        Close30ThenOpen => {
                            d.direction = 1;
                            self.sec_sound(s, sfx_doropn);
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
                    self.sec_sound(s, sfx_doropn);
                }
            }
            -1 => {
                let floor = self.lv.sectors[s].floorheight;
                match self.move_plane(s, d.speed, floor, 0, true, -1) {
                    Res::PastDest => match d.typ {
                        BlazeRaise | BlazeClose => {
                            self.end_mover(id, s);
                            self.sec_sound(s, sfx_bdcls);
                        }
                        Normal | Close => self.end_mover(id, s),
                        Close30ThenOpen => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    },
                    Res::Crushed => {
                        if !matches!(d.typ, BlazeClose | Close) {
                            d.direction = 1;
                            self.sec_sound(s, sfx_doropn);
                        }
                    }
                    Res::Ok => {}
                }
            }
            1 => {
                if self.move_plane(s, d.speed, d.topheight, 0, true, 1) == Res::PastDest {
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
    }

    pub fn ev_do_door(&mut self, tag: i32, typ: DoorType) -> bool {
        use DoorType::*;
        let mut rtn = false;
        for s in 0..self.lv.sectors.len() {
            if self.lv.sectors[s].tag != tag || self.lv.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let ceil = self.lv.sectors[s].ceilingheight;
            let blaze = matches!(typ, BlazeRaise | BlazeOpen | BlazeClose);
            let closing = matches!(typ, BlazeClose | Close | Close30ThenOpen);
            let topheight = if typ == Close30ThenOpen { ceil } else { self.lcs(s) - 4 * FRACUNIT };
            self.add_mover(
                s,
                Kind::Door(Door {
                    typ,
                    sector: s,
                    topheight,
                    speed: if blaze { VDOORSPEED * 4 } else { VDOORSPEED },
                    direction: if closing { -1 } else { 1 },
                    topwait: 150,
                    topcountdown: 0,
                }),
            );
            if closing || topheight != ceil {
                let snd = match (blaze, closing) {
                    (true, true) => sfx_bdcls,
                    (false, true) => sfx_dorcls,
                    (true, false) => sfx_bdopn,
                    (false, false) => sfx_doropn,
                };
                self.sec_sound(s, snd);
            }
        }
        rtn
    }

    fn lacks_key(&mut self, pn: usize, card: usize, msg: &str) -> bool {
        let c = &self.players[pn].cards;
        if c[card] || c[card + 3] {
            return false;
        }
        self.players[pn].message = Some(self.s(msg));
        self.s_start(Org::Null, sfx_oof);
        true
    }

    fn ev_locked_door(&mut self, li: usize, t: usize, typ: DoorType) -> bool {
        let pn = self.mo[t].player;
        if pn == NIL {
            return false;
        }
        let (card, msg) = match self.lv.lines[li].special {
            99 | 133 => (0, "PD_BLUEO"),
            134 | 135 => (2, "PD_REDO"),
            _ => (1, "PD_YELLOWO"),
        };
        if self.lacks_key(pn, card, msg) {
            return false;
        }
        self.ev_do_door(self.lv.lines[li].tag, typ)
    }

    fn ev_vertical_door(&mut self, li: usize, t: usize) {
        let pn = self.mo[t].player;
        let special = self.lv.lines[li].special;
        let lock = match special {
            26 | 32 => Some((0, "PD_BLUEK")),
            27 | 34 => Some((1, "PD_YELLOWK")),
            28 | 33 => Some((2, "PD_REDK")),
            _ => None,
        };
        if let Some((card, msg)) = lock {
            if pn == NIL || self.lacks_key(pn, card, msg) {
                return;
            }
        }
        let s = self.lv.lines[li].back;
        if s == NIL {
            return;
        }
        let sd = self.lv.sectors[s].specialdata;
        if sd != NIL && matches!(special, 1 | 26 | 27 | 28 | 117) {
            // field aliasing for non-door thinkers: ch08 quirk 14
            let dir = match &mut self.specs[sd].kind {
                Kind::Door(d) => &mut d.direction,
                Kind::Ceiling(c) => &mut c.speed,
                Kind::Floor(f) => &mut f.newspecial,
                Kind::Plat(p) => &mut p.wait,
                _ => return,
            };
            if *dir == -1 {
                *dir = 1;
            } else if pn != NIL {
                *dir = -1;
            }
            return;
        }
        self.sec_sound(s, if matches!(special, 117 | 118) { sfx_bdopn } else { sfx_doropn });
        let (typ, speed) = match special {
            31..=34 => (DoorType::Open, VDOORSPEED),
            117 => (DoorType::BlazeRaise, VDOORSPEED * 4),
            118 => (DoorType::BlazeOpen, VDOORSPEED * 4),
            _ => (DoorType::Normal, VDOORSPEED),
        };
        if matches!(special, 31..=34 | 118) {
            self.lv.lines[li].special = 0;
        }
        let topheight = self.lcs(s) - 4 * FRACUNIT;
        self.add_mover(
            s,
            Kind::Door(Door { typ, sector: s, topheight, speed, direction: 1, topwait: 150, topcountdown: 0 }),
        );
    }

    // ---------------------------------------------------------------- floors

    fn t_floor(&mut self, id: usize, f: &mut Floor) {
        let s = f.sector;
        let res = self.move_plane(s, f.speed, f.dest, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sec_sound(s, sfx_stnmov);
        }
        if res == Res::PastDest {
            let sec = &mut self.lv.sectors[s];
            if (f.direction == 1 && f.typ == FloorType::DonutRaise)
                || (f.direction == -1 && f.typ == FloorType::LowerAndChange)
            {
                sec.special = f.newspecial;
                sec.floorpic = f.texture;
            }
            self.end_mover(id, s);
            if self.gameversion > EXE_1_2 {
                self.sec_sound(s, sfx_pstop);
            }
        }
    }

    pub fn ev_do_floor(&mut self, tag: i32, li: usize, typ: FloorType) -> bool {
        use FloorType::*;
        let mut rtn = false;
        for s in 0..self.lv.sectors.len() {
            let sec = self.lv.sectors[s];
            if sec.tag != tag || sec.specialdata != NIL {
                continue;
            }
            rtn = true;
            let mut f = Floor {
                typ,
                crush: 0,
                sector: s,
                direction: 1,
                newspecial: 0,
                texture: 0,
                dest: 0,
                speed: FS,
            };
            let fh = sec.floorheight;
            match typ {
                LowerFloor => {
                    f.direction = -1;
                    f.dest = self.hfs(s);
                }
                LowerFloorToLowest => {
                    f.direction = -1;
                    f.dest = self.lfs(s);
                }
                TurboLower => {
                    f.direction = -1;
                    f.speed = FS * 4;
                    f.dest = self.hfs(s);
                    if self.gameversion <= EXE_1_2 || f.dest != fh {
                        f.dest += 8 * FRACUNIT;
                    }
                }
                RaiseFloor | RaiseFloorCrush => {
                    f.dest = self.lcs(s).min(sec.ceilingheight);
                    if typ == RaiseFloorCrush {
                        f.crush = 1;
                        f.dest -= 8 * FRACUNIT;
                    }
                }
                RaiseFloorTurbo => {
                    f.speed = FS * 4;
                    f.dest = self.nhf(s, fh);
                }
                RaiseFloorToNearest => f.dest = self.nhf(s, fh),
                RaiseFloor24 => f.dest = fh + 24 * FRACUNIT,
                RaiseFloor512 => f.dest = fh + 512 * FRACUNIT,
                RaiseFloor24AndChange => {
                    f.dest = fh + 24 * FRACUNIT;
                    if li != NIL {
                        let fr = self.lv.sectors[self.lv.lines[li].front];
                        self.lv.sectors[s].floorpic = fr.floorpic;
                        self.lv.sectors[s].special = fr.special;
                    }
                }
                RaiseToTexture => {
                    let mut min = i32::MAX;
                    for i in 0..sec.linecount {
                        let l = &self.lv.lines[self.lv.linebuf[sec.lines + i]];
                        if l.flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        for sd in l.sidenum {
                            if sd != NIL {
                                min = min.min(self.gfx.texture_height(self.lv.sides[sd].bottomtexture));
                            }
                        }
                    }
                    f.dest = fh + min;
                }
                LowerAndChange => {
                    f.direction = -1;
                    f.dest = self.lfs(s);
                    f.texture = sec.floorpic;
                    let mut cur = s;
                    let mut i = 0;
                    while i < self.lv.sectors[cur].linecount {
                        let Some(l) = self.lv.sector_line(s, i) else { break };
                        let l = &self.lv.lines[l];
                        if l.flags & ML_TWOSIDED != 0 && l.back != NIL {
                            cur = if l.front == s { l.back } else { l.front };
                            let c = &self.lv.sectors[cur];
                            if self.gameversion < EXE_1_5 || c.floorheight == f.dest {
                                f.texture = c.floorpic;
                                f.newspecial = c.special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                DonutRaise => {}
            }
            self.add_mover(s, Kind::Floor(f));
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, size) = if turbo { (FS * 4, 16 * FRACUNIT) } else { (FS / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let mut start = 0;
        while let Some(mut s) = self.find_tag(tag, start) {
            start = s + 1;
            if self.lv.sectors[s].specialdata != NIL {
                continue;
            }
            rtn = true;
            let texture = self.lv.sectors[s].floorpic;
            let mut height = self.lv.sectors[s].floorheight + size;
            let step = |sector: usize, dest: i32| {
                Kind::Floor(Floor {
                    typ: FloorType::LowerFloor,
                    crush: 10,
                    sector,
                    direction: 1,
                    newspecial: 0,
                    texture: 0,
                    dest,
                    speed,
                })
            };
            self.add_mover(s, step(s, height));
            loop {
                let mut found = NIL;
                let sec = &self.lv.sectors[s];
                for &li in &self.lv.linebuf[sec.lines..sec.lines + sec.linecount] {
                    let l = &self.lv.lines[li];
                    if l.flags & ML_TWOSIDED == 0 || l.front != s || l.back == NIL {
                        continue;
                    }
                    let t = &self.lv.sectors[l.back];
                    if t.floorpic != texture {
                        continue;
                    }
                    height += size;
                    if t.specialdata != NIL {
                        continue;
                    }
                    found = l.back;
                    break;
                }
                if found == NIL {
                    break;
                }
                s = found;
                self.add_mover(s, step(s, height));
            }
            // the tag search resumes from the last step (stair bug 1)
            start = s + 1;
        }
        rtn
    }

    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in 0..self.lv.sectors.len() {
            let sec = self.lv.sectors[s1];
            if sec.tag != tag || sec.specialdata != NIL {
                continue;
            }
            rtn = true;
            let Some(l0) = self.lv.sector_line(s1, 0) else { continue };
            let s2 = self.next_sector(l0, s1);
            if s2 == NIL {
                continue;
            }
            let r = self.lv.sectors[s2];
            let hit = self.lv.linebuf[r.lines..r.lines + r.linecount]
                .iter()
                .map(|&l| self.lv.lines[l].back)
                .find(|&b| b != s1);
            let s3 = hit.unwrap_or(NIL);
            if s3 == NIL {
                continue;
            }
            let s3 = self.lv.sectors[s3];
            let a = Floor {
                typ: FloorType::DonutRaise,
                crush: 0,
                sector: s2,
                direction: 1,
                newspecial: 0,
                texture: s3.floorpic,
                dest: s3.floorheight,
                speed: FS / 2,
            };
            self.add_mover(s2, Kind::Floor(a));
            let b = Floor { typ: FloorType::LowerFloor, sector: s1, direction: -1, texture: 0, ..a };
            self.add_mover(s1, Kind::Floor(b));
        }
        rtn
    }

    // ---------------------------------------------------------------- ceilings

    fn t_ceiling(&mut self, id: usize, c: &mut Ceiling) {
        use CeilType::*;
        let s = c.sector;
        if c.direction == 0 {
            return;
        }
        let (dest, crush) = if c.direction == 1 { (c.topheight, 0) } else { (c.bottomheight, c.crush) };
        let res = self.move_plane(s, c.speed, dest, crush, true, c.direction);
        if self.leveltime & 7 == 0 && c.typ != SilentCrushAndRaise {
            self.sec_sound(s, sfx_stnmov);
        }
        if res == Res::PastDest {
            if c.typ == SilentCrushAndRaise {
                self.sec_sound(s, sfx_pstop);
            }
            let up = c.direction == 1;
            match c.typ {
                RaiseToHighest if up => self.remove_active_ceiling(id, s),
                LowerAndCrush | LowerToFloor if !up => self.remove_active_ceiling(id, s),
                SilentCrushAndRaise | CrushAndRaise | FastCrushAndRaise => {
                    if !up && c.typ != FastCrushAndRaise {
                        c.speed = FS;
                    }
                    c.direction = -c.direction;
                }
                _ => {}
            }
        } else if res == Res::Crushed && matches!(c.typ, SilentCrushAndRaise | CrushAndRaise | LowerAndCrush) {
            c.speed = FS / 8;
        }
    }

    fn remove_active_ceiling(&mut self, id: usize, s: usize) {
        if let Some(slot) = self.sp.activeceilings.iter_mut().find(|c| **c == id) {
            *slot = NIL;
            self.end_mover(id, s);
        }
    }

    fn ev_do_ceiling(&mut self, tag: i32, typ: CeilType) -> bool {
        use CeilType::*;
        if matches!(typ, FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise) {
            for id in self.sp.activeceilings {
                if id == NIL {
                    continue;
                }
                let sp = &mut self.specs[id];
                if let Kind::Ceiling(c) = &mut sp.kind {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                        sp.stasis = false;
                    }
                }
            }
        }
        let mut rtn = false;
        for s in 0..self.lv.sectors.len() {
            let sec = self.lv.sectors[s];
            if sec.tag != tag || sec.specialdata != NIL {
                continue;
            }
            rtn = true;
            let mut c = Ceiling {
                typ,
                sector: s,
                bottomheight: 0,
                topheight: 0,
                speed: FS,
                crush: 0,
                direction: -1,
                tag: sec.tag,
                olddirection: 0,
            };
            match typ {
                FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise => {
                    c.crush = 1;
                    c.topheight = sec.ceilingheight;
                    c.bottomheight = sec.floorheight + 8 * FRACUNIT;
                    if typ == FastCrushAndRaise {
                        c.speed = FS * 2;
                    }
                }
                LowerAndCrush => c.bottomheight = sec.floorheight + 8 * FRACUNIT,
                LowerToFloor => c.bottomheight = sec.floorheight,
                RaiseToHighest => {
                    c.topheight = self.hcs(s);
                    c.direction = 1;
                }
            }
            let id = self.add_mover(s, Kind::Ceiling(c));
            if let Some(slot) = self.sp.activeceilings.iter_mut().find(|c| **c == NIL) {
                *slot = id;
            }
        }
        rtn
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for id in self.sp.activeceilings {
            if id == NIL {
                continue;
            }
            let sp = &mut self.specs[id];
            if let Kind::Ceiling(c) = &mut sp.kind {
                if c.tag == tag && c.direction != 0 {
                    c.olddirection = c.direction;
                    c.direction = 0;
                    sp.stasis = true;
                    rtn = true;
                }
            }
        }
        rtn
    }

    // ---------------------------------------------------------------- plats

    fn t_plat(&mut self, id: usize, p: &mut Plat) {
        use PlatType::*;
        let s = p.sector;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(s, p.speed, p.high, p.crush, false, 1);
                if matches!(p.typ, RaiseAndChange | RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                    self.sec_sound(s, sfx_stnmov);
                }
                if res == Res::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.sec_sound(s, sfx_pstart);
                } else if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(s, sfx_pstop);
                    let done = match p.typ {
                        BlazeDWUS | DownWaitUpStay | RaiseAndChange => true,
                        RaiseToNearestAndChange => self.gameversion > EXE_1_2,
                        PerpetualRaise => false,
                    };
                    if done {
                        if let Some(slot) = self.sp.activeplats.iter_mut().find(|c| **c == id) {
                            *slot = NIL;
                        }
                        self.end_mover(id, s);
                    }
                }
            }
            PLAT_DOWN => {
                if self.move_plane(s, p.speed, p.low, 0, false, -1) == Res::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(s, sfx_pstop);
                }
            }
            PLAT_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.lv.sectors[s].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                    self.sec_sound(s, sfx_pstart);
                }
            }
            _ => {}
        }
    }

    fn ev_do_plat(&mut self, li: usize, typ: PlatType, amount: i32) -> bool {
        use PlatType::*;
        let tag = self.lv.lines[li].tag;
        if typ == PerpetualRaise {
            for id in self.sp.activeplats {
                if id == NIL {
                    continue;
                }
                let sp = &mut self.specs[id];
                if let Kind::Plat(p) = &mut sp.kind {
                    if p.tag == tag && p.status == PLAT_STASIS {
                        p.status = p.oldstatus;
                        sp.stasis = false;
                    }
                }
            }
        }
        let mut rtn = false;
        for s in 0..self.lv.sectors.len() {
            let sec = self.lv.sectors[s];
            if sec.tag != tag || sec.specialdata != NIL {
                continue;
            }
            rtn = true;
            let fh = sec.floorheight;
            let mut p = Plat {
                sector: s,
                speed: FS / 2,
                low: 0,
                high: fh,
                wait: 0,
                count: 0,
                status: PLAT_UP,
                oldstatus: 0,
                crush: 0,
                tag,
                typ,
            };
            let mut snd = sfx_pstart;
            match typ {
                RaiseToNearestAndChange | RaiseAndChange => {
                    let pic = self.lv.sectors[self.lv.lines[li].front].floorpic;
                    self.lv.sectors[s].floorpic = pic;
                    if typ == RaiseToNearestAndChange {
                        p.high = self.nhf(s, fh);
                        self.lv.sectors[s].special = 0;
                    } else {
                        p.high = fh + amount * FRACUNIT;
                    }
                    snd = sfx_stnmov;
                }
                DownWaitUpStay | BlazeDWUS => {
                    p.speed = if typ == BlazeDWUS { FS * 8 } else { FS * 4 };
                    p.low = self.lfs(s).min(fh);
                    p.wait = 105;
                    p.status = PLAT_DOWN;
                }
                PerpetualRaise => {
                    p.speed = FS;
                    p.low = self.lfs(s).min(fh);
                    p.high = self.hfs(s).max(fh);
                    p.wait = 105;
                    p.status = self.p_random() & 1;
                }
            }
            self.sec_sound(s, snd);
            let id = self.add_mover(s, Kind::Plat(p));
            match self.sp.activeplats.iter_mut().find(|c| **c == NIL) {
                Some(slot) => *slot = id,
                None => panic!("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for id in self.sp.activeplats {
            if id == NIL {
                continue;
            }
            let sp = &mut self.specs[id];
            if let Kind::Plat(p) = &mut sp.kind {
                if p.tag == tag && p.status != PLAT_STASIS {
                    p.oldstatus = p.status;
                    p.status = PLAT_STASIS;
                    sp.stasis = true;
                }
            }
        }
    }

    // ---------------------------------------------------------------- lights

    fn spawn_strobe(&mut self, s: usize, dark: i32, in_sync: bool) {
        let max = self.lv.sectors[s].lightlevel;
        let mut min = self.min_light(s, max);
        if min == max {
            min = 0;
        }
        self.lv.sectors[s].special = 0;
        let count = if in_sync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_spec(Kind::Strobe(Blink { sector: s, count, maxlight: max, minlight: min, a: dark, b: 5 }));
    }

    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for s in 0..self.lv.sectors.len() {
            if self.lv.sectors[s].tag == tag {
                if bright == 0 {
                    bright = self.neighbours(s).map(|o| o.lightlevel).fold(0, i32::max);
                }
                self.lv.sectors[s].lightlevel = bright;
            }
        }
    }

    // ---------------------------------------------------------------- level start

    pub fn spawn_specials(&mut self) {
        self.sp.timer = None;
        if self.deathmatch != 0 {
            if self.opts.avg {
                self.sp.timer = Some(20 * 60 * 35);
            }
            if let Some(n) = self.opts.timer {
                self.sp.timer = Some(n * 60 * 35);
            }
        }
        for s in 0..self.lv.sectors.len() {
            let max = self.lv.sectors[s].lightlevel;
            match self.lv.sectors[s].special {
                1 => {
                    self.lv.sectors[s].special = 0;
                    let min = self.min_light(s, max);
                    let count = (self.p_random() & 64) + 1;
                    self.add_spec(Kind::Flash(Blink { sector: s, count, maxlight: max, minlight: min, a: 64, b: 7 }));
                }
                2 => self.spawn_strobe(s, 15, false),
                3 => self.spawn_strobe(s, 35, false),
                4 => {
                    self.spawn_strobe(s, 15, false);
                    self.lv.sectors[s].special = 4;
                }
                8 => {
                    let min = self.min_light(s, max);
                    self.lv.sectors[s].special = 0;
                    self.add_spec(Kind::Glow(Glow { sector: s, minlight: min, maxlight: max, direction: -1 }));
                }
                9 => self.totalsecret += 1,
                10 => {
                    self.lv.sectors[s].special = 0;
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
                12 => self.spawn_strobe(s, 35, true),
                13 => self.spawn_strobe(s, 15, true),
                14 => {
                    self.lv.sectors[s].special = 0;
                    let topheight = self.lcs(s) - 4 * FRACUNIT;
                    self.add_mover(
                        s,
                        Kind::Door(Door {
                            typ: DoorType::RaiseIn5Mins,
                            sector: s,
                            topheight,
                            speed: VDOORSPEED,
                            direction: 2,
                            topwait: 150,
                            topcountdown: 5 * 60 * 35,
                        }),
                    );
                }
                17 if self.gameversion > EXE_1_2 => {
                    self.lv.sectors[s].special = 0;
                    let min = self.min_light(s, max) + 16;
                    self.add_spec(Kind::Flicker(Blink {
                        sector: s,
                        count: 4,
                        maxlight: max,
                        minlight: min,
                        a: 0,
                        b: 0,
                    }));
                }
                _ => {}
            }
        }
        self.sp.scrollers = (0..self.lv.lines.len()).filter(|&i| self.lv.lines[i].special == 48).collect();
        if self.sp.scrollers.len() > 64 {
            panic!("Too many scrolling wall linedefs!");
        }
        self.sp.activeceilings = [NIL; 30];
        self.sp.activeplats = [NIL; 30];
        self.sp.buttons = [NOBUTTON; 16];
    }

    pub fn player_in_special_sector(&mut self, pn: usize) {
        let m = self.players[pn].mo;
        let s = self.sec_of(m);
        let sec = &mut self.lv.sectors[s];
        if self.mo[m].z != sec.floorheight {
            return;
        }
        let suit = self.players[pn].powers[PW_IRONFEET] != 0;
        let hurt = self.leveltime & 0x1f == 0;
        let dmg = match sec.special {
            5 if !suit => 10,
            7 if !suit => 5,
            5 | 7 => 0,
            4 | 16 => {
                if !suit || self.p_random() < 5 {
                    20
                } else {
                    0
                }
            }
            9 => {
                sec.special = 0;
                self.players[pn].secretcount += 1;
                0
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if hurt {
                    self.damage_mobj(m, NIL, NIL, 20);
                }
                if self.players[pn].health <= 10 {
                    self.exit_level();
                }
                0
            }
            n => panic!("P_PlayerInSpecialSector: unknown special {n}"),
        };
        if dmg != 0 && hurt {
            self.damage_mobj(m, NIL, NIL, dmg);
        }
    }

    // ---------------------------------------------------------------- switches

    fn side_tex(&mut self, sd: usize, w: usize) -> &mut usize {
        let s = &mut self.lv.sides[sd];
        match w {
            0 => &mut s.toptexture,
            1 => &mut s.midtexture,
            _ => &mut s.bottomtexture,
        }
    }

    fn change_switch(&mut self, li: usize, again: bool) {
        if !again {
            self.lv.lines[li].special = 0;
        }
        let l = self.lv.lines[li];
        let sd = l.sidenum[0];
        let s = self.lv.sides[sd];
        let tex = [s.toptexture, s.midtexture, s.bottomtexture];
        let hit = self
            .sp
            .switchlist
            .iter()
            .enumerate()
            .find_map(|(i, t)| tex.iter().position(|x| x == t).map(|w| (i, w)));
        let Some((i, w)) = hit else { return };
        let b0 = self.sp.buttons[0].sector;
        self.s_start(if b0 == NIL { Org::Null } else { Org::Sector(b0) }, sfx_swtchn);
        *self.side_tex(sd, w) = self.sp.switchlist[i ^ 1];
        if !again || self.sp.buttons.iter().any(|b| b.btimer != 0 && b.line == li) {
            return;
        }
        let Some(b) = self.sp.buttons.iter_mut().find(|b| b.btimer == 0) else {
            panic!("P_StartButton: no button slots left!");
        };
        *b = Button { line: li, wher: w, btexture: tex[w], btimer: 35, sector: l.front };
    }

    pub fn update_specials(&mut self) {
        if let Some(t) = &mut self.sp.timer {
            *t -= 1;
            if *t == 0 {
                self.exit_level();
            }
        }
        for a in &self.sp.anims {
            let tr = if a.istexture { &mut self.gfx.textrans } else { &mut self.gfx.flattrans };
            for i in a.basepic..a.basepic + a.numpics {
                tr[i] = a.basepic + ((self.leveltime / a.speed) as usize + i) % a.numpics;
            }
        }
        for i in 0..self.sp.scrollers.len() {
            let l = &self.lv.lines[self.sp.scrollers[i]];
            if l.special == 48 {
                self.lv.sides[l.sidenum[0]].textureoffset += FRACUNIT;
            }
        }
        for i in 0..16 {
            let b = self.sp.buttons[i];
            if b.btimer != 0 {
                self.sp.buttons[i].btimer -= 1;
                if b.btimer == 1 {
                    let sd = self.lv.lines[b.line].sidenum[0];
                    *self.side_tex(sd, b.wher) = b.btexture;
                    self.s_start(Org::Button(i), sfx_swtchn);
                    self.sp.buttons[i] = NOBUTTON;
                }
            }
        }
    }

    // ---------------------------------------------------------------- teleport

    fn ev_teleport(&mut self, li: usize, side: i32, t: usize) -> bool {
        if self.mo[t].flags & MF_MISSILE != 0 || side == 1 {
            return false;
        }
        let tag = self.lv.lines[li].tag;
        for s in 0..self.lv.sectors.len() {
            if self.lv.sectors[s].tag != tag {
                continue;
            }
            for i in 0..self.thinkers.len() {
                let Th::Mobj(m) = self.thinkers[i] else { continue };
                if self.mo[m].removed || self.mo[m].typ != MT_TELEPORTMAN || self.sec_of(m) != s {
                    continue;
                }
                let m = self.mo[m];
                let old = self.mo[t];
                if !self.teleport_move(t, m.x, m.y) {
                    return false;
                }
                let th = &mut self.mo[t];
                if self.gameversion != EXE_FINAL {
                    th.z = th.floorz;
                }
                let z = th.z;
                if th.player != NIL {
                    let p = &mut self.players[th.player];
                    p.viewz = z + p.viewheight;
                }
                let fog = self.spawn_mobj(old.x, old.y, old.z, MT_TFOG);
                self.s_start(Org::Mobj(fog), sfx_telept);
                let an = fine(m.angle);
                let fog = self.spawn_mobj(m.x + 20 * cos(an), m.y + 20 * sin(an), z, MT_TFOG);
                self.s_start(Org::Mobj(fog), sfx_telept);
                let th = &mut self.mo[t];
                if th.player != NIL {
                    th.reactiontime = 18;
                }
                th.angle = m.angle;
                th.momx = 0;
                th.momy = 0;
                th.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------------------------------------------------------------- triggers

    pub fn cross_special_line(&mut self, li: usize, side: i32, t: usize) {
        use {CeilType as C, DoorType as D, FloorType as F, PlatType as P};
        let l = self.lv.lines[li];
        let (sp, tag) = (l.special, l.tag);
        let player = self.mo[t].player != NIL;
        if self.gameversion <= EXE_1_2 {
            if sp > 98 && sp != 104 {
                return;
            }
        } else if !player
            && matches!(
                self.mo[t].typ,
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT
            )
        {
            return;
        }
        if !player && !matches!(sp, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
            return;
        }
        let mut once = true;
        match sp {
            // walk once / walk repeatable pairs share their action
            2 | 86 => {
                self.ev_do_door(tag, D::Open);
            }
            3 | 75 => {
                self.ev_do_door(tag, D::Close);
            }
            4 | 90 => {
                self.ev_do_door(tag, D::Normal);
            }
            16 | 76 => {
                self.ev_do_door(tag, D::Close30ThenOpen);
            }
            108 | 105 => {
                self.ev_do_door(tag, D::BlazeRaise);
            }
            109 | 106 => {
                self.ev_do_door(tag, D::BlazeOpen);
            }
            110 | 107 => {
                self.ev_do_door(tag, D::BlazeClose);
            }
            5 | 91 => {
                self.ev_do_floor(tag, li, F::RaiseFloor);
            }
            19 | 83 => {
                self.ev_do_floor(tag, li, F::LowerFloor);
            }
            30 | 96 => {
                self.ev_do_floor(tag, li, F::RaiseToTexture);
            }
            36 | 98 => {
                self.ev_do_floor(tag, li, F::TurboLower);
            }
            37 | 84 => {
                self.ev_do_floor(tag, li, F::LowerAndChange);
            }
            38 | 82 => {
                self.ev_do_floor(tag, li, F::LowerFloorToLowest);
            }
            56 | 94 => {
                self.ev_do_floor(tag, li, F::RaiseFloorCrush);
            }
            58 | 92 => {
                self.ev_do_floor(tag, li, F::RaiseFloor24);
            }
            59 | 93 => {
                self.ev_do_floor(tag, li, F::RaiseFloor24AndChange);
            }
            119 | 128 => {
                self.ev_do_floor(tag, li, F::RaiseFloorToNearest);
            }
            130 | 129 => {
                self.ev_do_floor(tag, li, F::RaiseFloorTurbo);
            }
            6 | 77 => {
                self.ev_do_ceiling(tag, C::FastCrushAndRaise);
            }
            25 | 73 => {
                self.ev_do_ceiling(tag, C::CrushAndRaise);
            }
            44 | 72 => {
                self.ev_do_ceiling(tag, C::LowerAndCrush);
            }
            141 => {
                self.ev_do_ceiling(tag, C::SilentCrushAndRaise);
            }
            40 => {
                self.ev_do_ceiling(tag, C::RaiseToHighest);
                self.ev_do_floor(tag, li, F::LowerFloorToLowest);
            }
            57 | 74 => {
                self.ev_ceiling_crush_stop(tag);
            }
            8 => {
                self.ev_build_stairs(tag, false);
            }
            100 => {
                self.ev_build_stairs(tag, true);
            }
            10 | 88 => {
                self.ev_do_plat(li, P::DownWaitUpStay, 0);
            }
            22 | 95 => {
                self.ev_do_plat(li, P::RaiseToNearestAndChange, 0);
            }
            53 | 87 => {
                self.ev_do_plat(li, P::PerpetualRaise, 0);
            }
            121 | 120 => {
                self.ev_do_plat(li, P::BlazeDWUS, 0);
            }
            54 | 89 => self.ev_stop_plat(tag),
            12 | 80 => self.ev_light_turn_on(tag, 0),
            13 | 81 => self.ev_light_turn_on(tag, 255),
            35 | 79 => self.ev_light_turn_on(tag, 35),
            17 => {
                for s in 0..self.lv.sectors.len() {
                    if self.lv.sectors[s].tag == tag && self.lv.sectors[s].specialdata == NIL {
                        self.spawn_strobe(s, 35, false);
                    }
                }
            }
            104 => {
                for s in 0..self.lv.sectors.len() {
                    if self.lv.sectors[s].tag == tag {
                        self.lv.sectors[s].lightlevel = self.min_light(s, self.lv.sectors[s].lightlevel);
                    }
                }
            }
            39 | 97 => {
                self.ev_teleport(li, side, t);
            }
            125 | 126 => {
                if player {
                    once = false;
                } else {
                    self.ev_teleport(li, side, t);
                }
            }
            52 => {
                self.exit_level();
                once = false;
            }
            124 => {
                self.secret_exit_level();
                once = false;
            }
            _ => return,
        }
        // repeatable walk lines
        if matches!(sp, 72..=98 | 105..=107 | 120 | 126 | 128 | 129) {
            once = false;
        }
        if once {
            self.lv.lines[li].special = 0;
        }
    }

    pub fn use_special_line(&mut self, t: usize, li: usize, side: i32) -> bool {
        use {CeilType as C, DoorType as D, FloorType as F, PlatType as P};
        let l = self.lv.lines[li];
        let (sp, tag) = (l.special, l.tag);
        if side != 0 && sp != 124 {
            return false;
        }
        if self.mo[t].player == NIL && (l.flags & ML_SECRET != 0 || !matches!(sp, 1 | 32 | 33 | 34)) {
            return false;
        }
        // (action result, texture may be used again)
        let (ok, again) = match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.ev_vertical_door(li, t);
                return true;
            }
            11 => {
                self.change_switch(li, false);
                self.exit_level();
                return true;
            }
            51 => {
                self.change_switch(li, false);
                self.secret_exit_level();
                return true;
            }
            138 | 139 => {
                self.ev_light_turn_on(tag, if sp == 138 { 255 } else { 35 });
                (true, true)
            }
            7 => (self.ev_build_stairs(tag, false), false),
            127 => (self.ev_build_stairs(tag, true), false),
            9 => (self.ev_do_donut(tag), false),
            14 => (self.ev_do_plat(li, P::RaiseAndChange, 32), false),
            15 => (self.ev_do_plat(li, P::RaiseAndChange, 24), false),
            67 => (self.ev_do_plat(li, P::RaiseAndChange, 32), true),
            66 => (self.ev_do_plat(li, P::RaiseAndChange, 24), true),
            20 | 68 => (self.ev_do_plat(li, P::RaiseToNearestAndChange, 0), sp == 68),
            21 | 62 => (self.ev_do_plat(li, P::DownWaitUpStay, 0), sp == 62),
            122 | 123 => (self.ev_do_plat(li, P::BlazeDWUS, 0), sp == 123),
            18 | 69 => (self.ev_do_floor(tag, li, F::RaiseFloorToNearest), sp == 69),
            23 | 60 => (self.ev_do_floor(tag, li, F::LowerFloorToLowest), sp == 60),
            55 | 65 => (self.ev_do_floor(tag, li, F::RaiseFloorCrush), sp == 65),
            71 | 70 => (self.ev_do_floor(tag, li, F::TurboLower), sp == 70),
            101 | 64 => (self.ev_do_floor(tag, li, F::RaiseFloor), sp == 64),
            102 | 45 => (self.ev_do_floor(tag, li, F::LowerFloor), sp == 45),
            131 | 132 => (self.ev_do_floor(tag, li, F::RaiseFloorTurbo), sp == 132),
            140 => (self.ev_do_floor(tag, li, F::RaiseFloor512), false),
            41 | 43 => (self.ev_do_ceiling(tag, C::LowerToFloor), sp == 43),
            49 => (self.ev_do_ceiling(tag, C::CrushAndRaise), false),
            29 | 63 => (self.ev_do_door(tag, D::Normal), sp == 63),
            50 | 42 => (self.ev_do_door(tag, D::Close), sp == 42),
            103 | 61 => (self.ev_do_door(tag, D::Open), sp == 61),
            111 | 114 => (self.ev_do_door(tag, D::BlazeRaise), sp == 114),
            112 | 115 => (self.ev_do_door(tag, D::BlazeOpen), sp == 115),
            113 | 116 => (self.ev_do_door(tag, D::BlazeClose), sp == 116),
            133 | 135 | 137 => (self.ev_locked_door(li, t, D::BlazeOpen), false),
            99 | 134 | 136 => (self.ev_locked_door(li, t, D::BlazeOpen), true),
            _ => return true,
        };
        if ok {
            self.change_switch(li, again);
        }
        true
    }

    pub fn shoot_special_line(&mut self, t: usize, li: usize) {
        let l = self.lv.lines[li];
        if self.mo[t].player == NIL && l.special != 46 {
            return;
        }
        match l.special {
            24 => {
                self.ev_do_floor(l.tag, li, FloorType::RaiseFloor);
                self.change_switch(li, false);
            }
            46 => {
                self.ev_do_door(l.tag, DoorType::Open);
                self.change_switch(li, true);
            }
            47 => {
                self.ev_do_plat(li, PlatType::RaiseToNearestAndChange, 0);
                self.change_switch(li, false);
            }
            _ => {}
        }
    }
}
