//! Line and sector specials: triggers, doors, floors, ceilings, plats, lights,
//! switches, teleporters and animated surfaces.
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

// vldoor_e
pub const DR_NORMAL: i32 = 0;
pub const DR_CLOSE30_OPEN: i32 = 1;
pub const DR_CLOSE: i32 = 2;
pub const DR_OPEN: i32 = 3;
pub const DR_RAISE_IN_5: i32 = 4;
pub const DR_BLAZE_RAISE: i32 = 5;
pub const DR_BLAZE_OPEN: i32 = 6;
pub const DR_BLAZE_CLOSE: i32 = 7;
// floor_e
pub const FL_LOWER: i32 = 0;
pub const FL_LOWER_TO_LOWEST: i32 = 1;
pub const FL_TURBO_LOWER: i32 = 2;
pub const FL_RAISE: i32 = 3;
pub const FL_RAISE_TO_NEAREST: i32 = 4;
pub const FL_RAISE_TO_TEXTURE: i32 = 5;
pub const FL_LOWER_AND_CHANGE: i32 = 6;
pub const FL_RAISE24: i32 = 7;
pub const FL_RAISE24_CHANGE: i32 = 8;
pub const FL_RAISE_CRUSH: i32 = 9;
pub const FL_RAISE_TURBO: i32 = 10;
pub const FL_DONUT_RAISE: i32 = 11;
pub const FL_RAISE512: i32 = 12;
// ceiling_e
const CL_LOWER_TO_FLOOR: i32 = 0;
const CL_RAISE_TO_HIGHEST: i32 = 1;
const CL_LOWER_AND_CRUSH: i32 = 2;
const CL_CRUSH_AND_RAISE: i32 = 3;
const CL_FAST_CRUSH: i32 = 4;
const CL_SILENT_CRUSH: i32 = 5;
// plattype_e
const PL_PERPETUAL: i32 = 0;
const PL_DWUS: i32 = 1;
const PL_RAISE_CHANGE: i32 = 2;
const PL_RAISE_NEAREST_CHANGE: i32 = 3;
const PL_BLAZE_DWUS: i32 = 4;
// plat_e
const UP: i32 = 0;
const DOWN: i32 = 1;
const WAITING: i32 = 2;
const IN_STASIS: i32 = 3;

const VDOORSPEED: i32 = 2 * FU;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: i32 = FU;
const CEILSPEED: i32 = FU;
const PLATSPEED: i32 = FU;
const GLOWSPEED: i32 = 8;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;
const BUTTONTIME: i32 = 35;

#[derive(PartialEq, Clone, Copy)]
enum Moved {
    Ok,
    Crushed,
    PastDest,
}

