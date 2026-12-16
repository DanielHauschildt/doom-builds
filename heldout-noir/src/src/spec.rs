//! Sector and line specials (spec 08).
use crate::fatal;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const UP: i32 = 0;
const DOWN: i32 = 1;
const WAITING: i32 = 2;
const IN_STASIS: i32 = 3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Door = 1,
    Floor,
    Ceiling,
    Plat,
    Flash,
    Strobe,
    Glow,
    Flicker,
}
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
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CeilKind {
    LowerToFloor,
    RaiseToHighest,
    LowerAndCrush,
    CrushAndRaise,
    FastCrushAndRaise,
    SilentCrushAndRaise,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlatKind {
    PerpetualRaise,
    DownWaitUpStay,
    RaiseAndChange,
    RaiseToNearestAndChange,
    BlazeDWUS,
}

/// All sector-special thinkers share one zero-initialised record; each kind uses its own fields.
#[derive(Clone, Copy, Debug)]
pub struct Special {
    pub kind: Kind,
    pub removed: bool,
    /// thinker function is NULL: kept in the list, not run
    pub stasis: bool,
    pub typ: i32,
    pub sector: usize,
    pub topheight: i32,
    pub bottomheight: i32,
    pub speed: i32,
    pub direction: i32,
    pub olddirection: i32,
    pub topwait: i32,
    pub topcountdown: i32,
    pub crush: i32,
    pub newspecial: i32,
    pub texture: i32,
    pub floordestheight: i32,
    pub tag: i32,
    pub low: i32,
    pub high: i32,
    pub wait: i32,
    pub count: i32,
    pub status: i32,
    pub oldstatus: i32,
    pub minlight: i32,
    pub maxlight: i32,
    pub mintime: i32,
    pub maxtime: i32,
    pub darktime: i32,
    pub brighttime: i32,
}
impl Special {
    pub fn new(kind: Kind, sector: usize) -> Special {
        Special {
            kind, sector, removed: false, stasis: false, typ: 0, topheight: 0, bottomheight: 0, speed: 0, direction: 0,
            olddirection: 0, topwait: 0, topcountdown: 0, crush: 0, newspecial: 0, texture: 0, floordestheight: 0, tag: 0,
            low: 0, high: 0, wait: 0, count: 0, status: 0, oldstatus: 0, minlight: 0, maxlight: 0, mintime: 0, maxtime: 0,
            darktime: 0, brighttime: 0,
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub whr: i32,
    pub btexture: i32,
    pub btimer: i32,
    /// sector whose sound origin is used; meaningful while btimer != 0
    pub org: usize,
}
#[derive(Clone, Copy, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(PartialEq, Eq, Clone, Copy)]
enum Res {
    Ok,
    Crushed,
    PastDest,
}

impl Game {
    // ------------------------------------------------------------ init

    pub fn init_switch_list(&mut self) {
        let cut = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Commercial => 3,
            _ => 2,
        };
        for (a, b, ep) in SWITCHES.iter() {
            if *ep <= cut {
                self.switchlist.push(self.res.texture(a.as_bytes()));
                self.switchlist.push(self.res.texture(b.as_bytes()));
            }
        }
    }

    pub fn init_pic_anims(&mut self) {
        for &(tex, end, start, speed) in ANIMDEFS.iter() {
            let (picnum, basepic) = if tex {
                if self.res.check_texture(start.as_bytes()).is_none() {
                    continue;
                }
                (self.res.texture(end.as_bytes()), self.res.texture(start.as_bytes()))
            } else {
                if self.res.wad.check(start).is_none() {
                    continue;
                }
                (self.res.flat(end.as_bytes()), self.res.flat(start.as_bytes()))
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", start, end));
            }
            self.anims.push(Anim { istexture: tex, picnum, basepic, numpics, speed });
        }
    }

    // ------------------------------------------------------------ sector queries

    fn sec_lines(&self, s: usize) -> std::ops::Range<usize> {
        let s = &self.sectors[s];
        s.firstline..s.firstline + s.linecount
    }
    fn next_sector(&self, li: usize, s: usize) -> usize {
        let l = &self.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            NIL
        } else if l.front == s {
            l.back
        } else {
            l.front
        }
    }
    fn neighbours(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sec_lines(s).filter_map(move |i| {
            let o = self.next_sector(self.linebuffer[i], s);
            if o == NIL { None } else { Some(&self.sectors[o]) }
        })
    }
    fn lowest_floor(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.floorheight).fold(self.sectors[s].floorheight, i32::min)
    }
    fn highest_floor(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.floorheight).fold(-500 * FRACUNIT, i32::max)
    }
    fn lowest_ceiling(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.ceilingheight).fold(i32::MAX, i32::min)
    }
    fn highest_ceiling(&self, s: usize) -> i32 {
        self.neighbours(s).map(|o| o.ceilingheight).fold(0, i32::max)
    }
    fn min_light(&self, s: usize, max: i32) -> i32 {
        self.neighbours(s).map(|o| o.lightlevel).fold(max, i32::min)
    }
    fn next_highest_floor(&self, s: usize, current: i32) -> i32 {
        let mut height = current;
        let mut list: Vec<i32> = vec![];
        for o in self.neighbours(s) {
            if o.floorheight > height {
                if list.len() == 21 {
                    height = o.floorheight;
                } else if list.len() == 22 {
                    fatal("Sector with more than 22 adjoining sectors");
                }
                list.push(o.floorheight);
            }
        }
        list.iter().copied().min().unwrap_or(current)
    }
    fn sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.sectors.len() {
            if self.sectors[i].tag == tag {
                return i as i32;
            }
        }
        -1
    }
    /// Tagged sectors without an active mover, evaluated lazily by the caller.
    fn tagged(&self, tag: i32) -> Vec<usize> {
        (0..self.sectors.len()).filter(|&i| self.sectors[i].tag == tag).collect()
    }
    fn busy(&self, s: usize) -> bool {
        self.sectors[s].specialdata != NIL
    }

    fn add_special(&mut self, sp: Special) -> usize {
        self.specials.push(sp);
        let i = self.specials.len() - 1;
        self.thinkers.push(Th::Spec(i));
        i
    }
    /// Adds a mover and registers it as the sector's specialdata.
    fn add_mover(&mut self, sp: Special) -> usize {
        let s = sp.sector;
        let i = self.add_special(sp);
        self.sectors[s].specialdata = i;
        i
    }
    fn finish(&mut self, sp: &mut Special) {
        self.sectors[sp.sector].specialdata = NIL;
        sp.removed = true;
    }

    // ------------------------------------------------------------ T_MovePlane

    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceil: bool, dir: i32) -> Res {
        let cur = if ceil { self.sectors[s].ceilingheight } else { self.sectors[s].floorheight };
        let cr = crush != 0;
        macro_rules! set {
            ($v:expr) => {
                if ceil {
                    self.sectors[s].ceilingheight = $v
                } else {
                    self.sectors[s].floorheight = $v
                }
            };
        }
        let past = if dir == -1 {
            cur - speed < dest
        } else if dir == 1 {
            cur + speed > dest
        } else {
            return Res::Ok;
        };
        if past {
            set!(dest);
            if self.p_change_sector(s, cr) {
                set!(cur);
                self.p_change_sector(s, cr);
            }
            return Res::PastDest;
        }
        set!(if dir == -1 { cur - speed } else { cur + speed });
        let nofit = self.p_change_sector(s, cr);
        if ceil && dir == 1 {
            return Res::Ok;
        }
        if nofit {
            // floors moving down always back off; the other two keep going when crushing
            if crush == 1 && (ceil || dir == 1) {
                return Res::Crushed;
            }
            set!(cur);
            self.p_change_sector(s, cr);
            return Res::Crushed;
        }
        Res::Ok
    }

    // ------------------------------------------------------------ thinkers

    pub fn run_special(&mut self, i: usize) {
        let mut sp = self.specials[i];
        if sp.removed || sp.stasis {
            return;
        }
        match sp.kind {
            Kind::Door => self.t_vertical_door(&mut sp),
            Kind::Floor => self.t_move_floor(&mut sp),
            Kind::Ceiling => self.t_move_ceiling(&mut sp, i),
            Kind::Plat => self.t_plat_raise(&mut sp, i),
            _ => self.t_light(&mut sp),
        }
        self.specials[i] = sp;
    }

    fn t_vertical_door(&mut self, d: &mut Special) {
        const NORMAL: i32 = DoorKind::Normal as i32;
        const CLOSE30: i32 = DoorKind::Close30ThenOpen as i32;
        const CLOSE: i32 = DoorKind::Close as i32;
        const OPEN: i32 = DoorKind::Open as i32;
        const IN5: i32 = DoorKind::RaiseIn5Mins as i32;
        const BRAISE: i32 = DoorKind::BlazeRaise as i32;
        const BOPEN: i32 = DoorKind::BlazeOpen as i32;
        const BCLOSE: i32 = DoorKind::BlazeClose as i32;
        let org = Org::Sec(d.sector);
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        BRAISE => {
                            d.direction = -1;
                            self.sound(org, sfx_bdcls);
                        }
                        NORMAL => {
                            d.direction = -1;
                            self.sound(org, sfx_dorcls);
                        }
                        CLOSE30 => {
                            d.direction = 1;
                            self.sound(org, sfx_doropn);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == IN5 {
                    d.direction = 1;
                    d.typ = NORMAL;
                    self.sound(org, sfx_doropn);
                }
            }
            -1 => {
                let dest = self.sectors[d.sector].floorheight;
                match self.move_plane(d.sector, d.speed, dest, 0, true, -1) {
                    Res::PastDest => match d.typ {
                        BRAISE | BCLOSE => {
                            self.finish(d);
                            self.sound(org, sfx_bdcls);
                        }
                        NORMAL | CLOSE => self.finish(d),
                        CLOSE30 => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    },
                    Res::Crushed if d.typ != BCLOSE && d.typ != CLOSE => {
                        d.direction = 1;
                        self.sound(org, sfx_doropn);
                    }
                    _ => {}
                }
            }
            1 => {
                if self.move_plane(d.sector, d.speed, d.topheight, 0, true, 1) == Res::PastDest {
                    match d.typ {
                        BRAISE | NORMAL => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        CLOSE30 | BOPEN | OPEN => self.finish(d),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn t_move_floor(&mut self, f: &mut Special) {
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        let org = Org::Sec(f.sector);
        if self.leveltime & 7 == 0 {
            self.sound(org, sfx_stnmov);
        }
        if res == Res::PastDest {
            if (f.direction == 1 && f.typ == FloorKind::DonutRaise as i32)
                || (f.direction == -1 && f.typ == FloorKind::LowerAndChange as i32)
            {
                let s = &mut self.sectors[f.sector];
                s.special = f.newspecial;
                s.floorpic = f.texture;
            }
            self.finish(f);
            self.sound(org, sfx_pstop);
        }
    }

    fn remove_active_ceiling(&mut self, c: &mut Special, i: usize) {
        if let Some(k) = self.activeceilings.iter().position(|&a| a == i) {
            self.finish(c);
            self.activeceilings[k] = NIL;
        }
    }

    fn t_move_ceiling(&mut self, c: &mut Special, i: usize) {
        const SILENT: i32 = CeilKind::SilentCrushAndRaise as i32;
        const CRUSH: i32 = CeilKind::CrushAndRaise as i32;
        const FAST: i32 = CeilKind::FastCrushAndRaise as i32;
        const LCRUSH: i32 = CeilKind::LowerAndCrush as i32;
        const LFLOOR: i32 = CeilKind::LowerToFloor as i32;
        const RAISE: i32 = CeilKind::RaiseToHighest as i32;
        let org = Org::Sec(c.sector);
        if c.direction != 1 && c.direction != -1 {
            return;
        }
        let up = c.direction == 1;
        let res = if up {
            self.move_plane(c.sector, c.speed, c.topheight, 0, true, 1)
        } else {
            self.move_plane(c.sector, c.speed, c.bottomheight, c.crush, true, -1)
        };
        if self.leveltime & 7 == 0 && c.typ != SILENT {
            self.sound(org, sfx_stnmov);
        }
        if up {
            if res == Res::PastDest {
                match c.typ {
                    RAISE => self.remove_active_ceiling(c, i),
                    SILENT | FAST | CRUSH => {
                        if c.typ == SILENT {
                            self.sound(org, sfx_pstop);
                        }
                        c.direction = -1;
                    }
                    _ => {}
                }
            }
        } else if res == Res::PastDest {
            match c.typ {
                SILENT | CRUSH | FAST => {
                    if c.typ == SILENT {
                        self.sound(org, sfx_pstop);
                    }
                    if c.typ != FAST {
                        c.speed = FRACUNIT;
                    }
                    c.direction = 1;
                }
                LCRUSH | LFLOOR => self.remove_active_ceiling(c, i),
                _ => {}
            }
        } else if res == Res::Crushed && matches!(c.typ, SILENT | CRUSH | LCRUSH) {
            c.speed = FRACUNIT / 8;
        }
    }

    fn remove_active_plat(&mut self, p: &mut Special, i: usize) {
        match self.activeplats.iter().position(|&a| a == i) {
            Some(k) => {
                self.finish(p);
                self.activeplats[k] = NIL;
            }
            None => fatal("P_RemoveActivePlat: can't find plat!"),
        }
    }

    fn t_plat_raise(&mut self, p: &mut Special, i: usize) {
        const RC: i32 = PlatKind::RaiseAndChange as i32;
        const RN: i32 = PlatKind::RaiseToNearestAndChange as i32;
        const PERP: i32 = PlatKind::PerpetualRaise as i32;
        let org = Org::Sec(p.sector);
        match p.status {
            UP => {
                let res = self.move_plane(p.sector, p.speed, p.high, p.crush, false, 1);
                if (p.typ == RC || p.typ == RN) && self.leveltime & 7 == 0 {
                    self.sound(org, sfx_stnmov);
                }
                if res == Res::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = DOWN;
                    self.sound(org, sfx_pstart);
                } else if res == Res::PastDest {
                    p.count = p.wait;
                    p.status = WAITING;
                    self.sound(org, sfx_pstop);
                    if p.typ != PERP {
                        self.remove_active_plat(p, i);
                    }
                }
            }
            DOWN => {
                if self.move_plane(p.sector, p.speed, p.low, 0, false, -1) == Res::PastDest {
                    p.count = p.wait;
                    p.status = WAITING;
                    self.sound(org, sfx_pstop);
                }
            }
            WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[p.sector].floorheight == p.low { UP } else { DOWN };
                    self.sound(org, sfx_pstart);
                }
            }
            _ => {}
        }
    }

    fn t_light(&mut self, l: &mut Special) {
        if l.kind != Kind::Glow {
            l.count -= 1;
            if l.count != 0 {
                return;
            }
        }
        let cur = self.sectors[l.sector].lightlevel;
        let new = match l.kind {
            Kind::Flicker => {
                let amount = (self.p_random() & 3) * 16;
                l.count = 4;
                if cur - amount < l.minlight { l.minlight } else { l.maxlight - amount }
            }
            Kind::Flash => {
                if cur == l.maxlight {
                    l.count = (self.p_random() & l.mintime) + 1;
                    l.minlight
                } else {
                    l.count = (self.p_random() & l.maxtime) + 1;
                    l.maxlight
                }
            }
            Kind::Strobe => {
                if cur == l.minlight {
                    l.count = l.brighttime;
                    l.maxlight
                } else {
                    l.count = l.darktime;
                    l.minlight
                }
            }
            _ => {
                let mut v = cur;
                if l.direction == -1 {
                    v -= 8;
                    if v <= l.minlight {
                        v += 8;
                        l.direction = 1;
                    }
                } else if l.direction == 1 {
                    v += 8;
                    if v >= l.maxlight {
                        v -= 8;
                        l.direction = -1;
                    }
                }
                v
            }
        };
        self.sectors[l.sector].lightlevel = new as i16 as i32;
    }

    fn spawn_strobe(&mut self, s: usize, dark: i32, insync: bool) {
        let mut l = Special::new(Kind::Strobe, s);
        l.darktime = dark;
        l.brighttime = 5;
        l.maxlight = self.sectors[s].lightlevel;
        l.minlight = self.min_light(s, l.maxlight);
        if l.minlight == l.maxlight {
            l.minlight = 0;
        }
        self.sectors[s].special = 0;
        l.count = if insync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_special(l);
    }

    // ------------------------------------------------------------ level start

    pub fn p_spawn_specials(&mut self) {
        self.leveltimer = None;
        if self.deathmatch != 0 {
            if self.avg_arg {
                self.leveltimer = Some(20 * 60 * 35);
            }
            if let Some(n) = self.timer_arg {
                self.leveltimer = Some(n * 60 * 35);
            }
        }
        for i in 0..self.sectors.len() {
            let light = self.sectors[i].lightlevel;
            match self.sectors[i].special {
                1 => {
                    let mut l = Special::new(Kind::Flash, i);
                    self.sectors[i].special = 0;
                    l.maxlight = light;
                    l.minlight = self.min_light(i, light);
                    l.maxtime = 64;
                    l.mintime = 7;
                    l.count = (self.p_random() & 64) + 1;
                    self.add_special(l);
                }
                2 => self.spawn_strobe(i, 15, false),
                3 => self.spawn_strobe(i, 35, false),
                4 => {
                    self.spawn_strobe(i, 15, false);
                    self.sectors[i].special = 4;
                }
                8 => {
                    let mut l = Special::new(Kind::Glow, i);
                    l.minlight = self.min_light(i, light);
                    l.maxlight = light;
                    l.direction = -1;
                    self.sectors[i].special = 0;
                    self.add_special(l);
                }
                9 => self.totalsecret += 1,
                10 => {
                    let mut d = Special::new(Kind::Door, i);
                    self.sectors[i].special = 0;
                    d.typ = DoorKind::Normal as i32;
                    d.speed = 2 * FRACUNIT;
                    d.topcountdown = 30 * 35;
                    self.add_mover(d);
                }
                12 => self.spawn_strobe(i, 35, true),
                13 => self.spawn_strobe(i, 15, true),
                14 => {
                    let mut d = Special::new(Kind::Door, i);
                    self.sectors[i].special = 0;
                    d.direction = 2;
                    d.typ = DoorKind::RaiseIn5Mins as i32;
                    d.speed = 2 * FRACUNIT;
                    d.topheight = self.lowest_ceiling(i) - 4 * FRACUNIT;
                    d.topwait = 150;
                    d.topcountdown = 5 * 60 * 35;
                    self.add_mover(d);
                }
                17 => {
                    let mut l = Special::new(Kind::Flicker, i);
                    self.sectors[i].special = 0;
                    l.maxlight = light;
                    l.minlight = self.min_light(i, light) + 16;
                    l.count = 4;
                    self.add_special(l);
                }
                _ => {}
            }
        }
        self.linespecials = (0..self.lines.len()).filter(|&i| self.lines[i].special == 48).collect();
        if self.linespecials.len() > 64 {
            fatal("Too many scrolling wall linedefs (Vanilla limit is 64)");
        }
        self.activeceilings = [NIL; 30];
        self.activeplats = [NIL; 30];
        self.buttons = [Button::default(); 16];
    }

    // ------------------------------------------------------------ per tic

    pub fn p_player_in_special_sector(&mut self, p: usize) {
        let m = self.players[p].mo;
        let s = self.subsectors[self.mo[m].subsector].sector;
        if self.mo[m].z != self.sectors[s].floorheight {
            return;
        }
        let suit = self.players[p].powers[PW_IRONFEET] != 0;
        let dt = self.leveltime & 0x1f == 0;
        match self.sectors[s].special {
            5 => {
                if !suit && dt {
                    self.p_damage_mobj(m, NIL, NIL, 10);
                }
            }
            7 => {
                if !suit && dt {
                    self.p_damage_mobj(m, NIL, NIL, 5);
                }
            }
            16 | 4 => {
                if (!suit || self.p_random() < 5) && dt {
                    self.p_damage_mobj(m, NIL, NIL, 20);
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.sectors[s].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if dt {
                    self.p_damage_mobj(m, NIL, NIL, 20);
                }
                if self.players[p].health <= 10 {
                    self.g_exit_level();
                }
            }
            n => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", n)),
        }
    }

    pub fn p_update_specials(&mut self) {
        if let Some(t) = self.leveltimer.as_mut() {
            *t -= 1;
            if *t == 0 {
                self.g_exit_level();
            }
        }
        for a in &self.anims {
            let tr = if a.istexture { &mut self.texturetranslation } else { &mut self.flattranslation };
            for i in a.basepic..a.basepic + a.numpics {
                tr[i as usize] = a.basepic + ((self.leveltime / a.speed + i) % a.numpics);
            }
        }
        for &li in &self.linespecials {
            if self.lines[li].special == 48 {
                self.sides[self.lines[li].side[0]].textureoffset += FRACUNIT;
            }
        }
        for i in 0..16 {
            if self.buttons[i].btimer != 0 {
                self.buttons[i].btimer -= 1;
                if self.buttons[i].btimer == 0 {
                    let b = self.buttons[i];
                    let s = &mut self.sides[self.lines[b.line].side[0]];
                    match b.whr {
                        0 => s.top = b.btexture,
                        1 => s.mid = b.btexture,
                        _ => s.bottom = b.btexture,
                    }
                    self.sound(Org::Btn(i), sfx_swtchn);
                    self.buttons[i] = Button::default();
                }
            }
        }
    }

    // ------------------------------------------------------------ switches

    fn change_switch_texture(&mut self, li: usize, again: bool) {
        if !again {
            self.lines[li].special = 0;
        }
        let snd = if self.lines[li].special == 11 { sfx_swtchx } else { sfx_swtchn };
        let sd = self.lines[li].side[0];
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let s = &mut self.sides[sd];
            let other = self.switchlist[i ^ 1];
            let whr = if t == s.top {
                s.top = other;
                0
            } else if t == s.mid {
                s.mid = other;
                1
            } else if t == s.bottom {
                s.bottom = other;
                2
            } else {
                continue;
            };
            let b0 = &self.buttons[0];
            let org = if b0.btimer != 0 { Org::Sec(b0.org) } else { Org::None };
            self.sound(org, snd);
            if again {
                if self.buttons.iter().any(|b| b.btimer != 0 && b.line == li) {
                    return;
                }
                match self.buttons.iter().position(|b| b.btimer == 0) {
                    Some(k) => {
                        self.buttons[k] = Button { line: li, whr, btexture: t, btimer: 35, org: self.lines[li].front }
                    }
                    None => fatal("P_StartButton: no button slots left!"),
                }
            }
            return;
        }
    }

    // ------------------------------------------------------------ doors

    pub fn ev_do_door(&mut self, tag: i32, k: DoorKind) -> bool {
        use DoorKind::*;
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let mut d = Special::new(Kind::Door, s);
            d.typ = k as i32;
            d.topwait = 150;
            d.speed = 2 * FRACUNIT;
            let ch = self.sectors[s].ceilingheight;
            d.topheight = self.lowest_ceiling(s) - 4 * FRACUNIT;
            let org = Org::Sec(s);
            let mut snd = 0;
            match k {
                BlazeClose => {
                    d.direction = -1;
                    d.speed *= 4;
                    snd = sfx_bdcls;
                }
                Close => {
                    d.direction = -1;
                    snd = sfx_dorcls;
                }
                Close30ThenOpen => {
                    d.topheight = ch;
                    d.direction = -1;
                    snd = sfx_dorcls;
                }
                BlazeRaise | BlazeOpen => {
                    d.direction = 1;
                    d.speed *= 4;
                    if d.topheight != ch {
                        snd = sfx_bdopn;
                    }
                }
                Normal | Open => {
                    d.direction = 1;
                    if d.topheight != ch {
                        snd = sfx_doropn;
                    }
                }
                RaiseIn5Mins => {}
            }
            self.add_mover(d);
            if snd != 0 {
                self.sound(org, snd);
            }
        }
        rtn
    }

    /// Returns true if the player holds one of the two keys of the colour (0 blue, 1 yellow, 2 red).
    fn key_check(&mut self, p: usize, c: usize, msg: &str) -> bool {
        if self.players[p].cards[c] || self.players[p].cards[c + 3] {
            return true;
        }
        self.players[p].message = Some(self.text(msg));
        self.sound(Org::None, sfx_oof);
        false
    }

    fn ev_vertical_door(&mut self, li: usize, m: usize) {
        let p = self.mo[m].player;
        let special = self.lines[li].special;
        let key = match special {
            26 | 32 => Some((0, "PD_BLUEK")),
            27 | 34 => Some((1, "PD_YELLOWK")),
            28 | 33 => Some((2, "PD_REDK")),
            _ => None,
        };
        if let Some((c, msg)) = key {
            if p == NIL || !self.key_check(p, c, msg) {
                return;
            }
        }
        let s = self.lines[li].back;
        if s == NIL {
            fatal("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sd = self.sectors[s].specialdata;
        if sd != NIL && matches!(special, 1 | 26 | 27 | 28 | 117) {
            // specialdata is read as a door whatever it is (08 §16 quirk 14)
            let sp = &mut self.specials[sd];
            let dir = match sp.kind {
                Kind::Ceiling => &mut sp.speed,
                Kind::Floor => &mut sp.newspecial,
                Kind::Plat => &mut sp.wait,
                _ => &mut sp.direction,
            };
            if *dir == -1 {
                *dir = 1;
            } else if p != NIL {
                *dir = -1;
            }
            return;
        }
        let snd = if special == 117 || special == 118 { sfx_bdopn } else { sfx_doropn };
        self.sound(Org::Sec(s), snd);
        let mut d = Special::new(Kind::Door, s);
        d.direction = 1;
        d.speed = 2 * FRACUNIT;
        d.topwait = 150;
        match special {
            31..=34 => {
                d.typ = DoorKind::Open as i32;
                self.lines[li].special = 0;
            }
            117 => {
                d.typ = DoorKind::BlazeRaise as i32;
                d.speed *= 4;
            }
            118 => {
                d.typ = DoorKind::BlazeOpen as i32;
                d.speed *= 4;
                self.lines[li].special = 0;
            }
            _ => d.typ = DoorKind::Normal as i32,
        }
        d.topheight = self.lowest_ceiling(s) - 4 * FRACUNIT;
        self.add_mover(d);
    }

    fn ev_do_locked_door(&mut self, li: usize, k: DoorKind, m: usize) -> bool {
        let p = self.mo[m].player;
        if p == NIL {
            return false;
        }
        let (c, msg) = match self.lines[li].special {
            99 | 133 => (0, "PD_BLUEO"),
            134 | 135 => (2, "PD_REDO"),
            _ => (1, "PD_YELLOWO"),
        };
        if !self.key_check(p, c, msg) {
            return false;
        }
        self.ev_do_door(self.lines[li].tag, k)
    }

    // ------------------------------------------------------------ floors

    pub fn ev_do_floor(&mut self, tag: i32, li: usize, k: FloorKind) -> bool {
        use FloorKind::*;
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let mut f = Special::new(Kind::Floor, s);
            f.typ = k as i32;
            f.speed = FRACUNIT;
            f.direction = 1;
            let fh = self.sectors[s].floorheight;
            let ch = self.sectors[s].ceilingheight;
            match k {
                LowerFloor => {
                    f.direction = -1;
                    f.floordestheight = self.highest_floor(s);
                }
                LowerFloorToLowest => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(s);
                }
                TurboLower => {
                    f.direction = -1;
                    f.speed = 4 * FRACUNIT;
                    f.floordestheight = self.highest_floor(s);
                    if f.floordestheight != fh {
                        f.floordestheight += 8 * FRACUNIT;
                    }
                }
                RaiseFloor | RaiseFloorCrush => {
                    f.floordestheight = self.lowest_ceiling(s).min(ch);
                    if k == RaiseFloorCrush {
                        f.crush = 1;
                        f.floordestheight -= 8 * FRACUNIT;
                    }
                }
                RaiseFloorTurbo => {
                    f.speed = 4 * FRACUNIT;
                    f.floordestheight = self.next_highest_floor(s, fh);
                }
                RaiseFloorToNearest => f.floordestheight = self.next_highest_floor(s, fh),
                RaiseFloor24 => f.floordestheight = fh + 24 * FRACUNIT,
                RaiseFloor512 => f.floordestheight = fh + 512 * FRACUNIT,
                RaiseFloor24AndChange => {
                    f.floordestheight = fh + 24 * FRACUNIT;
                    let fr = self.lines[li].front;
                    self.sectors[s].floorpic = self.sectors[fr].floorpic;
                    self.sectors[s].special = self.sectors[fr].special;
                }
                RaiseToTexture => {
                    let mut min = i32::MAX;
                    for i in self.sec_lines(s) {
                        let l = &self.lines[self.linebuffer[i]];
                        if l.flags & ML_TWOSIDED != 0 {
                            for sd in l.side {
                                if sd != NIL && self.sides[sd].bottom >= 0 {
                                    min = min.min(self.res.textureheight(self.sides[sd].bottom));
                                }
                            }
                        }
                    }
                    f.floordestheight = fh + min;
                }
                LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor(s);
                    f.texture = self.sectors[s].floorpic;
                    let first = self.sectors[s].firstline;
                    let mut sec = s;
                    let mut i = 0;
                    while i < self.sectors[sec].linecount && first + i < self.linebuffer.len() {
                        let l = &self.lines[self.linebuffer[first + i]];
                        if l.flags & ML_TWOSIDED != 0 && l.back != NIL {
                            sec = if l.front == s { l.back } else { l.front };
                            if self.sectors[sec].floorheight == f.floordestheight {
                                f.texture = self.sectors[sec].floorpic;
                                f.newspecial = self.sectors[sec].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                DonutRaise => {}
            }
            self.add_mover(f);
        }
        rtn
    }

    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, size) = if turbo { (4 * FRACUNIT, 16 * FRACUNIT) } else { (FRACUNIT / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.sector_from_tag(tag, secnum);
            if secnum < 0 {
                return rtn;
            }
            let mut s = secnum as usize;
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let mut height = self.sectors[s].floorheight + size;
            let texture = self.sectors[s].floorpic;
            let step = |g: &mut Game, s: usize, h: i32| {
                let mut f = Special::new(Kind::Floor, s);
                f.direction = 1;
                f.speed = speed;
                f.floordestheight = h;
                f.crush = 10;
                g.add_mover(f);
            };
            step(self, s, height);
            'walk: loop {
                for i in self.sec_lines(s) {
                    let l = &self.lines[self.linebuffer[i]];
                    if l.flags & ML_TWOSIDED == 0 || l.front != s || l.back == NIL {
                        continue;
                    }
                    let t = l.back;
                    if self.sectors[t].floorpic != texture {
                        continue;
                    }
                    height += size;
                    if self.busy(t) {
                        continue;
                    }
                    s = t;
                    step(self, s, height);
                    continue 'walk;
                }
                break;
            }
            secnum = s as i32;
        }
    }

    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in self.tagged(tag) {
            if self.busy(s1) {
                continue;
            }
            rtn = true;
            if self.sectors[s1].linecount == 0 {
                continue;
            }
            let s2 = self.next_sector(self.linebuffer[self.sectors[s1].firstline], s1);
            if s2 == NIL {
                continue;
            }
            for i in self.sec_lines(s2) {
                let s3 = self.lines[self.linebuffer[i]].back;
                if s3 == s1 {
                    continue;
                }
                if s3 == NIL {
                    break; // undefined in the original: no donut (13 #23)
                }
                let dest = self.sectors[s3].floorheight;
                let mut a = Special::new(Kind::Floor, s2);
                a.typ = FloorKind::DonutRaise as i32;
                a.direction = 1;
                a.speed = FRACUNIT / 2;
                a.texture = self.sectors[s3].floorpic;
                a.floordestheight = dest;
                self.add_mover(a);
                let mut b = Special::new(Kind::Floor, s1);
                b.typ = FloorKind::LowerFloor as i32;
                b.direction = -1;
                b.speed = FRACUNIT / 2;
                b.floordestheight = dest;
                self.add_mover(b);
                break;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ ceilings

    fn ev_do_ceiling(&mut self, tag: i32, k: CeilKind) -> bool {
        use CeilKind::*;
        let mut rtn = false;
        if matches!(k, FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise) {
            for i in self.activeceilings {
                if i != NIL && self.specials[i].tag == tag && self.specials[i].direction == 0 {
                    let c = &mut self.specials[i];
                    c.direction = c.olddirection;
                    c.stasis = false;
                }
            }
        }
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let mut c = Special::new(Kind::Ceiling, s);
            let fh = self.sectors[s].floorheight;
            c.direction = -1;
            c.speed = FRACUNIT;
            match k {
                FastCrushAndRaise | SilentCrushAndRaise | CrushAndRaise => {
                    c.crush = 1;
                    c.topheight = self.sectors[s].ceilingheight;
                    c.bottomheight = fh + 8 * FRACUNIT;
                    if k == FastCrushAndRaise {
                        c.speed = 2 * FRACUNIT;
                    }
                }
                LowerAndCrush => c.bottomheight = fh + 8 * FRACUNIT,
                LowerToFloor => c.bottomheight = fh,
                RaiseToHighest => {
                    c.topheight = self.highest_ceiling(s);
                    c.direction = 1;
                }
            }
            c.tag = self.sectors[s].tag;
            c.typ = k as i32;
            let i = self.add_mover(c);
            if let Some(slot) = self.activeceilings.iter_mut().find(|a| **a == NIL) {
                *slot = i;
            }
        }
        rtn
    }

    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in self.activeceilings {
            if i != NIL && self.specials[i].tag == tag && self.specials[i].direction != 0 {
                let c = &mut self.specials[i];
                c.olddirection = c.direction;
                c.stasis = true;
                c.direction = 0;
                rtn = true;
            }
        }
        rtn
    }

    // ------------------------------------------------------------ plats

    fn ev_do_plat(&mut self, li: usize, k: PlatKind, amount: i32) -> bool {
        use PlatKind::*;
        let tag = self.lines[li].tag;
        let mut rtn = false;
        if k == PerpetualRaise {
            for i in self.activeplats {
                if i != NIL && self.specials[i].tag == tag && self.specials[i].status == IN_STASIS {
                    let p = &mut self.specials[i];
                    p.status = p.oldstatus;
                    p.stasis = false;
                }
            }
        }
        for s in self.tagged(tag) {
            if self.busy(s) {
                continue;
            }
            rtn = true;
            let mut p = Special::new(Kind::Plat, s);
            p.typ = k as i32;
            p.tag = tag;
            let fh = self.sectors[s].floorheight;
            let i = self.add_mover(p);
            let mut snd = sfx_pstart;
            match k {
                RaiseToNearestAndChange | RaiseAndChange => {
                    p.speed = FRACUNIT / 2;
                    self.sectors[s].floorpic = self.sectors[self.lines[li].front].floorpic;
                    if k == RaiseAndChange {
                        p.high = fh + amount * FRACUNIT;
                    } else {
                        p.high = self.next_highest_floor(s, fh);
                        self.sectors[s].special = 0;
                    }
                    p.status = UP;
                    snd = sfx_stnmov;
                }
                DownWaitUpStay | BlazeDWUS => {
                    p.speed = if k == BlazeDWUS { 8 * FRACUNIT } else { 4 * FRACUNIT };
                    p.low = self.lowest_floor(s).min(fh);
                    p.high = fh;
                    p.wait = 105;
                    p.status = DOWN;
                }
                PerpetualRaise => {
                    p.speed = FRACUNIT;
                    p.low = self.lowest_floor(s).min(fh);
                    p.high = self.highest_floor(s).max(fh);
                    p.wait = 105;
                    p.status = self.p_random() & 1;
                }
            }
            self.specials[i] = p;
            self.sound(Org::Sec(s), snd);
            match self.activeplats.iter_mut().find(|a| **a == NIL) {
                Some(slot) => *slot = i,
                None => fatal("P_AddActivePlat: no more plats!"),
            }
        }
        rtn
    }

    fn ev_stop_plat(&mut self, tag: i32) {
        for i in self.activeplats {
            if i != NIL && self.specials[i].status != IN_STASIS && self.specials[i].tag == tag {
                let p = &mut self.specials[i];
                p.oldstatus = p.status;
                p.status = IN_STASIS;
                p.stasis = true;
            }
        }
    }

    // ------------------------------------------------------------ lights

    fn ev_start_light_strobing(&mut self, tag: i32) {
        for s in self.tagged(tag) {
            if !self.busy(s) {
                self.spawn_strobe(s, 35, false);
            }
        }
    }
    fn ev_light_turn_on(&mut self, tag: i32, bright: i32) {
        let mut b = bright;
        for s in self.tagged(tag) {
            if b == 0 {
                b = self.neighbours(s).map(|o| o.lightlevel).fold(0, i32::max);
            }
            self.sectors[s].lightlevel = b;
        }
    }
    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in self.tagged(tag) {
            self.sectors[s].lightlevel = self.min_light(s, self.sectors[s].lightlevel);
        }
    }

    // ------------------------------------------------------------ teleport

    fn ev_teleport(&mut self, li: usize, side: i32, t: usize) -> bool {
        if self.mo[t].flags & MF_MISSILE != 0 || side == 1 {
            return false;
        }
        let tag = self.lines[li].tag;
        for s in self.tagged(tag) {
            for k in 0..self.thinkers.len() {
                let Th::Mobj(m) = self.thinkers[k] else { continue };
                let o = &self.mo[m];
                if o.removed || o.typ != MT_TELEPORTMAN || self.subsectors[o.subsector].sector != s {
                    continue;
                }
                let (mx, my, ma) = (o.x, o.y, o.angle);
                let (ox, oy, oz) = (self.mo[t].x, self.mo[t].y, self.mo[t].z);
                if !self.p_teleport_move(t, mx, my) {
                    return false;
                }
                let th = &mut self.mo[t];
                if self.gameversion != EXE_FINAL {
                    th.z = th.floorz;
                }
                let z = th.z;
                let p = th.player;
                if p != NIL {
                    self.players[p].viewz = z + self.players[p].viewheight;
                }
                let f = self.p_spawn_mobj(ox, oy, oz, MT_TFOG);
                self.sound(Org::Mo(f), sfx_telept);
                let an = ma >> 19;
                let f = self.p_spawn_mobj(mx + 20 * finecosine(an), my + 20 * finesine(an), z, MT_TFOG);
                self.sound(Org::Mo(f), sfx_telept);
                let th = &mut self.mo[t];
                if p != NIL {
                    th.reactiontime = 18;
                }
                th.angle = ma;
                th.momx = 0;
                th.momy = 0;
                th.momz = 0;
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------ triggers

    pub fn p_cross_special_line(&mut self, li: usize, side: i32, t: usize) {
        use CeilKind::*;
        use DoorKind::*;
        use FloorKind::*;
        use PlatKind::*;
        let sp = self.lines[li].special;
        let tag = self.lines[li].tag;
        let player = self.mo[t].player != NIL;
        if !player {
            if matches!(self.mo[t].typ, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) {
                return;
            }
            if !matches!(sp, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let mut once = true;
        match sp {
            2 => _ = self.ev_do_door(tag, Open),
            3 => _ = self.ev_do_door(tag, Close),
            4 => _ = self.ev_do_door(tag, Normal),
            5 => _ = self.ev_do_floor(tag, li, RaiseFloor),
            6 => _ = self.ev_do_ceiling(tag, FastCrushAndRaise),
            8 => _ = self.ev_build_stairs(tag, false),
            10 => _ = self.ev_do_plat(li, DownWaitUpStay, 0),
            12 => self.ev_light_turn_on(tag, 0),
            13 => self.ev_light_turn_on(tag, 255),
            16 => _ = self.ev_do_door(tag, Close30ThenOpen),
            17 => self.ev_start_light_strobing(tag),
            19 => _ = self.ev_do_floor(tag, li, LowerFloor),
            22 => _ = self.ev_do_plat(li, RaiseToNearestAndChange, 0),
            25 => _ = self.ev_do_ceiling(tag, CrushAndRaise),
            30 => _ = self.ev_do_floor(tag, li, RaiseToTexture),
            35 => self.ev_light_turn_on(tag, 35),
            36 => _ = self.ev_do_floor(tag, li, TurboLower),
            37 => _ = self.ev_do_floor(tag, li, LowerAndChange),
            38 => _ = self.ev_do_floor(tag, li, LowerFloorToLowest),
            39 => _ = self.ev_teleport(li, side, t),
            40 => {
                self.ev_do_ceiling(tag, RaiseToHighest);
                self.ev_do_floor(tag, li, LowerFloorToLowest);
            }
            44 => _ = self.ev_do_ceiling(tag, LowerAndCrush),
            53 => _ = self.ev_do_plat(li, PerpetualRaise, 0),
            54 => self.ev_stop_plat(tag),
            56 => _ = self.ev_do_floor(tag, li, RaiseFloorCrush),
            57 => _ = self.ev_ceiling_crush_stop(tag),
            58 => _ = self.ev_do_floor(tag, li, RaiseFloor24),
            59 => _ = self.ev_do_floor(tag, li, RaiseFloor24AndChange),
            100 => _ = self.ev_build_stairs(tag, true),
            104 => self.ev_turn_tag_lights_off(tag),
            108 => _ = self.ev_do_door(tag, BlazeRaise),
            109 => _ = self.ev_do_door(tag, BlazeOpen),
            110 => _ = self.ev_do_door(tag, BlazeClose),
            119 => _ = self.ev_do_floor(tag, li, RaiseFloorToNearest),
            121 => _ = self.ev_do_plat(li, BlazeDWUS, 0),
            130 => _ = self.ev_do_floor(tag, li, RaiseFloorTurbo),
            141 => _ = self.ev_do_ceiling(tag, SilentCrushAndRaise),
            125 => {
                if !player {
                    self.ev_teleport(li, side, t);
                } else {
                    once = false;
                }
            }
            _ => {
                once = false;
                match sp {
                    52 => self.g_exit_level(),
                    124 => self.g_secret_exit_level(),
                    72 => _ = self.ev_do_ceiling(tag, LowerAndCrush),
                    73 => _ = self.ev_do_ceiling(tag, CrushAndRaise),
                    74 => _ = self.ev_ceiling_crush_stop(tag),
                    75 => _ = self.ev_do_door(tag, Close),
                    76 => _ = self.ev_do_door(tag, Close30ThenOpen),
                    77 => _ = self.ev_do_ceiling(tag, FastCrushAndRaise),
                    79 => self.ev_light_turn_on(tag, 35),
                    80 => self.ev_light_turn_on(tag, 0),
                    81 => self.ev_light_turn_on(tag, 255),
                    82 => _ = self.ev_do_floor(tag, li, LowerFloorToLowest),
                    83 => _ = self.ev_do_floor(tag, li, LowerFloor),
                    84 => _ = self.ev_do_floor(tag, li, LowerAndChange),
                    86 => _ = self.ev_do_door(tag, Open),
                    87 => _ = self.ev_do_plat(li, PerpetualRaise, 0),
                    88 => _ = self.ev_do_plat(li, DownWaitUpStay, 0),
                    89 => self.ev_stop_plat(tag),
                    90 => _ = self.ev_do_door(tag, Normal),
                    91 => _ = self.ev_do_floor(tag, li, RaiseFloor),
                    92 => _ = self.ev_do_floor(tag, li, RaiseFloor24),
                    93 => _ = self.ev_do_floor(tag, li, RaiseFloor24AndChange),
                    94 => _ = self.ev_do_floor(tag, li, RaiseFloorCrush),
                    95 => _ = self.ev_do_plat(li, RaiseToNearestAndChange, 0),
                    96 => _ = self.ev_do_floor(tag, li, RaiseToTexture),
                    97 => _ = self.ev_teleport(li, side, t),
                    98 => _ = self.ev_do_floor(tag, li, TurboLower),
                    105 => _ = self.ev_do_door(tag, BlazeRaise),
                    106 => _ = self.ev_do_door(tag, BlazeOpen),
                    107 => _ = self.ev_do_door(tag, BlazeClose),
                    120 => _ = self.ev_do_plat(li, BlazeDWUS, 0),
                    126 if !player => _ = self.ev_teleport(li, side, t),
                    128 => _ = self.ev_do_floor(tag, li, RaiseFloorToNearest),
                    129 => _ = self.ev_do_floor(tag, li, RaiseFloorTurbo),
                    _ => {}
                }
            }
        }
        if once {
            self.lines[li].special = 0;
        }
    }

    pub fn p_use_special_line(&mut self, t: usize, li: usize, side: i32) -> bool {
        use CeilKind::*;
        use DoorKind::*;
        use FloorKind::*;
        use PlatKind::*;
        let l = &self.lines[li];
        let (sp, tag) = (l.special, l.tag);
        if side != 0 && sp != 124 {
            return false;
        }
        if self.mo[t].player == NIL && (l.flags & ML_SECRET != 0 || !matches!(sp, 1 | 32 | 33 | 34)) {
            return false;
        }
        // (activated, repeatable)
        let (ok, again) = match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.ev_vertical_door(li, t);
                return true;
            }
            11 => {
                self.change_switch_texture(li, false);
                self.g_exit_level();
                return true;
            }
            51 => {
                self.change_switch_texture(li, false);
                self.g_secret_exit_level();
                return true;
            }
            138 | 139 => {
                self.ev_light_turn_on(tag, if sp == 138 { 255 } else { 35 });
                (true, true)
            }
            7 => (self.ev_build_stairs(tag, false), false),
            9 => (self.ev_do_donut(tag), false),
            14 => (self.ev_do_plat(li, RaiseAndChange, 32), false),
            15 => (self.ev_do_plat(li, RaiseAndChange, 24), false),
            18 => (self.ev_do_floor(tag, li, RaiseFloorToNearest), false),
            20 => (self.ev_do_plat(li, RaiseToNearestAndChange, 0), false),
            21 => (self.ev_do_plat(li, DownWaitUpStay, 0), false),
            23 => (self.ev_do_floor(tag, li, LowerFloorToLowest), false),
            29 => (self.ev_do_door(tag, Normal), false),
            41 => (self.ev_do_ceiling(tag, LowerToFloor), false),
            49 => (self.ev_do_ceiling(tag, CrushAndRaise), false),
            50 => (self.ev_do_door(tag, Close), false),
            55 => (self.ev_do_floor(tag, li, RaiseFloorCrush), false),
            71 => (self.ev_do_floor(tag, li, TurboLower), false),
            101 => (self.ev_do_floor(tag, li, RaiseFloor), false),
            102 => (self.ev_do_floor(tag, li, LowerFloor), false),
            103 => (self.ev_do_door(tag, Open), false),
            111 => (self.ev_do_door(tag, BlazeRaise), false),
            112 => (self.ev_do_door(tag, BlazeOpen), false),
            113 => (self.ev_do_door(tag, BlazeClose), false),
            122 => (self.ev_do_plat(li, BlazeDWUS, 0), false),
            127 => (self.ev_build_stairs(tag, true), false),
            131 => (self.ev_do_floor(tag, li, RaiseFloorTurbo), false),
            133 | 135 | 137 => (self.ev_do_locked_door(li, BlazeOpen, t), false),
            140 => (self.ev_do_floor(tag, li, RaiseFloor512), false),
            42 => (self.ev_do_door(tag, Close), true),
            43 => (self.ev_do_ceiling(tag, LowerToFloor), true),
            45 => (self.ev_do_floor(tag, li, LowerFloor), true),
            60 => (self.ev_do_floor(tag, li, LowerFloorToLowest), true),
            61 => (self.ev_do_door(tag, Open), true),
            62 => (self.ev_do_plat(li, DownWaitUpStay, 1), true),
            63 => (self.ev_do_door(tag, Normal), true),
            64 => (self.ev_do_floor(tag, li, RaiseFloor), true),
            65 => (self.ev_do_floor(tag, li, RaiseFloorCrush), true),
            66 => (self.ev_do_plat(li, RaiseAndChange, 24), true),
            67 => (self.ev_do_plat(li, RaiseAndChange, 32), true),
            68 => (self.ev_do_plat(li, RaiseToNearestAndChange, 0), true),
            69 => (self.ev_do_floor(tag, li, RaiseFloorToNearest), true),
            70 => (self.ev_do_floor(tag, li, TurboLower), true),
            114 => (self.ev_do_door(tag, BlazeRaise), true),
            115 => (self.ev_do_door(tag, BlazeOpen), true),
            116 => (self.ev_do_door(tag, BlazeClose), true),
            123 => (self.ev_do_plat(li, BlazeDWUS, 0), true),
            132 => (self.ev_do_floor(tag, li, RaiseFloorTurbo), true),
            99 | 134 | 136 => (self.ev_do_locked_door(li, BlazeOpen, t), true),
            _ => (false, false),
        };
        if ok {
            self.change_switch_texture(li, again);
        }
        true
    }

    pub fn p_shoot_special_line(&mut self, t: usize, li: usize) {
        let sp = self.lines[li].special;
        let tag = self.lines[li].tag;
        if self.mo[t].player == NIL && sp != 46 {
            return;
        }
        match sp {
            24 => {
                self.ev_do_floor(tag, li, FloorKind::RaiseFloor);
                self.change_switch_texture(li, false);
            }
            46 => {
                self.ev_do_door(tag, DoorKind::Open);
                self.change_switch_texture(li, true);
            }
            47 => {
                self.ev_do_plat(li, PlatKind::RaiseToNearestAndChange, 0);
                self.change_switch_texture(li, false);
            }
            _ => {}
        }
    }
}
