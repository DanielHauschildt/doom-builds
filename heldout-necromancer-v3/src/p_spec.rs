//! Sector and line specials (spec 08).
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const OK: i32 = 0;
const CRUSHED: i32 = 1;
const PASTDEST: i32 = 2;

// vldoor_e
const D_NORMAL: i32 = 0;
const D_CLOSE30: i32 = 1;
const D_CLOSE: i32 = 2;
const D_OPEN: i32 = 3;
const D_RAISEIN5: i32 = 4;
const D_BLAZERAISE: i32 = 5;
const D_BLAZEOPEN: i32 = 6;
const D_BLAZECLOSE: i32 = 7;
// floor_e
const F_LOWER: i32 = 0;
const F_LOWEST: i32 = 1;
const F_TURBOLOWER: i32 = 2;
const F_RAISE: i32 = 3;
const F_NEAREST: i32 = 4;
const F_TOTEXTURE: i32 = 5;
const F_LOWERANDCHANGE: i32 = 6;
const F_RAISE24: i32 = 7;
const F_RAISE24CHANGE: i32 = 8;
const F_RAISECRUSH: i32 = 9;
const F_RAISETURBO: i32 = 10;
const F_DONUT: i32 = 11;
const F_RAISE512: i32 = 12;
// ceiling_e
const C_LOWERTOFLOOR: i32 = 0;
const C_HIGHEST: i32 = 1;
const C_LOWERCRUSH: i32 = 2;
const C_CRUSHRAISE: i32 = 3;
const C_FASTCRUSH: i32 = 4;
const C_SILENTCRUSH: i32 = 5;
// plattype_e, plat_e
const P_PERPETUAL: i32 = 0;
const P_DWUS: i32 = 1;
const P_RAISECHANGE: i32 = 2;
const P_NEARESTCHANGE: i32 = 3;
const P_BLAZEDWUS: i32 = 4;
const PS_UP: i32 = 0;
const PS_DOWN: i32 = 1;
const PS_WAITING: i32 = 2;
const PS_STASIS: i32 = 3;

macro_rules! spec {
    ($g:expr, $id:expr, $v:ident) => {
        match &mut $g.specs[$id].k { SpecKind::$v(x) => x, _ => unreachable!() }
    };
}