static ANIMDEFS: &[(bool, &str, &str)] = &[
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

/// Switch texture name stems (SW1xxx / SW2xxx) by the game version that introduced them.
static SWITCHES: [&str; 3] = [
    "BRCOM BRN1 BRN2 BRNGN BROWN COMM COMP DIRT EXIT GRAY GRAY1 METAL PIPE SLAD STARG STON1 STON2 STONE STRTN",
    "BLUE CMT GARG GSTON HOT LION SATYR SKIN VINE WOOD",
    "PANEL ROCK MET2 WDMET BRIK MOD1 ZIM STON6 TEK MARB SKULL",
];

impl Game {
    pub fn init_switch_list(&mut self) {
        let n = if self.res.commercial { 3 } else { 2 };
        for set in &SWITCHES[..n] {
            for s in set.split(' ') {
                self.switchlist.push(self.res.texture_num(&format!("SW1{s}")));
                self.switchlist.push(self.res.texture_num(&format!("SW2{s}")));
            }
        }
    }

    pub fn init_pic_anims(&mut self) {
        for &(istexture, end, start) in ANIMDEFS {
            let f = |n: &str| if istexture { self.res.check_texture(n) } else { self.res.check_flat(n) };
            // different episode?
            let Some(basepic) = f(start) else { continue };
            let numpics = f(end).expect("animation end missing") - basepic + 1;
            if numpics < 2 {
                panic!("P_InitPicAnims: bad cycle from {start} to {end}");
            }
            self.anims.push(Animation { istexture, basepic, numpics, speed: 8 });
        }
    }

    // ---- utilities ----

    fn sec_lines(&self, sec: usize) -> std::ops::Range<usize> {
        let s = &self.sectors[sec];
        s.linestart..s.linestart + s.linecount
    }

    fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        let s = if l.front == sec { l.back } else { l.front };
        (s != NIL).then_some(s)
    }

    fn neighbors(&self, sec: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sec_lines(sec).filter_map(move |i| self.next_sector(self.linebuffer[i], sec)).map(|s| &self.sectors[s])
    }

    fn lowest_floor_surrounding(&self, sec: usize) -> i32 {
        self.neighbors(sec).map(|s| s.floorheight).fold(self.sectors[sec].floorheight, i32::min)
    }
    fn highest_floor_surrounding(&self, sec: usize) -> i32 {
        self.neighbors(sec).map(|s| s.floorheight).fold(-500 * FU, i32::max)
    }
    fn next_highest_floor(&self, sec: usize, current: i32) -> i32 {
        let mut height = current;
        let mut list: Vec<i32> = Vec::new();
        for s in self.neighbors(sec) {
            if s.floorheight > height {
                // emulation of the stack overflow of the 20 entry height list
                if list.len() == 21 {
                    height = s.floorheight;
                } else if list.len() == 22 {
                    panic!("Sector with more than 22 adjoining sectors. Vanilla will crash here");
                }
                list.push(s.floorheight);
            }
        }
        list.into_iter().min().unwrap_or(current)
    }
    fn lowest_ceiling_surrounding(&self, sec: usize) -> i32 {
        self.neighbors(sec).map(|s| s.ceilingheight).fold(i32::MAX, i32::min)
    }
    fn highest_ceiling_surrounding(&self, sec: usize) -> i32 {
        self.neighbors(sec).map(|s| s.ceilingheight).fold(0, i32::max)
    }
    fn min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        self.neighbors(sec).map(|s| s.lightlevel).fold(max, i32::min)
    }

    /// The next sector after `start` (or from the beginning) with the given tag.
    fn next_tagged(&self, tag: i32, start: i32) -> i32 {
        ((start + 1) as usize..self.sectors.len()).find(|&i| self.sectors[i].tag == tag).map_or(-1, |i| i as i32)
    }

    // ---- plane movement ----

    fn move_plane(&mut self, sec: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Moved {
        fn h(s: &mut Sector, ceiling: bool) -> &mut i32 {
            if ceiling { &mut s.ceilingheight } else { &mut s.floorheight }
        }
        let lastpos = *h(&mut self.sectors[sec], ceiling);
        let past = if dir < 0 { lastpos.wrapping_sub(speed) < dest } else { lastpos.wrapping_add(speed) > dest };
        if past {
            *h(&mut self.sectors[sec], ceiling) = dest;
            if self.change_sector(sec, crush) {
                *h(&mut self.sectors[sec], ceiling) = lastpos;
                self.change_sector(sec, crush);
            }
            return Moved::PastDest;
        }
        *h(&mut self.sectors[sec], ceiling) = if dir < 0 { lastpos - speed } else { lastpos + speed };
        let flag = self.change_sector(sec, crush);
        if ceiling && dir > 0 {
            return Moved::Ok; // raising a ceiling never crushes
        }
        if flag {
            // a floor moving down always backs off, the others keep crushing if told to
            if (ceiling || dir > 0) && crush == 1 {
                return Moved::Crushed;
            }
            *h(&mut self.sectors[sec], ceiling) = lastpos;
            self.change_sector(sec, crush);
            return Moved::Crushed;
        }
        Moved::Ok
    }

    /// Ends the mover `th` of sector `sec`.
    fn mover_done(&mut self, sec: usize, th: usize) {
        self.sectors[sec].specialdata = NIL;
        self.remove_thinker(th);
    }

    // ---- doors ----

    pub fn t_vertical_door(&mut self, i: usize, th: usize) {
        let d = self.doors[i];
        let sec = d.sector;
        match d.direction {
            0 => {
                self.doors[i].topcountdown -= 1;
                if self.doors[i].topcountdown == 0 {
                    match d.typ {
                        DR_BLAZE_RAISE => {
                            self.doors[i].direction = -1; // time to go back down
                            self.sound_sec(sec, sfx_bdcls);
                        }
                        DR_NORMAL => {
                            self.doors[i].direction = -1;
                            self.sound_sec(sec, sfx_dorcls);
                        }
                        DR_CLOSE30_OPEN => {
                            self.doors[i].direction = 1;
                            self.sound_sec(sec, sfx_doropn);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                self.doors[i].topcountdown -= 1;
                if self.doors[i].topcountdown == 0 && d.typ == DR_RAISE_IN_5 {
                    self.doors[i].direction = 1;
                    self.doors[i].typ = DR_NORMAL;
                    self.sound_sec(sec, sfx_doropn);
                }
            }
            -1 => {
                let floor = self.sectors[sec].floorheight;
                match self.move_plane(sec, d.speed, floor, 0, true, -1) {
                    Moved::PastDest => match d.typ {
                        DR_BLAZE_RAISE | DR_BLAZE_CLOSE => {
                            self.mover_done(sec, th);
                            self.sound_sec(sec, sfx_bdcls);
                        }
                        DR_NORMAL | DR_CLOSE => self.mover_done(sec, th),
                        DR_CLOSE30_OPEN => {
                            self.doors[i].direction = 0;
                            self.doors[i].topcountdown = 35 * 30;
                        }
                        _ => {}
                    },
                    Moved::Crushed => {
                        if d.typ != DR_BLAZE_CLOSE && d.typ != DR_CLOSE {
                            self.doors[i].direction = 1;
                            self.sound_sec(sec, sfx_doropn);
                        }
                    }
                    Moved::Ok => {}
                }
            }
            1 => {
                if self.move_plane(sec, d.speed, d.topheight, 0, true, 1) == Moved::PastDest {
                    match d.typ {
                        DR_BLAZE_RAISE | DR_NORMAL => {
                            self.doors[i].direction = 0; // wait at top
                            self.doors[i].topcountdown = d.topwait;
                        }
                        DR_CLOSE30_OPEN | DR_BLAZE_OPEN | DR_OPEN => self.mover_done(sec, th),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    fn add_door(&mut self, d: Door) {
        let i = self.doors.len();
        let sec = d.sector;
        self.doors.push(d);
        let th = self.add_thinker(Obj::Door(i));
        self.sectors[sec].specialdata = th;
    }

    pub fn do_door_tag(&mut self, tag: i32, typ: i32) -> bool {
        let mut s = -1;
        let mut rtn = false;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return rtn;
            }
            let sec = s as usize;
            if self.sectors[sec].specialdata != NIL {
                continue;
            }
            rtn = true;
            let top = || self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FU);
            let ch = self.sectors[sec].ceilingheight;
            let mut d = Door { typ, sector: sec, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            let mut snd = None;
            match typ {
                DR_BLAZE_CLOSE => {
                    d.topheight = top();
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    snd = Some(sfx_bdcls);
                }
                DR_CLOSE => {
                    d.topheight = top();
                    d.direction = -1;
                    snd = Some(sfx_dorcls);
                }
                DR_CLOSE30_OPEN => {
                    d.topheight = ch;
                    d.direction = -1;
                    snd = Some(sfx_dorcls);
                }
                DR_BLAZE_RAISE | DR_BLAZE_OPEN => {
                    d.direction = 1;
                    d.topheight = top();
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ch {
                        snd = Some(sfx_bdopn);
                    }
                }
                DR_NORMAL | DR_OPEN => {
                    d.direction = 1;
                    d.topheight = top();
                    if d.topheight != ch {
                        snd = Some(sfx_doropn);
                    }
                }
                _ => {}
            }
            self.add_door(d);
            if let Some(x) = snd {
                self.sound_sec(sec, x);
            }
        }
    }

    fn do_door(&mut self, line: usize, typ: i32) -> bool {
        self.do_door_tag(self.lines[line].tag, typ)
    }

    /// True if the player lacks both kinds of the key with color index `c` (0 blue, 1 yellow, 2 red).
    fn lacks_key(&self, p: usize, c: usize) -> bool {
        !self.players[p].cards[c] && !self.players[p].cards[c + 3]
    }

    fn do_locked_door(&mut self, line: usize, typ: i32, thing: usize) -> bool {
        if self.m[thing].player < 0 {
            return false;
        }
        let p = self.m[thing].player as usize;
        let (c, msg) = match self.lines[line].special {
            99 | 133 => (0, "PD_BLUEO"),
            134 | 135 => (2, "PD_REDO"),
            _ => (1, "PD_YELLOWO"),
        };
        if self.lacks_key(p, c) {
            self.message(p, msg);
            self.sound(Org::None, sfx_oof);
            return false;
        }
        self.do_door(line, typ)
    }

    /// Open a door manually, no tag value.
    fn vertical_door(&mut self, line: usize, thing: usize) {
        let special = self.lines[line].special;
        let player = self.m[thing].player;
        // check for locks
        let lock = match special {
            26 | 32 => Some((0, "PD_BLUEK")),
            27 | 34 => Some((1, "PD_YELLOWK")),
            28 | 33 => Some((2, "PD_REDK")),
            _ => None,
        };
        if let Some((c, msg)) = lock {
            if player < 0 {
                return;
            }
            if self.lacks_key(player as usize, c) {
                self.message(player as usize, msg);
                self.sound(Org::None, sfx_oof);
                return;
            }
        }
        // if the sector has an active thinker, use it
        let sn = self.lines[line].sidenum[1];
        if sn == -1 {
            panic!("EV_VerticalDoor: DR special type on 1-sided linedef");
        }
        let sec = self.sides[sn as u16 as usize].sector;
        let th = self.sectors[sec].specialdata;
        if th != NIL && matches!(special, 1 | 26 | 27 | 28 | 117) {
            // The sector's mover need not be a door: the original accesses whatever structure
            // is there as if it was one, so "direction" aliases another field.
            let field: &mut i32 = match self.th[th].obj {
                Obj::Door(i) => &mut self.doors[i].direction,
                Obj::Plat(i) => &mut self.plats[i].wait,
                Obj::Floor(i) => &mut self.floors[i].newspecial,
                Obj::Ceiling(i) => &mut self.ceilings[i].speed,
                _ => return,
            };
            if *field == -1 {
                *field = 1; // go back up
            } else if player >= 0 {
                *field = -1; // start going down immediately (bad guys never close doors)
            }
            return;
        }
        // for proper sound
        self.sound_sec(sec, if special == 117 || special == 118 { sfx_bdopn } else { sfx_doropn });
        // new door thinker
        let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.typ = DR_NORMAL,
            31..=34 => {
                d.typ = DR_OPEN;
                self.lines[line].special = 0;
            }
            117 => {
                d.typ = DR_BLAZE_RAISE;
                d.speed = VDOORSPEED * 4;
            }
            118 => {
                d.typ = DR_BLAZE_OPEN;
                self.lines[line].special = 0;
                d.speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        // find the top and bottom of the movement range
        d.topheight = self.lowest_ceiling_surrounding(sec).wrapping_sub(4 * FU);
        self.add_door(d);
    }

    // ---- floors ----

    pub fn t_move_floor(&mut self, i: usize, th: usize) {
        let f = self.floors[i];
        let res = self.move_plane(f.sector, f.speed, f.floordestheight, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 {
            self.sound_sec(f.sector, sfx_stnmov);
        }
        if res == Moved::PastDest {
            if (f.direction == 1 && f.typ == FL_DONUT_RAISE) || (f.direction == -1 && f.typ == FL_LOWER_AND_CHANGE) {
                self.sectors[f.sector].special = f.newspecial;
                self.sectors[f.sector].floorpic = f.texture;
            }
            self.mover_done(f.sector, th);
            self.sound_sec(f.sector, sfx_pstop);
        }
    }

    fn add_floor(&mut self, f: Floor) {
        let i = self.floors.len();
        let sec = f.sector;
        self.floors.push(f);
        let th = self.add_thinker(Obj::Floor(i));
        self.sectors[sec].specialdata = th;
    }

    /// Sides of the n-th line of a sector (as getSide / getSector address them).
    fn line_side(&self, sec: usize, n: usize, side: usize) -> usize {
        self.lines[self.linebuffer[self.sectors[sec].linestart + n]].sidenum[side] as u16 as usize
    }
    fn line_two_sided(&self, sec: usize, n: usize) -> bool {
        self.linebuffer.get(self.sectors[sec].linestart + n).is_some_and(|&l| self.lines[l].flags & ML_TWOSIDED != 0)
    }

    pub fn do_floor_tag(&mut self, tag: i32, line: usize, typ: i32) -> bool {
        let mut s = -1;
        let mut rtn = false;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return rtn;
            }
            let sec = s as usize;
            // already moving? if so, keep going...
            if self.sectors[sec].specialdata != NIL {
                continue;
            }
            rtn = true;
            let fh = self.sectors[sec].floorheight;
            let ch = self.sectors[sec].ceilingheight;
            let mut f = Floor { typ, sector: sec, direction: 1, speed: FLOORSPEED, ..Default::default() };
            match typ {
                FL_LOWER => {
                    f.direction = -1;
                    f.floordestheight = self.highest_floor_surrounding(sec);
                }
                FL_LOWER_TO_LOWEST => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor_surrounding(sec);
                }
                FL_TURBO_LOWER => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.highest_floor_surrounding(sec);
                    if f.floordestheight != fh {
                        f.floordestheight += 8 * FU;
                    }
                }
                FL_RAISE | FL_RAISE_CRUSH => {
                    f.floordestheight = self.lowest_ceiling_surrounding(sec).min(ch);
                    if typ == FL_RAISE_CRUSH {
                        f.crush = 1;
                        f.floordestheight -= 8 * FU;
                    }
                }
                FL_RAISE_TURBO => {
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.next_highest_floor(sec, fh);
                }
                FL_RAISE_TO_NEAREST => f.floordestheight = self.next_highest_floor(sec, fh),
                FL_RAISE24 => f.floordestheight = fh + 24 * FU,
                FL_RAISE512 => f.floordestheight = fh + 512 * FU,
                FL_RAISE24_CHANGE => {
                    f.floordestheight = fh + 24 * FU;
                    let fr = self.lines[line].front;
                    self.sectors[sec].floorpic = self.sectors[fr].floorpic;
                    self.sectors[sec].special = self.sectors[fr].special;
                }
                FL_RAISE_TO_TEXTURE => {
                    let mut minsize = i32::MAX;
                    for n in 0..self.sectors[sec].linecount {
                        if self.line_two_sided(sec, n) {
                            for sd in 0..2 {
                                let t = self.sides[self.line_side(sec, n, sd)].bottomtexture;
                                if t >= 0 {
                                    minsize = minsize.min(self.res.textures[t as usize].height << 16);
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FL_LOWER_AND_CHANGE => {
                    f.direction = -1;
                    f.floordestheight = self.lowest_floor_surrounding(sec);
                    f.texture = self.sectors[sec].floorpic;
                    // the original reuses "sec" in this loop, which changes the loop bound
                    let mut cur = sec;
                    let mut n = 0;
                    while n < self.sectors[cur].linecount {
                        if self.line_two_sided(sec, n) {
                            let first = self.sides[self.line_side(sec, n, 0)].sector == sec;
                            cur = self.sides[self.line_side(sec, n, first as usize)].sector;
                            if self.sectors[cur].floorheight == f.floordestheight {
                                f.texture = self.sectors[cur].floorpic;
                                f.newspecial = self.sectors[cur].special;
                                break;
                            }
                        }
                        n += 1;
                    }
                }
                _ => {}
            }
            self.add_floor(f);
        }
    }

    fn do_floor(&mut self, line: usize, typ: i32) -> bool {
        self.do_floor_tag(self.lines[line].tag, line, typ)
    }

    fn build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.lines[line].tag;
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FU) } else { (FLOORSPEED / 4, 8 * FU) };
        let mut s = -1;
        let mut rtn = false;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return rtn;
            }
            let mut sec = s as usize;
            if self.sectors[sec].specialdata != NIL {
                continue;
            }
            rtn = true;
            let mut height = self.sectors[sec].floorheight + stairsize;
            // type and crush are never set by the original
            let step = |sector: usize, height: i32| Floor {
                sector, direction: 1, speed, floordestheight: height, typ: FL_LOWER, ..Default::default()
            };
            self.add_floor(step(sec, height));
            let texture = self.sectors[sec].floorpic;
            // find next sector to raise: it is behind a two-sided line whose front is this sector
            'next: loop {
                for n in self.sec_lines(sec) {
                    let l = &self.lines[self.linebuffer[n]];
                    if l.flags & ML_TWOSIDED == 0 || l.front != sec {
                        continue;
                    }
                    let t = l.back;
                    if t == NIL || self.sectors[t].floorpic != texture {
                        continue;
                    }
                    height += stairsize;
                    if self.sectors[t].specialdata != NIL {
                        continue;
                    }
                    sec = t;
                    s = t as i32; // the tag search continues from here, too
                    self.add_floor(step(sec, height));
                    continue 'next;
                }
                break;
            }
        }
    }

    fn do_donut(&mut self, line: usize) -> bool {
        let tag = self.lines[line].tag;
        let mut s = -1;
        let mut rtn = false;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return rtn;
            }
            let s1 = s as usize;
            if self.sectors[s1].specialdata != NIL {
                continue;
            }
            rtn = true;
            let Some(s2) = self.next_sector(self.linebuffer[self.sectors[s1].linestart], s1) else { return rtn };
            for n in self.sec_lines(s2) {
                let s3 = self.lines[self.linebuffer[n]].back;
                if s3 == s1 {
                    continue;
                }
                // a missing back sector reads from address 0 in the original
                let (h, pic) =
                    if s3 == NIL { (0, 0x16) } else { (self.sectors[s3].floorheight, self.sectors[s3].floorpic) };
                // spawn rising slime
                self.add_floor(Floor {
                    typ: FL_DONUT_RAISE, sector: s2, direction: 1, speed: FLOORSPEED / 2, texture: pic,
                    newspecial: 0, floordestheight: h, crush: 0,
                });
                // spawn lowering donut-hole
                self.add_floor(Floor {
                    typ: FL_LOWER, sector: s1, direction: -1, speed: FLOORSPEED / 2, floordestheight: h,
                    ..Default::default()
                });
                break;
            }
        }
    }

    // ---- ceilings ----

    pub fn t_move_ceiling(&mut self, i: usize) {
        let c = self.ceilings[i];
        let sec = c.sector;
        let moving_sound = |g: &mut Game| {
            if g.leveltime & 7 == 0 && c.typ != CL_SILENT_CRUSH {
                g.sound_sec(sec, sfx_stnmov);
            }
        };
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, true, 1);
                moving_sound(self);
                if res == Moved::PastDest {
                    match c.typ {
                        CL_RAISE_TO_HIGHEST => self.remove_active_ceiling(i),
                        CL_SILENT_CRUSH | CL_FAST_CRUSH | CL_CRUSH_AND_RAISE => {
                            if c.typ == CL_SILENT_CRUSH {
                                self.sound_sec(sec, sfx_pstop);
                            }
                            self.ceilings[i].direction = -1;
                        }
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, true, -1);
                moving_sound(self);
                if res == Moved::PastDest {
                    match c.typ {
                        CL_SILENT_CRUSH | CL_CRUSH_AND_RAISE | CL_FAST_CRUSH => {
                            if c.typ == CL_SILENT_CRUSH {
                                self.sound_sec(sec, sfx_pstop);
                            }
                            if c.typ != CL_FAST_CRUSH {
                                self.ceilings[i].speed = CEILSPEED;
                            }
                            self.ceilings[i].direction = 1;
                        }
                        CL_LOWER_AND_CRUSH | CL_LOWER_TO_FLOOR => self.remove_active_ceiling(i),
                        _ => {}
                    }
                } else if res == Moved::Crushed
                    && matches!(c.typ, CL_SILENT_CRUSH | CL_CRUSH_AND_RAISE | CL_LOWER_AND_CRUSH)
                {
                    self.ceilings[i].speed = CEILSPEED / 8;
                }
            }
            _ => {} // in stasis
        }
    }

    fn do_ceiling(&mut self, line: usize, typ: i32) -> bool {
        let tag = self.lines[line].tag;
        // reactivate in-stasis ceilings...for certain types
        if matches!(typ, CL_FAST_CRUSH | CL_SILENT_CRUSH | CL_CRUSH_AND_RAISE) {
            for k in 0..30 {
                let th = self.activeceilings[k];
                if th == NIL {
                    continue;
                }
                let Obj::Ceiling(i) = self.th[th].obj else { continue };
                if self.ceilings[i].tag == tag && self.ceilings[i].direction == 0 {
                    self.ceilings[i].direction = self.ceilings[i].olddirection;
                    self.th[th].func = Func::Active;
                }
            }
        }
        let mut s = -1;
        let mut rtn = false;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return rtn;
            }
            let sec = s as usize;
            if self.sectors[sec].specialdata != NIL {
                continue;
            }
            rtn = true;
            let (fh, ch) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
            let mut c = Ceiling {
                typ, sector: sec, tag: self.sectors[sec].tag, direction: -1, speed: CEILSPEED, ..Default::default()
            };
            match typ {
                CL_FAST_CRUSH => {
                    c.crush = 1;
                    c.topheight = ch;
                    c.bottomheight = fh + 8 * FU;
                    c.speed = CEILSPEED * 2;
                }
                CL_RAISE_TO_HIGHEST => {
                    c.topheight = self.highest_ceiling_surrounding(sec);
                    c.direction = 1;
                }
                _ => {
                    if typ == CL_SILENT_CRUSH || typ == CL_CRUSH_AND_RAISE {
                        c.crush = 1;
                        c.topheight = ch;
                    }
                    c.bottomheight = if typ != CL_LOWER_TO_FLOOR { fh + 8 * FU } else { fh };
                }
            }
            let i = self.ceilings.len();
            self.ceilings.push(c);
            let th = self.add_thinker(Obj::Ceiling(i));
            self.sectors[sec].specialdata = th;
            if let Some(k) = self.activeceilings.iter().position(|&t| t == NIL) {
                self.activeceilings[k] = th;
            }
        }
    }

    fn remove_active_ceiling(&mut self, i: usize) {
        for k in 0..30 {
            let th = self.activeceilings[k];
            if th != NIL && self.th[th].obj == Obj::Ceiling(i) {
                self.mover_done(self.ceilings[i].sector, th);
                self.activeceilings[k] = NIL;
                break;
            }
        }
    }

    fn ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.lines[line].tag;
        let mut rtn = false;
        for k in 0..30 {
            let th = self.activeceilings[k];
            if th == NIL {
                continue;
            }
            let Obj::Ceiling(i) = self.th[th].obj else { continue };
            let c = &mut self.ceilings[i];
            if c.tag == tag && c.direction != 0 {
                c.olddirection = c.direction;
                c.direction = 0; // in-stasis
                self.th[th].func = Func::Null;
                rtn = true;
            }
        }
        rtn
    }

    // ---- plats ----

    pub fn t_plat_raise(&mut self, i: usize) {
        let p = self.plats[i];
        let sec = p.sector;
        match p.status {
            UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                let change = p.typ == PL_RAISE_CHANGE || p.typ == PL_RAISE_NEAREST_CHANGE;
                if change && self.leveltime & 7 == 0 {
                    self.sound_sec(sec, sfx_stnmov);
                }
                if res == Moved::Crushed && p.crush == 0 {
                    self.plats[i].count = p.wait;
                    self.plats[i].status = DOWN;
                    self.sound_sec(sec, sfx_pstart);
                } else if res == Moved::PastDest {
                    self.plats[i].count = p.wait;
                    self.plats[i].status = WAITING;
                    self.sound_sec(sec, sfx_pstop);
                    if p.typ != PL_PERPETUAL {
                        self.remove_active_plat(i);
                    }
                }
            }
            DOWN => {
                if self.move_plane(sec, p.speed, p.low, 0, false, -1) == Moved::PastDest {
                    self.plats[i].count = p.wait;
                    self.plats[i].status = WAITING;
                    self.sound_sec(sec, sfx_pstop);
                }
            }
            WAITING => {
                self.plats[i].count -= 1;
                if self.plats[i].count == 0 {
                    self.plats[i].status = if self.sectors[sec].floorheight == p.low { UP } else { DOWN };
                    self.sound_sec(sec, sfx_pstart);
                }
            }
            _ => {}
        }
    }

    fn do_plat(&mut self, line: usize, typ: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
        // activate all plats that are in stasis
        if typ == PL_PERPETUAL {
            for k in 0..30 {
                let th = self.activeplats[k];
                if th == NIL {
                    continue;
                }
                let Obj::Plat(i) = self.th[th].obj else { continue };
                if self.plats[i].tag == tag && self.plats[i].status == IN_STASIS {
                    self.plats[i].status = self.plats[i].oldstatus;
                    self.th[th].func = Func::Active;
                }
            }
        }
        let mut s = -1;
        let mut rtn = false;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return rtn;
            }
            let sec = s as usize;
            if self.sectors[sec].specialdata != NIL {
                continue;
            }
            rtn = true;
            let fh = self.sectors[sec].floorheight;
            let mut p = Plat { typ, sector: sec, tag, ..Default::default() };
            let snd;
            match typ {
                PL_RAISE_NEAREST_CHANGE | PL_RAISE_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.sides[self.lines[line].sidenum[0] as u16 as usize].sector;
                    self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                    if typ == PL_RAISE_NEAREST_CHANGE {
                        p.high = self.next_highest_floor(sec, fh);
                        self.sectors[sec].special = 0; // no more damage, if applicable
                    } else {
                        p.high = fh + amount * FU;
                    }
                    p.status = UP;
                    snd = sfx_stnmov;
                }
                PL_DWUS | PL_BLAZE_DWUS => {
                    p.speed = PLATSPEED * if typ == PL_DWUS { 4 } else { 8 };
                    p.low = self.lowest_floor_surrounding(sec).min(fh);
                    p.high = fh;
                    p.wait = 35 * 3;
                    p.status = DOWN;
                    snd = sfx_pstart;
                }
                _ => {
                    p.speed = PLATSPEED;
                    p.low = self.lowest_floor_surrounding(sec).min(fh);
                    p.high = self.highest_floor_surrounding(sec).max(fh);
                    p.wait = 35 * 3;
                    p.status = self.random() & 1;
                    snd = sfx_pstart;
                }
            }
            let i = self.plats.len();
            self.plats.push(p);
            let th = self.add_thinker(Obj::Plat(i));
            self.sectors[sec].specialdata = th;
            self.sound_sec(sec, snd);
            match self.activeplats.iter().position(|&t| t == NIL) {
                Some(k) => self.activeplats[k] = th,
                None => panic!("P_AddActivePlat: no more plats!"),
            }
        }
    }

    fn remove_active_plat(&mut self, i: usize) {
        for k in 0..30 {
            let th = self.activeplats[k];
            if th != NIL && self.th[th].obj == Obj::Plat(i) {
                self.mover_done(self.plats[i].sector, th);
                self.activeplats[k] = NIL;
                return;
            }
        }
        panic!("P_RemoveActivePlat: can't find plat!");
    }

    fn stop_plat(&mut self, line: usize) {
        let tag = self.lines[line].tag;
        for k in 0..30 {
            let th = self.activeplats[k];
            if th == NIL {
                continue;
            }
            let Obj::Plat(i) = self.th[th].obj else { continue };
            let p = &mut self.plats[i];
            if p.status != IN_STASIS && p.tag == tag {
                p.oldstatus = p.status;
                p.status = IN_STASIS;
                self.th[th].func = Func::Null;
            }
        }
    }

    // ---- lights ----

    pub fn t_fire_flicker(&mut self, i: usize) {
        self.flickers[i].count -= 1;
        if self.flickers[i].count != 0 {
            return;
        }
        let amount = (self.random() & 3) * 16;
        let f = &mut self.flickers[i];
        let s = &mut self.sectors[f.sector];
        s.lightlevel = if s.lightlevel - amount < f.minlight { f.minlight } else { f.maxlight - amount };
        f.count = 4;
    }

    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.sectors[sec].special = 0; // nothing special about it during gameplay
        let l = self.sectors[sec].lightlevel;
        let f = Flicker { sector: sec, maxlight: l, minlight: self.min_surrounding_light(sec, l) + 16, count: 4 };
        self.flickers.push(f);
        self.add_thinker(Obj::Flicker(self.flickers.len() - 1));
    }

    pub fn t_light_flash(&mut self, i: usize) {
        self.flashes[i].count -= 1;
        if self.flashes[i].count != 0 {
            return;
        }
        let f = self.flashes[i];
        if self.sectors[f.sector].lightlevel == f.maxlight {
            self.sectors[f.sector].lightlevel = f.minlight;
            self.flashes[i].count = (self.random() & f.mintime) + 1;
        } else {
            self.sectors[f.sector].lightlevel = f.maxlight;
            self.flashes[i].count = (self.random() & f.maxtime) + 1;
        }
    }

    fn spawn_light_flash(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let l = self.sectors[sec].lightlevel;
        let minlight = self.min_surrounding_light(sec, l);
        let count = (self.random() & 64) + 1;
        self.flashes.push(Flash { sector: sec, maxlight: l, minlight, maxtime: 64, mintime: 7, count });
        self.add_thinker(Obj::Flash(self.flashes.len() - 1));
    }

    pub fn t_strobe_flash(&mut self, i: usize) {
        let f = &mut self.strobes[i];
        f.count -= 1;
        if f.count != 0 {
            return;
        }
        let s = &mut self.sectors[f.sector];
        if s.lightlevel == f.minlight {
            s.lightlevel = f.maxlight;
            f.count = f.brighttime;
        } else {
            s.lightlevel = f.minlight;
            f.count = f.darktime;
        }
    }

    fn spawn_strobe_flash(&mut self, sec: usize, darktime: i32, in_sync: bool) {
        let l = self.sectors[sec].lightlevel;
        let mut minlight = self.min_surrounding_light(sec, l);
        if minlight == l {
            minlight = 0;
        }
        self.sectors[sec].special = 0;
        let count = if in_sync { 1 } else { (self.random() & 7) + 1 };
        self.strobes.push(Strobe { sector: sec, darktime, brighttime: 5, maxlight: l, minlight, count });
        self.add_thinker(Obj::Strobe(self.strobes.len() - 1));
    }

    pub fn t_glow(&mut self, i: usize) {
        let g = &mut self.glows[i];
        let s = &mut self.sectors[g.sector];
        match g.direction {
            -1 => {
                s.lightlevel -= GLOWSPEED;
                if s.lightlevel <= g.minlight {
                    s.lightlevel += GLOWSPEED;
                    g.direction = 1;
                }
            }
            1 => {
                s.lightlevel += GLOWSPEED;
                if s.lightlevel >= g.maxlight {
                    s.lightlevel -= GLOWSPEED;
                    g.direction = -1;
                }
            }
            _ => {}
        }
    }

    fn spawn_glowing_light(&mut self, sec: usize) {
        let l = self.sectors[sec].lightlevel;
        let minlight = self.min_surrounding_light(sec, l);
        self.glows.push(Glow { sector: sec, minlight, maxlight: l, direction: -1 });
        self.add_thinker(Obj::Glow(self.glows.len() - 1));
        self.sectors[sec].special = 0;
    }

    fn start_light_strobing(&mut self, line: usize) {
        let tag = self.lines[line].tag;
        let mut s = -1;
        loop {
            s = self.next_tagged(tag, s);
            if s < 0 {
                return;
            }
            if self.sectors[s as usize].specialdata == NIL {
                self.spawn_strobe_flash(s as usize, SLOWDARK, false);
            }
        }
    }

    fn turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.lines[line].tag;
        for j in 0..self.sectors.len() {
            if self.sectors[j].tag == tag {
                self.sectors[j].lightlevel = self.min_surrounding_light(j, self.sectors[j].lightlevel);
            }
        }
    }

    fn light_turn_on(&mut self, line: usize, mut bright: i32) {
        let tag = self.lines[line].tag;
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag == tag {
                // bright = 0 means to search for the highest light level surrounding the
                // sector; the value found is kept for all further sectors
                if bright == 0 {
                    bright = self.neighbors(i).map(|s| s.lightlevel).fold(0, i32::max);
                }
                self.sectors[i].lightlevel = bright;
            }
        }
    }

    // ---- teleport ----

    fn teleport(&mut self, line: usize, side: usize, thing: usize) -> bool {
        // don't teleport missiles, and don't teleport if hit back of line, so you can get out
        if self.m[thing].flags & MF_MISSILE != 0 || side == 1 {
            return false;
        }
        let tag = self.lines[line].tag;
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag != tag {
                continue;
            }
            let dest = self.live_mobjs().into_iter()
                .find(|&m| self.m[m].typ == MT_TELEPORTMAN && self.subsectors[self.m[m].subsector].sector == i);
            let Some(d) = dest else { continue };
            let (ox, oy, oz) = (self.m[thing].x, self.m[thing].y, self.m[thing].z);
            let (dx, dy, da) = (self.m[d].x, self.m[d].y, self.m[d].angle);
            if !self.teleport_move(thing, dx, dy) {
                return false;
            }
            self.m[thing].z = self.m[thing].floorz;
            let z = self.m[thing].z;
            let p = self.m[thing].player;
            if p >= 0 {
                let p = &mut self.players[p as usize];
                p.viewz = z.wrapping_add(p.viewheight);
            }
            // spawn teleport fog at source and destination
            let fog = self.spawn_mobj(ox, oy, oz, MT_TFOG);
            self.sound_mo(fog, sfx_telept);
            let an = fa(da);
            let fog = self.spawn_mobj(dx + 20 * fcos(an), dy + 20 * fsin(an), z, MT_TFOG);
            self.sound_mo(fog, sfx_telept);
            let m = &mut self.m[thing];
            if p >= 0 {
                m.reactiontime = 18; // don't move for a bit
            }
            m.angle = da;
            m.momx = 0;
            m.momy = 0;
            m.momz = 0;
            return true;
        }
        false
    }

    // ---- switches ----

    fn change_switch_texture(&mut self, line: usize, again: bool) {
        if !again {
            self.lines[line].special = 0;
        }
        let sd = self.lines[line].sidenum[0] as u16 as usize;
        let tex = [self.sides[sd].toptexture, self.sides[sd].midtexture, self.sides[sd].bottomtexture];
        let sound = if self.lines[line].special == 11 { sfx_swtchx } else { sfx_swtchn };
        for i in 0..self.switchlist.len() {
            for place in 0..3 {
                if self.switchlist[i] != tex[place] {
                    continue;
                }
                // sic: the origin is that of the first active button, not of this switch
                let org = self.buttons[0].soundorg.map_or(Org::None, Org::Pos);
                self.sound(org, sound);
                self.set_side_texture(sd, place as i32, self.switchlist[i ^ 1]);
                if again {
                    self.start_button(line, place as i32, self.switchlist[i]);
                }
                return;
            }
        }
    }

    fn set_side_texture(&mut self, sd: usize, place: i32, tex: i32) {
        let s = &mut self.sides[sd];
        match place {
            0 => s.toptexture = tex,
            1 => s.midtexture = tex,
            _ => s.bottomtexture = tex,
        }
    }

    fn start_button(&mut self, line: usize, place: i32, texture: i32) {
        // see if button is already pressed
        if self.buttons.iter().any(|b| b.timer != 0 && b.line == line) {
            return;
        }
        let org = self.sectors[self.lines[line].front].soundorg;
        match self.buttons.iter_mut().find(|b| b.timer == 0) {
            Some(b) => *b = Button { line, place, texture, timer: BUTTONTIME, soundorg: Some(org) },
            None => panic!("P_StartButton: no button slots left!"),
        }
    }

    // ---- triggers ----

    /// Called every time a thing origin is about to cross a line with a non 0 special.
    pub fn cross_special_line(&mut self, line: usize, side: usize, thing: usize) {
        let special = self.lines[line].special;
        let is_player = self.m[thing].player >= 0;
        if !is_player {
            // things that should NOT trigger specials...
            if matches!(
                self.m[thing].typ,
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT
            ) || !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88)
            {
                return;
            }
        }
        // note: could use some const's here
        let once = match special {
            2 => { self.do_door(line, DR_OPEN); true }
            3 => { self.do_door(line, DR_CLOSE); true }
            4 => { self.do_door(line, DR_NORMAL); true }
            5 => { self.do_floor(line, FL_RAISE); true }
            6 => { self.do_ceiling(line, CL_FAST_CRUSH); true }
            8 => { self.build_stairs(line, false); true }
            10 => { self.do_plat(line, PL_DWUS, 0); true }
            12 => { self.light_turn_on(line, 0); true }
            13 => { self.light_turn_on(line, 255); true }
            16 => { self.do_door(line, DR_CLOSE30_OPEN); true }
            17 => { self.start_light_strobing(line); true }
            19 => { self.do_floor(line, FL_LOWER); true }
            22 => { self.do_plat(line, PL_RAISE_NEAREST_CHANGE, 0); true }
            25 => { self.do_ceiling(line, CL_CRUSH_AND_RAISE); true }
            30 => { self.do_floor(line, FL_RAISE_TO_TEXTURE); true }
            35 => { self.light_turn_on(line, 35); true }
            36 => { self.do_floor(line, FL_TURBO_LOWER); true }
            37 => { self.do_floor(line, FL_LOWER_AND_CHANGE); true }
            38 => { self.do_floor(line, FL_LOWER_TO_LOWEST); true }
            39 => { self.teleport(line, side, thing); true }
            40 => {
                self.do_ceiling(line, CL_RAISE_TO_HIGHEST);
                self.do_floor(line, FL_LOWER_TO_LOWEST);
                true
            }
            44 => { self.do_ceiling(line, CL_LOWER_AND_CRUSH); true }
            52 => { self.exit_level(false); false }
            53 => { self.do_plat(line, PL_PERPETUAL, 0); true }
            54 => { self.stop_plat(line); true }
            56 => { self.do_floor(line, FL_RAISE_CRUSH); true }
            57 => { self.ceiling_crush_stop(line); true }
            58 => { self.do_floor(line, FL_RAISE24); true }
            59 => { self.do_floor(line, FL_RAISE24_CHANGE); true }
            100 => { self.build_stairs(line, true); true }
            104 => { self.turn_tag_lights_off(line); true }
            108 => { self.do_door(line, DR_BLAZE_RAISE); true }
            109 => { self.do_door(line, DR_BLAZE_OPEN); true }
            110 => { self.do_door(line, DR_BLAZE_CLOSE); true }
            119 => { self.do_floor(line, FL_RAISE_TO_NEAREST); true }
            121 => { self.do_plat(line, PL_BLAZE_DWUS, 0); true }
            124 => { self.exit_level(true); false }
            125 => {
                if !is_player {
                    self.teleport(line, side, thing);
                }
                !is_player
            }
            130 => { self.do_floor(line, FL_RAISE_TURBO); true }
            141 => { self.do_ceiling(line, CL_SILENT_CRUSH); true }
            // retriggers
            72 => { self.do_ceiling(line, CL_LOWER_AND_CRUSH); false }
            73 => { self.do_ceiling(line, CL_CRUSH_AND_RAISE); false }
            74 => { self.ceiling_crush_stop(line); false }
            75 => { self.do_door(line, DR_CLOSE); false }
            76 => { self.do_door(line, DR_CLOSE30_OPEN); false }
            77 => { self.do_ceiling(line, CL_FAST_CRUSH); false }
            79 => { self.light_turn_on(line, 35); false }
            80 => { self.light_turn_on(line, 0); false }
            81 => { self.light_turn_on(line, 255); false }
            82 => { self.do_floor(line, FL_LOWER_TO_LOWEST); false }
            83 => { self.do_floor(line, FL_LOWER); false }
            84 => { self.do_floor(line, FL_LOWER_AND_CHANGE); false }
            86 => { self.do_door(line, DR_OPEN); false }
            87 => { self.do_plat(line, PL_PERPETUAL, 0); false }
            88 => { self.do_plat(line, PL_DWUS, 0); false }
            89 => { self.stop_plat(line); false }
            90 => { self.do_door(line, DR_NORMAL); false }
            91 => { self.do_floor(line, FL_RAISE); false }
            92 => { self.do_floor(line, FL_RAISE24); false }
            93 => { self.do_floor(line, FL_RAISE24_CHANGE); false }
            94 => { self.do_floor(line, FL_RAISE_CRUSH); false }
            95 => { self.do_plat(line, PL_RAISE_NEAREST_CHANGE, 0); false }
            96 => { self.do_floor(line, FL_RAISE_TO_TEXTURE); false }
            97 => { self.teleport(line, side, thing); false }
            98 => { self.do_floor(line, FL_TURBO_LOWER); false }
            105 => { self.do_door(line, DR_BLAZE_RAISE); false }
            106 => { self.do_door(line, DR_BLAZE_OPEN); false }
            107 => { self.do_door(line, DR_BLAZE_CLOSE); false }
            120 => { self.do_plat(line, PL_BLAZE_DWUS, 0); false }
            126 => {
                if !is_player {
                    self.teleport(line, side, thing);
                }
                false
            }
            128 => { self.do_floor(line, FL_RAISE_TO_NEAREST); false }
            129 => { self.do_floor(line, FL_RAISE_TURBO); false }
            _ => false,
        };
        if once {
            self.lines[line].special = 0;
        }
    }

    /// Called when a thing shoots a special line.
    pub fn shoot_special_line(&mut self, thing: usize, line: usize) {
        let special = self.lines[line].special;
        // impacts that other things can activate
        if self.m[thing].player < 0 && special != 46 {
            return;
        }
        match special {
            24 => {
                self.do_floor(line, FL_RAISE);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.do_door(line, DR_OPEN);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.do_plat(line, PL_RAISE_NEAREST_CHANGE, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    /// Called when a thing uses a special line. Only the front sides of lines are usable.
    pub fn use_special_line(&mut self, thing: usize, line: usize, side: usize) -> bool {
        let special = self.lines[line].special;
        if side != 0 && special != 124 {
            return false;
        }
        // switches that other things can activate
        if self.m[thing].player < 0 {
            // never open secret doors
            if self.lines[line].flags & ML_SECRET != 0 || !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        // (success, switch can be used again)
        let (ok, again) = match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.vertical_door(line, thing);
                return true;
            }
            // switches
            7 => (self.build_stairs(line, false), false),
            9 => (self.do_donut(line), false),
            11 => {
                self.change_switch_texture(line, false);
                self.exit_level(false);
                return true;
            }
            14 => (self.do_plat(line, PL_RAISE_CHANGE, 32), false),
            15 => (self.do_plat(line, PL_RAISE_CHANGE, 24), false),
            18 => (self.do_floor(line, FL_RAISE_TO_NEAREST), false),
            20 => (self.do_plat(line, PL_RAISE_NEAREST_CHANGE, 0), false),
            21 => (self.do_plat(line, PL_DWUS, 0), false),
            23 => (self.do_floor(line, FL_LOWER_TO_LOWEST), false),
            29 => (self.do_door(line, DR_NORMAL), false),
            41 => (self.do_ceiling(line, CL_LOWER_TO_FLOOR), false),
            71 => (self.do_floor(line, FL_TURBO_LOWER), false),
            49 => (self.do_ceiling(line, CL_CRUSH_AND_RAISE), false),
            50 => (self.do_door(line, DR_CLOSE), false),
            51 => {
                self.change_switch_texture(line, false);
                self.exit_level(true);
                return true;
            }
            55 => (self.do_floor(line, FL_RAISE_CRUSH), false),
            101 => (self.do_floor(line, FL_RAISE), false),
            102 => (self.do_floor(line, FL_LOWER), false),
            103 => (self.do_door(line, DR_OPEN), false),
            111 => (self.do_door(line, DR_BLAZE_RAISE), false),
            112 => (self.do_door(line, DR_BLAZE_OPEN), false),
            113 => (self.do_door(line, DR_BLAZE_CLOSE), false),
            122 => (self.do_plat(line, PL_BLAZE_DWUS, 0), false),
            127 => (self.build_stairs(line, true), false),
            131 => (self.do_floor(line, FL_RAISE_TURBO), false),
            133 | 135 | 137 => (self.do_locked_door(line, DR_BLAZE_OPEN, thing), false),
            140 => (self.do_floor(line, FL_RAISE512), false),
            // buttons
            42 => (self.do_door(line, DR_CLOSE), true),
            43 => (self.do_ceiling(line, CL_LOWER_TO_FLOOR), true),
            45 => (self.do_floor(line, FL_LOWER), true),
            60 => (self.do_floor(line, FL_LOWER_TO_LOWEST), true),
            61 => (self.do_door(line, DR_OPEN), true),
            62 => (self.do_plat(line, PL_DWUS, 1), true),
            63 => (self.do_door(line, DR_NORMAL), true),
            64 => (self.do_floor(line, FL_RAISE), true),
            66 => (self.do_plat(line, PL_RAISE_CHANGE, 24), true),
            67 => (self.do_plat(line, PL_RAISE_CHANGE, 32), true),
            65 => (self.do_floor(line, FL_RAISE_CRUSH), true),
            68 => (self.do_plat(line, PL_RAISE_NEAREST_CHANGE, 0), true),
            69 => (self.do_floor(line, FL_RAISE_TO_NEAREST), true),
            70 => (self.do_floor(line, FL_TURBO_LOWER), true),
            114 => (self.do_door(line, DR_BLAZE_RAISE), true),
            115 => (self.do_door(line, DR_BLAZE_OPEN), true),
            116 => (self.do_door(line, DR_BLAZE_CLOSE), true),
            123 => (self.do_plat(line, PL_BLAZE_DWUS, 0), true),
            132 => (self.do_floor(line, FL_RAISE_TURBO), true),
            99 | 134 | 136 => (self.do_locked_door(line, DR_BLAZE_OPEN, thing), true),
            138 => {
                self.light_turn_on(line, 255);
                (true, true)
            }
            139 => {
                self.light_turn_on(line, 35);
                (true, true)
            }
            _ => return true,
        };
        if ok {
            self.change_switch_texture(line, again);
        }
        true
    }

    /// Called every tic frame that the player origin is in a special sector.
    pub fn player_in_special_sector(&mut self, n: usize, sec: usize) {
        let mo = self.players[n].mo;
        // falling, not all the way down yet?
        if self.m[mo].z != self.sectors[sec].floorheight {
            return;
        }
        let ironfeet = self.players[n].powers[PW_IRONFEET] != 0;
        let time = self.leveltime & 0x1f == 0;
        match self.sectors[sec].special {
            5 => {
                if !ironfeet && time {
                    self.damage_mobj(mo, NIL, NIL, 10);
                }
            }
            7 => {
                if !ironfeet && time {
                    self.damage_mobj(mo, NIL, NIL, 5);
                }
            }
            4 | 16 => {
                if (!ironfeet || self.random() < 5) && time {
                    self.damage_mobj(mo, NIL, NIL, 20);
                }
            }
            9 => {
                self.players[n].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[n].cheats &= !CF_GODMODE;
                if time {
                    self.damage_mobj(mo, NIL, NIL, 20);
                }
                if self.players[n].health <= 10 {
                    self.exit_level(false);
                }
            }
            s => panic!("P_PlayerInSpecialSector: unknown special {s}"),
        }
    }

    pub fn update_specials(&mut self) {
        // animate flats and textures globally
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + (self.leveltime / a.speed + i) % a.numpics;
                if a.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        // animate line specials
        for k in 0..self.linespecials.len() {
            let l = &self.lines[self.linespecials[k]];
            if l.special == 48 {
                let sd = l.sidenum[0] as u16 as usize;
                self.sides[sd].textureoffset = self.sides[sd].textureoffset.wrapping_add(FU);
            }
        }
        // do buttons
        for i in 0..self.buttons.len() {
            if self.buttons[i].timer == 0 {
                continue;
            }
            self.buttons[i].timer -= 1;
            if self.buttons[i].timer == 0 {
                let b = self.buttons[i];
                let sd = self.lines[b.line].sidenum[0] as u16 as usize;
                self.set_side_texture(sd, b.place, b.texture);
                // sic: the address of the origin pointer is passed, so the "position" is the
                // following button's timer and padding, i.e. practically (0, 0)
                let x = self.buttons.get(i + 1).map_or(0, |b| b.timer);
                self.sound(Org::Pos((x, 0)), sfx_swtchn);
                self.buttons[i] = NO_BUTTON;
            }
        }
    }

    /// After the map has been loaded, scan for specials that spawn thinkers.
    pub fn spawn_specials(&mut self) {
        for i in 0..self.sectors.len() {
            match self.sectors[i].special {
                1 => self.spawn_light_flash(i),
                2 => self.spawn_strobe_flash(i, FASTDARK, false),
                3 => self.spawn_strobe_flash(i, SLOWDARK, false),
                4 => {
                    self.spawn_strobe_flash(i, FASTDARK, false);
                    self.sectors[i].special = 4;
                }
                8 => self.spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => {
                    self.sectors[i].special = 0;
                    self.add_door(Door {
                        typ: DR_NORMAL, sector: i, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default()
                    });
                }
                12 => self.spawn_strobe_flash(i, SLOWDARK, true),
                13 => self.spawn_strobe_flash(i, FASTDARK, true),
                14 => {
                    self.sectors[i].special = 0;
                    let topheight = self.lowest_ceiling_surrounding(i).wrapping_sub(4 * FU);
                    self.add_door(Door {
                        typ: DR_RAISE_IN_5, sector: i, direction: 2, speed: VDOORSPEED, topheight,
                        topwait: VDOORWAIT, topcountdown: 5 * 60 * 35,
                    });
                }
                17 => self.spawn_fire_flicker(i),
                _ => {}
            }
        }
        // line stuffs
        self.linespecials = (0..self.lines.len()).filter(|&i| self.lines[i].special == 48).collect();
        self.activeceilings = [NIL; 30];
        self.activeplats = [NIL; 30];
        self.buttons = [NO_BUTTON; 16];
    }
}