impl Game {
    // ---- helpers
    fn sline(&self, sec: usize, i: usize) -> usize { self.linebuffer[self.sectors[sec].firstline + i] }
    fn next_sector(&self, line: usize, sec: usize) -> usize {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 { return NIL; }
        if l.front == sec { l.back } else { l.front }
    }
    fn neighbours(&self, sec: usize) -> impl Iterator<Item = &Sector> + '_ {
        let s = &self.sectors[sec];
        self.linebuffer[s.firstline..s.firstline + s.linecount].iter().filter_map(move |&l| {
            let o = self.next_sector(l, sec);
            if o == NIL { None } else { Some(&self.sectors[o]) }
        })
    }
    fn lowest_floor(&self, sec: usize) -> i32 { self.neighbours(sec).map(|s| s.floorheight).fold(self.sectors[sec].floorheight, i32::min) }
    fn highest_floor(&self, sec: usize) -> i32 { self.neighbours(sec).map(|s| s.floorheight).fold(-500 * FRACUNIT, i32::max) }
    fn lowest_ceiling(&self, sec: usize) -> i32 { self.neighbours(sec).map(|s| s.ceilingheight).fold(MAXINT, i32::min) }
    fn highest_ceiling(&self, sec: usize) -> i32 { self.neighbours(sec).map(|s| s.ceilingheight).fold(0, i32::max) }
    fn min_light(&self, sec: usize, max: i32) -> i32 { self.neighbours(sec).map(|s| s.lightlevel).fold(max, i32::min) }
    fn next_highest_floor(&self, sec: usize, cur: i32) -> i32 {
        let mut height = cur;
        let mut list: Vec<i32> = vec![];
        for s in self.neighbours(sec) {
            if s.floorheight > height {
                if list.len() == 21 { height = s.floorheight; } else if list.len() == 22 { panic!("Sector with more than 22 adjoining sectors"); }
                list.push(s.floorheight);
            }
        }
        match list.iter().min() {
            Some(&m) => m,
            None => if self.gameversion < EXE_DOOM_1_5 { 0 } else { cur },
        }
    }
    fn find_tag(&self, tag: i32, start: i32) -> Option<usize> {
        (((start + 1) as usize)..self.sectors.len()).find(|&i| self.sectors[i].tag == tag)
    }
    fn tagged_idle(&self, tag: i32) -> Vec<usize> {
        // Sectors whose specialdata is clear are evaluated lazily by the callers.
        (0..self.sectors.len()).filter(|&i| self.sectors[i].tag == tag).collect()
    }
    fn add_spec(&mut self, k: SpecKind) -> usize {
        let id = self.specs.len();
        self.specs.push(Spec { func: Func::Run, k });
        self.thinkers.push(Think::Spec(id));
        id
    }
    fn sec_sound(&mut self, sec: usize, s: i32) { self.start_sound(Origin::Sector(sec), s); }
    fn end_spec(&mut self, id: usize, sec: usize) {
        self.sectors[sec].specialdata = NIL;
        self.specs[id].func = Func::Removed;
    }

    pub fn exit_level(&mut self) {
        self.secretexit = false;
        self.gameaction = GA::Completed;
    }
    pub fn secret_exit_level(&mut self) {
        self.secretexit = !(self.gamemode == COMMERCIAL && self.wad.check_num("map31").is_none());
        self.gameaction = GA::Completed;
    }

    pub fn spec_thinker(&mut self, id: usize) {
        match self.specs[id].k {
            SpecKind::Door(_) => self.t_door(id),
            SpecKind::Floor(_) => self.t_floor(id),
            SpecKind::Ceiling(_) => self.t_ceiling(id),
            SpecKind::Plat(_) => self.t_plat(id),
            SpecKind::Flicker(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let s = &mut self.sectors[l.sector];
                    s.lightlevel = if s.lightlevel - amount < l.minlight { l.minlight } else { l.maxlight - amount };
                    l.count = 4;
                }
                self.specs[id].k = SpecKind::Flicker(l);
            }
            SpecKind::Flash(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    if self.sectors[l.sector].lightlevel == l.maxlight {
                        self.sectors[l.sector].lightlevel = l.minlight;
                        l.count = (self.p_random() & l.t2) + 1;
                    } else {
                        self.sectors[l.sector].lightlevel = l.maxlight;
                        l.count = (self.p_random() & l.t1) + 1;
                    }
                }
                self.specs[id].k = SpecKind::Flash(l);
            }
            SpecKind::Strobe(mut l) => {
                l.count -= 1;
                if l.count == 0 {
                    let s = &mut self.sectors[l.sector];
                    if s.lightlevel == l.minlight {
                        s.lightlevel = l.maxlight;
                        l.count = l.t2;
                    } else {
                        s.lightlevel = l.minlight;
                        l.count = l.t1;
                    }
                }
                self.specs[id].k = SpecKind::Strobe(l);
            }
            SpecKind::Glow(mut l) => {
                let s = &mut self.sectors[l.sector];
                if l.t1 == -1 {
                    s.lightlevel -= 8;
                    if s.lightlevel <= l.minlight { s.lightlevel += 8; l.t1 = 1; }
                } else {
                    s.lightlevel += 8;
                    if s.lightlevel >= l.maxlight { s.lightlevel -= 8; l.t1 = -1; }
                }
                self.specs[id].k = SpecKind::Glow(l);
            }
        }
    }

    // ---- T_MovePlane
    fn move_plane(&mut self, sec: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> i32 {
        let c = crush != 0;
        let h = if ceiling { self.sectors[sec].ceilingheight } else { self.sectors[sec].floorheight };
        macro_rules! set { ($v:expr) => { if ceiling { self.sectors[sec].ceilingheight = $v } else { self.sectors[sec].floorheight = $v } } }
        let past = if dir == -1 { h - speed < dest } else if dir == 1 { h + speed > dest } else { return OK };
        if past {
            set!(dest);
            if self.change_sector(sec, c) {
                set!(h);
                self.change_sector(sec, c);
            }
            return PASTDEST;
        }
        set!(if dir == -1 { h - speed } else { h + speed });
        let nofit = self.change_sector(sec, c);
        if ceiling && dir == 1 { return OK; }
        if nofit {
            // floors moving up and ceilings moving down keep pushing when crush == true (exactly 1)
            if crush == 1 && (ceiling || dir == 1) { return CRUSHED; }
            set!(h);
            self.change_sector(sec, c);
            return CRUSHED;
        }
        OK
    }

    // ---- doors
    fn t_door(&mut self, id: usize) {
        let d = *spec!(self, id, Door);
        let sec = d.sector;
        match d.direction {
            0 => {
                let dd = spec!(self, id, Door);
                dd.topcountdown -= 1;
                if dd.topcountdown == 0 {
                    let s = match d.ty {
                        D_BLAZERAISE => { dd.direction = -1; sfx_bdcls }
                        D_NORMAL => { dd.direction = -1; sfx_dorcls }
                        D_CLOSE30 => { dd.direction = 1; sfx_doropn }
                        _ => return,
                    };
                    self.sec_sound(sec, s);
                }
            }
            2 => {
                let dd = spec!(self, id, Door);
                dd.topcountdown -= 1;
                if dd.topcountdown == 0 && d.ty == D_RAISEIN5 {
                    dd.direction = 1;
                    dd.ty = D_NORMAL;
                    self.sec_sound(sec, sfx_doropn);
                }
            }
            -1 => {
                let fh = self.sectors[sec].floorheight;
                let r = self.move_plane(sec, d.speed, fh, 0, true, -1);
                if r == PASTDEST {
                    match d.ty {
                        D_BLAZERAISE | D_BLAZECLOSE => { self.end_spec(id, sec); self.sec_sound(sec, sfx_bdcls) }
                        D_NORMAL | D_CLOSE => self.end_spec(id, sec),
                        D_CLOSE30 => {
                            let dd = spec!(self, id, Door);
                            dd.direction = 0;
                            dd.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if r == CRUSHED && d.ty != D_BLAZECLOSE && d.ty != D_CLOSE {
                    spec!(self, id, Door).direction = 1;
                    self.sec_sound(sec, sfx_doropn);
                }
            }
            1 => {
                let r = self.move_plane(sec, d.speed, d.topheight, 0, true, 1);
                if r == PASTDEST {
                    match d.ty {
                        D_BLAZERAISE | D_NORMAL => {
                            let dd = spec!(self, id, Door);
                            dd.direction = 0;
                            dd.topcountdown = d.topwait;
                        }
                        D_CLOSE30 | D_BLAZEOPEN | D_OPEN => self.end_spec(id, sec),
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    pub fn ev_do_door(&mut self, tag: i32, ty: i32) -> bool {
        let mut rtn = false;
        for sec in self.tagged_idle(tag) {
            if self.sectors[sec].specialdata != NIL { continue; }
            rtn = true;
            let ch = self.sectors[sec].ceilingheight;
            let mut d = Door { ty, sector: sec, topwait: 150, speed: 2 * FRACUNIT, ..Default::default() };
            let lcs = self.lowest_ceiling(sec) - 4 * FRACUNIT;
            let snd;
            match ty {
                D_BLAZECLOSE => { d.topheight = lcs; d.direction = -1; d.speed *= 4; snd = sfx_bdcls }
                D_CLOSE => { d.topheight = lcs; d.direction = -1; snd = sfx_dorcls }
                D_CLOSE30 => { d.topheight = ch; d.direction = -1; snd = sfx_dorcls }
                D_BLAZERAISE | D_BLAZEOPEN => { d.topheight = lcs; d.direction = 1; d.speed *= 4; snd = if lcs != ch { sfx_bdopn } else { 0 } }
                _ => { d.topheight = lcs; d.direction = 1; snd = if lcs != ch { sfx_doropn } else { 0 } }
            }
            let id = self.add_spec(SpecKind::Door(d));
            self.sectors[sec].specialdata = id;
            if snd != 0 { self.sec_sound(sec, snd); }
        }
        rtn
    }
    fn have_key(&self, pn: usize, c: usize) -> bool { self.players[pn].cards[c] || self.players[pn].cards[c + 3] }
    fn key_denied(&mut self, pn: usize, msg: &str) {
        let m = self.s(msg);
        self.players[pn].message = Some(m);
        self.start_sound(Origin::None, sfx_oof);
    }
    fn ev_vertical_door(&mut self, ln: usize, th: usize) {
        let pn = self.mobjs[th].player;
        let sp = self.lines[ln].special;
        let key = match sp { 26 | 32 => Some((0, "PD_BLUEK")), 27 | 34 => Some((1, "PD_YELLOWK")), 28 | 33 => Some((2, "PD_REDK")), _ => None };
        if let Some((c, msg)) = key {
            if pn == NIL { return; }
            if !self.have_key(pn, c) { self.key_denied(pn, msg); return; }
        }
        let sec = self.sides[self.lines[ln].sidenum[1]].sector;
        let sd = self.sectors[sec].specialdata;
        if sd != NIL && matches!(sp, 1 | 26 | 27 | 28 | 117) {
            // Field aliasing per the 32-bit layout when the mover is not a door (spec 08 §16.14).
            let f: &mut i32 = match &mut self.specs[sd].k {
                SpecKind::Door(d) => &mut d.direction,
                SpecKind::Ceiling(c) => &mut c.speed,
                SpecKind::Floor(f) => &mut f.newspecial,
                SpecKind::Plat(p) => &mut p.wait,
                _ => return,
            };
            if *f == -1 { *f = 1; } else { if pn == NIL { return; } *f = -1; }
            return;
        }
        self.sec_sound(sec, if sp == 117 || sp == 118 { sfx_bdopn } else { sfx_doropn });
        let mut d = Door { ty: D_NORMAL, sector: sec, direction: 1, speed: 2 * FRACUNIT, topwait: 150, ..Default::default() };
        match sp {
            31 | 32 | 33 | 34 => { d.ty = D_OPEN; self.lines[ln].special = 0 }
            117 => { d.ty = D_BLAZERAISE; d.speed *= 4 }
            118 => { d.ty = D_BLAZEOPEN; d.speed *= 4; self.lines[ln].special = 0 }
            _ => {}
        }
        d.topheight = self.lowest_ceiling(sec) - 4 * FRACUNIT;
        let id = self.add_spec(SpecKind::Door(d));
        self.sectors[sec].specialdata = id;
    }
    fn ev_locked_door(&mut self, ln: usize, ty: i32, th: usize) -> bool {
        let pn = self.mobjs[th].player;
        if pn == NIL { return false; }
        let (c, msg) = match self.lines[ln].special { 99 | 133 => (0, "PD_BLUEO"), 134 | 135 => (2, "PD_REDO"), _ => (1, "PD_YELLOWO") };
        if !self.have_key(pn, c) { self.key_denied(pn, msg); return false; }
        self.ev_do_door(self.lines[ln].tag, ty)
    }

    // ---- floors
    fn t_floor(&mut self, id: usize) {
        let f = *spec!(self, id, Floor);
        let r = self.move_plane(f.sector, f.speed, f.dest, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 { self.sec_sound(f.sector, sfx_stnmov); }
        if r == PASTDEST {
            if (f.direction == 1 && f.ty == F_DONUT) || (f.direction == -1 && f.ty == F_LOWERANDCHANGE) {
                // re-read: a use on an aliased door line may have written newspecial
                let f = *spec!(self, id, Floor);
                self.sectors[f.sector].special = f.newspecial;
                self.sectors[f.sector].floorpic = f.texture;
            }
            self.end_spec(id, f.sector);
            if self.gameversion > EXE_DOOM_1_2 { self.sec_sound(f.sector, sfx_pstop); }
        }
    }
    pub fn ev_do_floor_tag(&mut self, tag: i32, ty: i32) -> bool { self.ev_do_floor(NIL, tag, ty) }
    fn ev_do_floor(&mut self, line: usize, tag: i32, ty: i32) -> bool {
        let mut rtn = false;
        for sec in self.tagged_idle(tag) {
            if self.sectors[sec].specialdata != NIL { continue; }
            rtn = true;
            let (fh, chh) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
            let mut f = Floor { ty, sector: sec, speed: FRACUNIT, direction: 1, ..Default::default() };
            match ty {
                F_LOWER => { f.direction = -1; f.dest = self.highest_floor(sec) }
                F_LOWEST => { f.direction = -1; f.dest = self.lowest_floor(sec) }
                F_TURBOLOWER => {
                    f.direction = -1;
                    f.speed *= 4;
                    f.dest = self.highest_floor(sec);
                    if self.gameversion <= EXE_DOOM_1_2 || f.dest != fh { f.dest += 8 * FRACUNIT; }
                }
                F_RAISE | F_RAISECRUSH => {
                    f.dest = self.lowest_ceiling(sec).min(chh);
                    if ty == F_RAISECRUSH { f.crush = 1; f.dest -= 8 * FRACUNIT; }
                }
                F_RAISETURBO => { f.speed *= 4; f.dest = self.next_highest_floor(sec, fh) }
                F_NEAREST => f.dest = self.next_highest_floor(sec, fh),
                F_RAISE24 => f.dest = fh + 24 * FRACUNIT,
                F_RAISE512 => f.dest = fh + 512 * FRACUNIT,
                F_RAISE24CHANGE => {
                    f.dest = fh + 24 * FRACUNIT;
                    let fs = self.lines[line].front;
                    self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                    self.sectors[sec].special = self.sectors[fs].special;
                }
                F_TOTEXTURE => {
                    let mut min = MAXINT;
                    for i in 0..self.sectors[sec].linecount {
                        let l = &self.lines[self.sline(sec, i)];
                        if l.flags & ML_TWOSIDED == 0 { continue; }
                        for &s in &l.sidenum {
                            let b = self.sides[s].bottom;
                            if b >= 0 { min = min.min(self.gfx.textures[b as usize].height << 16); }
                        }
                    }
                    f.dest = fh + min;
                }
                F_LOWERANDCHANGE => {
                    f.direction = -1;
                    f.dest = self.lowest_floor(sec);
                    f.texture = self.sectors[sec].floorpic;
                    let mut cur = sec;
                    let mut i = 0;
                    while i < self.sectors[cur].linecount {
                        let k = self.sectors[sec].firstline + i;
                        if k >= self.linebuffer.len() { break; }
                        let l = &self.lines[self.linebuffer[k]];
                        if l.flags & ML_TWOSIDED != 0 {
                            cur = if self.sides[l.sidenum[0]].sector == sec { self.sides[l.sidenum[1]].sector } else { self.sides[l.sidenum[0]].sector };
                            if self.gameversion < EXE_DOOM_1_5 || self.sectors[cur].floorheight == f.dest {
                                f.texture = self.sectors[cur].floorpic;
                                f.newspecial = self.sectors[cur].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let id = self.add_spec(SpecKind::Floor(f));
            self.sectors[sec].specialdata = id;
        }
        rtn
    }
    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, size) = if turbo { (FRACUNIT * 4, 16 * FRACUNIT) } else { (FRACUNIT / 4, 8 * FRACUNIT) };
        let mut secnum: i32 = -1;
        let mut rtn = false;
        while let Some(s) = self.find_tag(tag, secnum) {
            secnum = s as i32;
            if self.sectors[s].specialdata != NIL { continue; }
            rtn = true;
            let mut sec = s;
            let mut height = self.sectors[s].floorheight + size;
            let texture = self.sectors[s].floorpic;
            let step = |sector, dest| SpecKind::Floor(Floor { ty: F_LOWER, crush: 10, sector, direction: 1, speed, dest, ..Default::default() });
            let id = self.add_spec(step(sec, height));
            self.sectors[sec].specialdata = id;
            loop {
                let mut ok = false;
                for i in 0..self.sectors[sec].linecount {
                    let l = &self.lines[self.sline(sec, i)];
                    if l.flags & ML_TWOSIDED == 0 || l.front != sec { continue; }
                    let t = l.back;
                    if self.sectors[t].floorpic != texture { continue; }
                    height += size;
                    if self.sectors[t].specialdata != NIL { continue; }
                    sec = t;
                    secnum = t as i32;
                    let id = self.add_spec(step(sec, height));
                    self.sectors[sec].specialdata = id;
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }
    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in self.tagged_idle(tag) {
            if self.sectors[s1].specialdata != NIL { continue; }
            rtn = true;
            let s2 = self.next_sector(self.sline(s1, 0), s1);
            if s2 == NIL { continue; }
            for i in 0..self.sectors[s2].linecount {
                let s3 = self.lines[self.sline(s2, i)].back;
                if s3 == s1 { continue; }
                if s3 == NIL { break; } // undefined in the original: treated as "no donut"
                let (dest, texture) = (self.sectors[s3].floorheight, self.sectors[s3].floorpic);
                let a = Floor { ty: F_DONUT, sector: s2, direction: 1, speed: FRACUNIT / 2, texture, dest, ..Default::default() };
                let b = Floor { ty: F_LOWER, sector: s1, direction: -1, speed: FRACUNIT / 2, dest, ..Default::default() };
                let ia = self.add_spec(SpecKind::Floor(a));
                self.sectors[s2].specialdata = ia;
                let ib = self.add_spec(SpecKind::Floor(b));
                self.sectors[s1].specialdata = ib;
                break;
            }
        }
        rtn
    }

    // ---- ceilings
    fn t_ceiling(&mut self, id: usize) {
        let c = *spec!(self, id, Ceiling);
        let sec = c.sector;
        let silent = c.ty == C_SILENTCRUSH;
        if c.direction == 1 {
            let r = self.move_plane(sec, c.speed, c.top, 0, true, 1);
            if self.leveltime & 7 == 0 && !silent { self.sec_sound(sec, sfx_stnmov); }
            if r == PASTDEST {
                match c.ty {
                    C_HIGHEST => self.remove_active_ceiling(id),
                    C_SILENTCRUSH | C_FASTCRUSH | C_CRUSHRAISE => {
                        if silent { self.sec_sound(sec, sfx_pstop); }
                        spec!(self, id, Ceiling).direction = -1;
                    }
                    _ => {}
                }
            }
        } else if c.direction == -1 {
            let r = self.move_plane(sec, c.speed, c.bottom, c.crush, true, -1);
            if self.leveltime & 7 == 0 && !silent { self.sec_sound(sec, sfx_stnmov); }
            if r == PASTDEST {
                match c.ty {
                    C_SILENTCRUSH | C_FASTCRUSH | C_CRUSHRAISE => {
                        if silent { self.sec_sound(sec, sfx_pstop); }
                        let cc = spec!(self, id, Ceiling);
                        if c.ty != C_FASTCRUSH { cc.speed = FRACUNIT; }
                        cc.direction = 1;
                    }
                    C_LOWERCRUSH | C_LOWERTOFLOOR => self.remove_active_ceiling(id),
                    _ => {}
                }
            } else if r == CRUSHED && matches!(c.ty, C_SILENTCRUSH | C_CRUSHRAISE | C_LOWERCRUSH) {
                spec!(self, id, Ceiling).speed = FRACUNIT / 8;
            }
        }
    }
    fn remove_active_ceiling(&mut self, id: usize) {
        if let Some(i) = self.activeceilings.iter().position(|&c| c == id) {
            let sec = spec!(self, id, Ceiling).sector;
            self.end_spec(id, sec);
            self.activeceilings[i] = NIL;
        }
    }
    fn ev_do_ceiling(&mut self, tag: i32, ty: i32) -> bool {
        if matches!(ty, C_FASTCRUSH | C_SILENTCRUSH | C_CRUSHRAISE) {
            for &id in &self.activeceilings {
                if id == NIL { continue; }
                let c = spec!(self, id, Ceiling);
                if c.tag == tag && c.direction == 0 {
                    c.direction = c.olddirection;
                    self.specs[id].func = Func::Run;
                }
            }
        }
        let mut rtn = false;
        for sec in self.tagged_idle(tag) {
            if self.sectors[sec].specialdata != NIL { continue; }
            rtn = true;
            let (fh, ch) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
            let mut c = Ceiling { ty, sector: sec, tag: self.sectors[sec].tag, speed: FRACUNIT, direction: -1, ..Default::default() };
            match ty {
                C_FASTCRUSH | C_SILENTCRUSH | C_CRUSHRAISE => {
                    c.crush = 1;
                    c.top = ch;
                    c.bottom = fh + 8 * FRACUNIT;
                    if ty == C_FASTCRUSH { c.speed *= 2; }
                }
                C_LOWERCRUSH => c.bottom = fh + 8 * FRACUNIT,
                C_LOWERTOFLOOR => c.bottom = fh,
                _ => { c.top = self.highest_ceiling(sec); c.direction = 1 }
            }
            let id = self.add_spec(SpecKind::Ceiling(c));
            self.sectors[sec].specialdata = id;
            if let Some(s) = self.activeceilings.iter_mut().find(|s| **s == NIL) { *s = id; }
        }
        rtn
    }
    fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for &id in &self.activeceilings {
            if id == NIL { continue; }
            let c = spec!(self, id, Ceiling);
            if c.tag == tag && c.direction != 0 {
                c.olddirection = c.direction;
                c.direction = 0;
                self.specs[id].func = Func::Stasis;
                rtn = true;
            }
        }
        rtn
    }

    // ---- platforms
    fn t_plat(&mut self, id: usize) {
        let p = *spec!(self, id, Plat);
        let sec = p.sector;
        match p.status {
            PS_UP => {
                let r = self.move_plane(sec, p.speed, p.high, p.crush, false, 1);
                if (p.ty == P_RAISECHANGE || p.ty == P_NEARESTCHANGE) && self.leveltime & 7 == 0 { self.sec_sound(sec, sfx_stnmov); }
                if r == CRUSHED && p.crush == 0 {
                    let q = spec!(self, id, Plat);
                    q.count = q.wait;
                    q.status = PS_DOWN;
                    self.sec_sound(sec, sfx_pstart);
                } else if r == PASTDEST {
                    let q = spec!(self, id, Plat);
                    q.count = q.wait;
                    q.status = PS_WAITING;
                    self.sec_sound(sec, sfx_pstop);
                    if matches!(p.ty, P_BLAZEDWUS | P_DWUS | P_RAISECHANGE) || (p.ty == P_NEARESTCHANGE && self.gameversion > EXE_DOOM_1_2) { self.remove_active_plat(id); }
                }
            }
            PS_DOWN => {
                let r = self.move_plane(sec, p.speed, p.low, 0, false, -1);
                if r == PASTDEST {
                    let q = spec!(self, id, Plat);
                    q.count = q.wait;
                    q.status = PS_WAITING;
                    self.sec_sound(sec, sfx_pstop);
                }
            }
            PS_WAITING => {
                let fh = self.sectors[sec].floorheight;
                let q = spec!(self, id, Plat);
                q.count -= 1;
                if q.count == 0 {
                    q.status = if fh == q.low { PS_UP } else { PS_DOWN };
                    self.sec_sound(sec, sfx_pstart);
                }
            }
            _ => {}
        }
    }
    fn remove_active_plat(&mut self, id: usize) {
        let i = self.activeplats.iter().position(|&c| c == id).unwrap_or_else(|| panic!("P_RemoveActivePlat: can't find plat!"));
        let sec = spec!(self, id, Plat).sector;
        self.end_spec(id, sec);
        self.activeplats[i] = NIL;
    }
    fn ev_do_plat(&mut self, ln: usize, ty: i32, amount: i32) -> bool {
        let tag = self.lines[ln].tag;
        if ty == P_PERPETUAL {
            for &id in &self.activeplats {
                if id == NIL { continue; }
                let p = spec!(self, id, Plat);
                if p.tag == tag && p.status == PS_STASIS {
                    p.status = p.oldstatus;
                    self.specs[id].func = Func::Run;
                }
            }
        }
        let mut rtn = false;
        for sec in self.tagged_idle(tag) {
            if self.sectors[sec].specialdata != NIL { continue; }
            rtn = true;
            let fh = self.sectors[sec].floorheight;
            let mut p = Plat { sector: sec, ty, tag, ..Default::default() };
            let snd;
            match ty {
                P_NEARESTCHANGE | P_RAISECHANGE => {
                    p.speed = FRACUNIT / 2;
                    let fs = self.sides[self.lines[ln].sidenum[0]].sector;
                    self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                    if ty == P_NEARESTCHANGE {
                        p.high = self.next_highest_floor(sec, fh);
                        self.sectors[sec].special = 0;
                    } else {
                        p.high = fh + amount * FRACUNIT;
                    }
                    p.status = PS_UP;
                    snd = sfx_stnmov;
                }
                _ => {
                    p.speed = match ty { P_DWUS => FRACUNIT * 4, P_BLAZEDWUS => FRACUNIT * 8, _ => FRACUNIT };
                    p.low = self.lowest_floor(sec).min(fh);
                    p.high = if ty == P_PERPETUAL { self.highest_floor(sec).max(fh) } else { fh };
                    p.wait = 105;
                    p.status = if ty == P_PERPETUAL { self.p_random() & 1 } else { PS_DOWN };
                    snd = sfx_pstart;
                }
            }
            let id = self.add_spec(SpecKind::Plat(p));
            self.sectors[sec].specialdata = id;
            self.sec_sound(sec, snd);
            match self.activeplats.iter_mut().find(|s| **s == NIL) { Some(s) => *s = id, None => panic!("P_AddActivePlat: no more plats!") }
        }
        rtn
    }
    fn ev_stop_plat(&mut self, tag: i32) {
        for &id in &self.activeplats {
            if id == NIL { continue; }
            let p = spec!(self, id, Plat);
            if p.status != PS_STASIS && p.tag == tag {
                p.oldstatus = p.status;
                p.status = PS_STASIS;
                self.specs[id].func = Func::Stasis;
            }
        }
    }

    // ---- lights
    fn spawn_strobe(&mut self, sec: usize, dark: i32, sync: bool) {
        let maxlight = self.sectors[sec].lightlevel;
        let mut minlight = self.min_light(sec, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.sectors[sec].special = 0;
        let count = if sync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_spec(SpecKind::Strobe(Light { sector: sec, count, maxlight, minlight, t1: dark, t2: 5 }));
    }
    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for j in 0..self.sectors.len() {
            if self.sectors[j].tag != tag { continue; }
            if bright == 0 { bright = self.neighbours(j).map(|s| s.lightlevel).fold(bright, i32::max); }
            self.sectors[j].lightlevel = bright;
        }
    }

    // ---- switches
    fn change_switch(&mut self, ln: usize, again: bool) {
        if !again { self.lines[ln].special = 0; }
        let sd = self.lines[ln].sidenum[0];
        let snd = if self.lines[ln].special == 11 { sfx_swtchx } else { sfx_swtchn };
        let s = self.sides[sd];
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let place = if t == s.top { 0 } else if t == s.mid { 1 } else if t == s.bottom { 2 } else { continue };
            // Origin is buttonlist[0].soundorg: NULL while that slot is free.
            let org = match self.buttons[0].org { Some(s) => Origin::Sector(s), None => Origin::None };
            self.start_sound(org, snd);
            let n = self.switchlist[i ^ 1];
            self.set_side_tex(sd, place, n);
            if again { self.start_button(ln, place, t); }
            return;
        }
    }
    fn set_side_tex(&mut self, sd: usize, place: i32, t: i32) {
        let s = &mut self.sides[sd];
        match place { 0 => s.top = t, 1 => s.mid = t, _ => s.bottom = t }
    }
    fn start_button(&mut self, line: usize, place: i32, texture: i32) {
        if self.buttons.iter().any(|b| b.timer != 0 && b.line == line) { return; }
        let org = Some(self.lines[line].front);
        match self.buttons.iter_mut().find(|b| b.timer == 0) {
            Some(b) => *b = Button { line, place, texture, timer: 35, org },
            None => panic!("P_StartButton: no button slots left!"),
        }
    }

    pub fn init_switches_anims(&mut self) {
        let cut = match self.gamemode { COMMERCIAL => 3, REGISTERED | RETAIL => 2, _ => 1 };
        for &(a, b, e) in SWITCHES.iter() {
            if e != 0 && e <= cut {
                let (a, b) = (self.gfx.tex_num(a.as_bytes()), self.gfx.tex_num(b.as_bytes()));
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        for &(istexture, end, start, speed) in ANIMDEFS.iter() {
            let (pic, base) = if istexture {
                if self.gfx.check_tex_num(start.as_bytes()).is_none() { continue; }
                (self.gfx.tex_num(end.as_bytes()), self.gfx.tex_num(start.as_bytes()))
            } else {
                if self.wad.check_num(start).is_none() { continue; }
                (self.gfx.flat_num(&self.wad, end.as_bytes()), self.gfx.flat_num(&self.wad, start.as_bytes()))
            };
            let num = pic - base + 1;
            if num < 2 { panic!("P_InitPicAnims: bad cycle from {} to {}", start, end); }
            self.anims.push(Anim { istexture, pic, base, num, speed });
        }
    }

    // ---- per-tic and level start
    pub fn update_specials(&mut self) {
        if self.leveltimer {
            self.leveltimecount -= 1;
            if self.leveltimecount == 0 { self.exit_level(); }
        }
        for a in &self.anims {
            for i in a.base..a.base + a.num {
                let pic = a.base + (self.leveltime / a.speed + i) % a.num;
                if a.istexture { self.gfx.textranslation[i as usize] = pic; } else { self.gfx.flattranslation[i as usize] = pic; }
            }
        }
        for &l in &self.scrollers {
            if self.lines[l].special == 48 { self.sides[self.lines[l].sidenum[0]].textureoffset += FRACUNIT; }
        }
        for i in 0..16 {
            let b = self.buttons[i];
            if b.timer == 0 { continue; }
            self.buttons[i].timer -= 1;
            if b.timer == 1 {
                let sd = self.lines[b.line].sidenum[0];
                self.set_side_tex(sd, b.place, b.texture);
                self.start_sound(Origin::Button(i), sfx_swtchn);
                self.buttons[i] = Button::default();
            }
        }
    }
    pub fn spawn_specials(&mut self) {
        self.leveltimer = false;
        if self.deathmatch != 0 {
            if self.avgparm { self.leveltimer = true; self.leveltimecount = 20 * 60 * 35; }
            if let Some(n) = self.timerparm { self.leveltimer = true; self.leveltimecount = n * 60 * 35; }
        }
        for i in 0..self.sectors.len() {
            let ll = self.sectors[i].lightlevel;
            match self.sectors[i].special {
                1 => {
                    self.sectors[i].special = 0;
                    let minlight = self.min_light(i, ll);
                    let count = (self.p_random() & 64) + 1;
                    self.add_spec(SpecKind::Flash(Light { sector: i, count, maxlight: ll, minlight, t1: 64, t2: 7 }));
                }
                2 => self.spawn_strobe(i, 15, false),
                3 => self.spawn_strobe(i, 35, false),
                4 => { self.spawn_strobe(i, 15, false); self.sectors[i].special = 4 }
                8 => {
                    let minlight = self.min_light(i, ll);
                    self.add_spec(SpecKind::Glow(Light { sector: i, count: 0, maxlight: ll, minlight, t1: -1, t2: 0 }));
                    self.sectors[i].special = 0;
                }
                9 => self.totalsecret += 1,
                10 => {
                    let id = self.add_spec(SpecKind::Door(Door { ty: D_NORMAL, sector: i, direction: 0, speed: 2 * FRACUNIT, topcountdown: 30 * 35, ..Default::default() }));
                    self.sectors[i].specialdata = id;
                    self.sectors[i].special = 0;
                }
                12 => self.spawn_strobe(i, 35, true),
                13 => self.spawn_strobe(i, 15, true),
                14 => {
                    let topheight = self.lowest_ceiling(i) - 4 * FRACUNIT;
                    let id = self.add_spec(SpecKind::Door(Door { ty: D_RAISEIN5, sector: i, direction: 2, speed: 2 * FRACUNIT, topheight, topwait: 150, topcountdown: 5 * 60 * 35 }));
                    self.sectors[i].specialdata = id;
                    self.sectors[i].special = 0;
                }
                17 if self.gameversion > EXE_DOOM_1_2 => {
                    self.sectors[i].special = 0;
                    let minlight = self.min_light(i, ll) + 16;
                    self.add_spec(SpecKind::Flicker(Light { sector: i, count: 4, maxlight: ll, minlight, t1: 0, t2: 0 }));
                }
                _ => {}
            }
        }
        self.scrollers = (0..self.lines.len()).filter(|&l| self.lines[l].special == 48).collect();
        if self.scrollers.len() > 64 { panic!("Too many scrolling wall linedefs! (Vanilla limit is 64)"); }
        self.activeceilings = [NIL; 30];
        self.activeplats = [NIL; 30];
        self.buttons = [Button::default(); 16];
    }
    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo;
        let sec = self.sector_of(mo);
        if self.mobjs[mo].z != self.sectors[sec].floorheight { return; }
        let suit = self.players[pn].powers[PW_IRONFEET] != 0;
        let tick = self.leveltime & 0x1f == 0;
        match self.sectors[sec].special {
            5 => if !suit && tick { self.damage_mobj(mo, NIL, NIL, 10) },
            7 => if !suit && tick { self.damage_mobj(mo, NIL, NIL, 5) },
            16 | 4 => if (!suit || self.p_random() < 5) && tick { self.damage_mobj(mo, NIL, NIL, 20) },
            9 => {
                self.players[pn].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if tick { self.damage_mobj(mo, NIL, NIL, 20); }
                if self.players[pn].health <= 10 { self.exit_level(); }
            }
            s => panic!("P_PlayerInSpecialSector: unknown special {}", s),
        }
    }

    // ---- teleport
    fn ev_teleport(&mut self, ln: usize, side: usize, th: usize) -> bool {
        if self.mobjs[th].flags & MF_MISSILE != 0 || side == 1 { return false; }
        let tag = self.lines[ln].tag;
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag != tag { continue; }
            let Some(m) = self.mobj_list().into_iter().find(|&m| self.mobjs[m].ty == MT_TELEPORTMAN && self.sector_of(m) == i) else { continue };
            let m = self.mobjs[m];
            let old = self.mobjs[th];
            if !self.teleport_move(th, m.x, m.y) { return false; }
            if self.gameversion != EXE_FINAL { self.mobjs[th].z = self.mobjs[th].floorz; }
            let z = self.mobjs[th].z;
            let pn = old.player;
            if pn != NIL { self.players[pn].viewz = z + self.players[pn].viewheight; }
            let f = self.spawn_mobj(old.x, old.y, old.z, MT_TFOG);
            self.start_sound(Origin::Mobj(f), sfx_telept);
            let f = self.spawn_mobj(m.x + 20 * fcos(m.angle), m.y + 20 * fsin(m.angle), z, MT_TFOG);
            self.start_sound(Origin::Mobj(f), sfx_telept);
            let t = &mut self.mobjs[th];
            if pn != NIL { t.reactiontime = 18; }
            t.angle = m.angle;
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
            return true;
        }
        false
    }

    // ---- triggers
    pub fn cross_special_line(&mut self, ln: usize, side: usize, th: usize) {
        let sp = self.lines[ln].special;
        let m = &self.mobjs[th];
        let isplayer = m.player != NIL;
        if self.gameversion <= EXE_DOOM_1_2 {
            if sp > 98 && sp != 104 { return; }
        } else if !isplayer && matches!(m.ty, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) { return; }
        if !isplayer && !matches!(sp, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        let tag = self.lines[ln].tag;
        let mut once = false;
        match sp {
            2 | 86 => { self.ev_do_door(tag, D_OPEN); once = sp == 2 }
            3 | 75 => { self.ev_do_door(tag, D_CLOSE); once = sp == 3 }
            4 | 90 => { self.ev_do_door(tag, D_NORMAL); once = sp == 4 }
            5 | 91 => { self.ev_do_floor(ln, tag, F_RAISE); once = sp == 5 }
            6 | 77 => { self.ev_do_ceiling(tag, C_FASTCRUSH); once = sp == 6 }
            8 => { self.ev_build_stairs(tag, false); once = true }
            10 | 88 => { self.ev_do_plat(ln, P_DWUS, 0); once = sp == 10 }
            12 | 80 => { self.ev_light_turn_on(tag, 0); once = sp == 12 }
            13 | 81 => { self.ev_light_turn_on(tag, 255); once = sp == 13 }
            16 | 76 => { self.ev_do_door(tag, D_CLOSE30); once = sp == 16 }
            17 => {
                for s in self.tagged_idle(tag) { if self.sectors[s].specialdata == NIL { self.spawn_strobe(s, 35, false); } }
                once = true;
            }
            19 | 83 => { self.ev_do_floor(ln, tag, F_LOWER); once = sp == 19 }
            22 | 95 => { self.ev_do_plat(ln, P_NEARESTCHANGE, 0); once = sp == 22 }
            25 | 73 => { self.ev_do_ceiling(tag, C_CRUSHRAISE); once = sp == 25 }
            30 | 96 => { self.ev_do_floor(ln, tag, F_TOTEXTURE); once = sp == 30 }
            35 | 79 => { self.ev_light_turn_on(tag, 35); once = sp == 35 }
            36 | 98 => { self.ev_do_floor(ln, tag, F_TURBOLOWER); once = sp == 36 }
            37 | 84 => { self.ev_do_floor(ln, tag, F_LOWERANDCHANGE); once = sp == 37 }
            38 | 82 => { self.ev_do_floor(ln, tag, F_LOWEST); once = sp == 38 }
            39 | 97 => { self.ev_teleport(ln, side, th); once = sp == 39 }
            40 => { self.ev_do_ceiling(tag, C_HIGHEST); self.ev_do_floor(ln, tag, F_LOWEST); once = true }
            44 | 72 => { self.ev_do_ceiling(tag, C_LOWERCRUSH); once = sp == 44 }
            52 => self.exit_level(),
            53 | 87 => { self.ev_do_plat(ln, P_PERPETUAL, 0); once = sp == 53 }
            54 | 89 => { self.ev_stop_plat(tag); once = sp == 54 }
            56 | 94 => { self.ev_do_floor(ln, tag, F_RAISECRUSH); once = sp == 56 }
            57 | 74 => { self.ev_ceiling_crush_stop(tag); once = sp == 57 }
            58 | 92 => { self.ev_do_floor(ln, tag, F_RAISE24); once = sp == 58 }
            59 | 93 => { self.ev_do_floor(ln, tag, F_RAISE24CHANGE); once = sp == 59 }
            100 => { self.ev_build_stairs(tag, true); once = true }
            104 => {
                for s in 0..self.sectors.len() {
                    if self.sectors[s].tag == tag { self.sectors[s].lightlevel = self.min_light(s, self.sectors[s].lightlevel); }
                }
                once = true;
            }
            105 | 108 => { self.ev_do_door(tag, D_BLAZERAISE); once = sp == 108 }
            106 | 109 => { self.ev_do_door(tag, D_BLAZEOPEN); once = sp == 109 }
            107 | 110 => { self.ev_do_door(tag, D_BLAZECLOSE); once = sp == 110 }
            119 | 128 => { self.ev_do_floor(ln, tag, F_NEAREST); once = sp == 119 }
            120 | 121 => { self.ev_do_plat(ln, P_BLAZEDWUS, 0); once = sp == 121 }
            124 => self.secret_exit_level(),
            125 | 126 => if !isplayer { self.ev_teleport(ln, side, th); once = sp == 125 },
            129 | 130 => { self.ev_do_floor(ln, tag, F_RAISETURBO); once = sp == 130 }
            141 => { self.ev_do_ceiling(tag, C_SILENTCRUSH); once = true }
            _ => {}
        }
        if once { self.lines[ln].special = 0; }
    }

    pub fn use_special_line(&mut self, th: usize, ln: usize, side: usize) -> bool {
        let sp = self.lines[ln].special;
        if side != 0 && sp != 124 { return false; }
        if self.mobjs[th].player == NIL {
            if self.lines[ln].flags & ML_SECRET != 0 { return false; }
            if !matches!(sp, 1 | 32 | 33 | 34) { return false; }
        }
        let tag = self.lines[ln].tag;
        // (action succeeded, repeatable)
        let (ok, again) = match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => { self.ev_vertical_door(ln, th); (false, false) }
            7 => (self.ev_build_stairs(tag, false), false),
            127 => (self.ev_build_stairs(tag, true), false),
            9 => (self.ev_do_donut(tag), false),
            11 => { self.change_switch(ln, false); self.exit_level(); (false, false) }
            51 => { self.change_switch(ln, false); self.secret_exit_level(); (false, false) }
            14 | 67 => (self.ev_do_plat(ln, P_RAISECHANGE, 32), sp == 67),
            15 | 66 => (self.ev_do_plat(ln, P_RAISECHANGE, 24), sp == 66),
            20 | 68 => (self.ev_do_plat(ln, P_NEARESTCHANGE, 0), sp == 68),
            21 | 62 => (self.ev_do_plat(ln, P_DWUS, 1), sp == 62),
            122 | 123 => (self.ev_do_plat(ln, P_BLAZEDWUS, 0), sp == 123),
            18 | 69 => (self.ev_do_floor(ln, tag, F_NEAREST), sp == 69),
            23 | 60 => (self.ev_do_floor(ln, tag, F_LOWEST), sp == 60),
            55 | 65 => (self.ev_do_floor(ln, tag, F_RAISECRUSH), sp == 65),
            71 | 70 => (self.ev_do_floor(ln, tag, F_TURBOLOWER), sp == 70),
            101 | 64 => (self.ev_do_floor(ln, tag, F_RAISE), sp == 64),
            102 | 45 => (self.ev_do_floor(ln, tag, F_LOWER), sp == 45),
            131 | 132 => (self.ev_do_floor(ln, tag, F_RAISETURBO), sp == 132),
            140 => (self.ev_do_floor(ln, tag, F_RAISE512), false),
            29 | 63 => (self.ev_do_door(tag, D_NORMAL), sp == 63),
            50 | 42 => (self.ev_do_door(tag, D_CLOSE), sp == 42),
            103 | 61 => (self.ev_do_door(tag, D_OPEN), sp == 61),
            111 | 114 => (self.ev_do_door(tag, D_BLAZERAISE), sp == 114),
            112 | 115 => (self.ev_do_door(tag, D_BLAZEOPEN), sp == 115),
            113 | 116 => (self.ev_do_door(tag, D_BLAZECLOSE), sp == 116),
            41 | 43 => (self.ev_do_ceiling(tag, C_LOWERTOFLOOR), sp == 43),
            49 => (self.ev_do_ceiling(tag, C_CRUSHRAISE), false),
            133 | 135 | 137 => (self.ev_locked_door(ln, D_BLAZEOPEN, th), false),
            99 | 134 | 136 => (self.ev_locked_door(ln, D_BLAZEOPEN, th), true),
            138 => { self.ev_light_turn_on(tag, 255); (true, true) }
            139 => { self.ev_light_turn_on(tag, 35); (true, true) }
            _ => (false, false),
        };
        if ok { self.change_switch(ln, again); }
        true
    }

    pub fn shoot_special_line(&mut self, th: usize, ln: usize) {
        let (sp, tag) = (self.lines[ln].special, self.lines[ln].tag);
        if self.mobjs[th].player == NIL && sp != 46 { return; }
        match sp {
            24 => { self.ev_do_floor(ln, tag, F_RAISE); self.change_switch(ln, false) }
            46 => { self.ev_do_door(tag, D_OPEN); self.change_switch(ln, true) }
            47 => { self.ev_do_plat(ln, P_NEARESTCHANGE, 0); self.change_switch(ln, false) }
            _ => {}
        }
    }
}
