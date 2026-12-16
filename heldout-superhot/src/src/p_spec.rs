//! Chapter 08: line and sector specials, movers, lights, switches, teleporters.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::sound::Origin;

pub const D_NORMAL: i32 = 0;
pub const D_CLOSE30: i32 = 1;
pub const D_CLOSE: i32 = 2;
pub const D_OPEN: i32 = 3;
pub const D_RAISEIN5: i32 = 4;
pub const D_BLAZERAISE: i32 = 5;
pub const D_BLAZEOPEN: i32 = 6;
pub const D_BLAZECLOSE: i32 = 7;
pub const F_LOWER: i32 = 0;
pub const F_LOWERTOLOWEST: i32 = 1;
pub const F_TURBOLOWER: i32 = 2;
pub const F_RAISE: i32 = 3;
pub const F_RAISETONEAREST: i32 = 4;
pub const F_RAISETOTEXTURE: i32 = 5;
pub const F_LOWERANDCHANGE: i32 = 6;
pub const F_RAISE24: i32 = 7;
pub const F_RAISE24CHANGE: i32 = 8;
pub const F_RAISECRUSH: i32 = 9;
pub const F_RAISETURBO: i32 = 10;
pub const F_DONUT: i32 = 11;
pub const F_RAISE512: i32 = 12;
pub const C_LOWERTOFLOOR: i32 = 0;
pub const C_RAISETOHIGHEST: i32 = 1;
pub const C_LOWERANDCRUSH: i32 = 2;
pub const C_CRUSHANDRAISE: i32 = 3;
pub const C_FASTCRUSH: i32 = 4;
pub const C_SILENTCRUSH: i32 = 5;
pub const P_PERPETUAL: i32 = 0;
pub const P_DWUS: i32 = 1;
pub const P_RAISECHANGE: i32 = 2;
pub const P_NEARESTCHANGE: i32 = 3;
pub const P_BLAZEDWUS: i32 = 4;
const PS_UP: i32 = 0;
const PS_DOWN: i32 = 1;
const PS_WAITING: i32 = 2;
const PS_STASIS: i32 = 3;
const VDOORSPEED: i32 = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;
#[derive(PartialEq, Clone, Copy)]
enum Res { Ok, Crushed, PastDest }

impl Game {
    // ---- §2 utilities
    /// Lines of a sector, in order.
    fn sec_lines(&self, s: usize) -> &[usize] { let s = &self.sectors[s]; &self.linebuf[s.firstline..s.firstline + s.linecount] }
    fn next_sector(&self, l: usize, s: usize) -> usize {
        let l = &self.lines[l];
        if l.flags & ML_TWOSIDED == 0 { NIL } else if l.front == s { l.back } else { l.front }
    }
    fn neighbours(&self, s: usize) -> impl Iterator<Item = &Sector> + '_ {
        self.sec_lines(s).iter().filter_map(move |&l| { let o = self.next_sector(l, s); self.sectors.get(o) })
    }
    fn lfs(&self, s: usize) -> i32 { self.neighbours(s).map(|o| o.floorheight).min().map_or(self.sectors[s].floorheight, |m| m.min(self.sectors[s].floorheight)) }
    fn hfs(&self, s: usize) -> i32 { self.neighbours(s).map(|o| o.floorheight).fold(-500 * FRACUNIT, i32::max) }
    fn lcs(&self, s: usize) -> i32 { self.neighbours(s).map(|o| o.ceilingheight).fold(MAXINT, i32::min) }
    fn hcs(&self, s: usize) -> i32 { self.neighbours(s).map(|o| o.ceilingheight).fold(0, i32::max) }
    fn nhf(&self, s: usize, cur: i32) -> i32 {
        let mut height = cur;
        let mut list: Vec<i32> = Vec::new();
        for o in self.neighbours(s) {
            if o.floorheight > height {
                if list.len() == 21 { height = o.floorheight; }
                else if list.len() == 22 { fatal("Sector with more than 22 adjoining sectors"); }
                list.push(o.floorheight);
            }
        }
        list.into_iter().min().unwrap_or(if self.version < Version::V1_5 { 0 } else { cur })
    }
    fn min_light(&self, s: usize) -> i32 { self.neighbours(s).map(|o| o.lightlevel).fold(self.sectors[s].lightlevel, i32::min) }
    fn next_tagged(&self, tag: i32, start: i32) -> i32 {
        ((start + 1) as usize..self.sectors.len()).find(|&i| self.sectors[i].tag == tag).map_or(-1, |i| i as i32)
    }
    fn tagged(&self, tag: i32) -> Vec<usize> { (0..self.sectors.len()).filter(|&i| self.sectors[i].tag == tag).collect() }
    fn sec_snd(&mut self, s: usize, id: usize) { self.start_sound(Origin::Sector(s), id); }
    fn busy(&self, s: usize) -> bool { self.sectors[s].specialdata != NIL }
    /// Creates a mover and stores it in sector.specialdata.
    fn new_mover(&mut self, s: usize, d: ThData) -> usize {
        let t = self.add_thinker(d);
        self.sectors[s].specialdata = t;
        t
    }
    fn end_mover(&mut self, s: usize, t: usize) { self.sectors[s].specialdata = NIL; self.remove_thinker(t); }

    // ---- §3
    fn move_plane(&mut self, s: usize, speed: i32, dest: i32, crush: i32, ceiling: bool, dir: i32) -> Res {
        macro_rules! h { () => { *if ceiling { &mut self.sectors[s].ceilingheight } else { &mut self.sectors[s].floorheight } }; }
        let last = h!();
        let past = if dir == -1 { last - speed < dest } else if dir == 1 { last + speed > dest } else { return Res::Ok };
        if past {
            h!() = dest;
            if self.change_sector(s, crush) { h!() = last; self.change_sector(s, crush); }
            return Res::PastDest;
        }
        h!() = if dir == -1 { last - speed } else { last + speed };
        let bad = self.change_sector(s, crush);
        if ceiling && dir == 1 { return Res::Ok; }
        if bad {
            // moving toward the things with crush == true keeps the new height
            if crush == 1 && (ceiling == (dir == -1)) { return Res::Crushed; }
            h!() = last;
            self.change_sector(s, crush);
            return Res::Crushed;
        }
        Res::Ok
    }

    // ---- §4.2
    pub fn player_in_special_sector(&mut self, p: usize) {
        let m = self.players[p].mo;
        let s = self.mobj_sector(m);
        if self.mobjs[m].z != self.sectors[s].floorheight { return; }
        let tick = self.leveltime & 0x1f == 0;
        let suit = self.players[p].powers[PW_IRONFEET] != 0;
        match self.sectors[s].special {
            5 => if !suit && tick { self.damage_mobj(m, NIL, NIL, 10); },
            7 => if !suit && tick { self.damage_mobj(m, NIL, NIL, 5); },
            16 | 4 => if (!suit || self.p_random() < 5) && tick { self.damage_mobj(m, NIL, NIL, 20); },
            9 => { self.players[p].secretcount += 1; self.sectors[s].special = 0; }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if tick { self.damage_mobj(m, NIL, NIL, 20); }
                if self.players[p].health <= 10 { self.exit_level(); }
            }
            n => fatal(&format!("P_PlayerInSpecialSector: unknown special {n}")),
        }
    }
    // ---- §5
    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.deathmatch != 0 && self.timer_minutes != 0 { self.level_timer = true; self.level_time_count = self.timer_minutes * 60 * 35; }
        for s in 0..self.sectors.len() {
            match self.sectors[s].special {
                1 => {
                    let (max, min) = (self.sectors[s].lightlevel, self.min_light(s));
                    self.sectors[s].special = 0;
                    let count = (self.p_random() & 64) + 1;
                    self.add_thinker(ThData::Flash(Flash { sector: s, count, maxlight: max, minlight: min, maxtime: 64, mintime: 7 }));
                }
                2 => self.spawn_strobe(s, FASTDARK, false),
                3 => self.spawn_strobe(s, SLOWDARK, false),
                4 => { self.spawn_strobe(s, FASTDARK, false); self.sectors[s].special = 4; }
                8 => {
                    let d = Glow { sector: s, minlight: self.min_light(s), maxlight: self.sectors[s].lightlevel, direction: -1 };
                    self.add_thinker(ThData::Glow(d));
                    self.sectors[s].special = 0;
                }
                9 => self.totalsecret += 1,
                10 => {
                    self.sectors[s].special = 0;
                    self.new_mover(s, ThData::Door(Door { typ: D_NORMAL, sector: s, speed: VDOORSPEED, topcountdown: 30 * 35, ..Door::default() }));
                }
                12 => self.spawn_strobe(s, SLOWDARK, true),
                13 => self.spawn_strobe(s, FASTDARK, true),
                14 => {
                    self.sectors[s].special = 0;
                    let top = self.lcs(s) - 4 * FRACUNIT;
                    self.new_mover(s, ThData::Door(Door { typ: D_RAISEIN5, sector: s, speed: VDOORSPEED, direction: 2, topheight: top, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 }));
                }
                17 if self.version > Version::V1_2 => {
                    self.sectors[s].special = 0;
                    let d = Flicker { sector: s, count: 4, maxlight: self.sectors[s].lightlevel, minlight: self.min_light(s) + 16 };
                    self.add_thinker(ThData::Flicker(d));
                }
                _ => {}
            }
        }
        self.linespecials = (0..self.lines.len()).filter(|&i| self.lines[i].special == 48).collect();
        if self.linespecials.len() > if self.version <= Version::V1_2 { 66 } else { 64 } { fatal("Too many scrolling wall linedefs!"); }
        self.activeceilings = [NIL; 30];
        self.activeplats = [NIL; 30];
        self.buttons = [Button::default(); 16];
    }

    // ---- §6.1
    pub fn cross_special_line(&mut self, l: usize, side: i32, m: usize) {
        let sp = self.lines[l].special;
        let mo = &self.mobjs[m];
        let np = mo.player == NIL;
        if self.version <= Version::V1_2 {
            if sp > 98 && sp != 104 { return; }
        } else if np && matches!(mo.typ, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) { return; }
        if np && !matches!(sp, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        let tag = self.lines[l].tag;
        let mut once = true;
        match sp {
            2 => { self.ev_do_door(tag, D_OPEN); }
            3 => { self.ev_do_door(tag, D_CLOSE); }
            4 => { self.ev_do_door(tag, D_NORMAL); }
            5 => { self.ev_do_floor(tag, l, F_RAISE); }
            6 => { self.ev_do_ceiling(tag, C_FASTCRUSH); }
            8 => { self.ev_build_stairs(tag, false); }
            10 => { self.ev_do_plat(l, P_DWUS, 0); }
            12 => self.ev_light_turn_on(tag, 0),
            13 => self.ev_light_turn_on(tag, 255),
            16 => { self.ev_do_door(tag, D_CLOSE30); }
            17 => for s in self.tagged(tag) { if !self.busy(s) { self.spawn_strobe(s, SLOWDARK, false); } },
            19 => { self.ev_do_floor(tag, l, F_LOWER); }
            22 => { self.ev_do_plat(l, P_NEARESTCHANGE, 0); }
            25 => { self.ev_do_ceiling(tag, C_CRUSHANDRAISE); }
            30 => { self.ev_do_floor(tag, l, F_RAISETOTEXTURE); }
            35 => self.ev_light_turn_on(tag, 35),
            36 => { self.ev_do_floor(tag, l, F_TURBOLOWER); }
            37 => { self.ev_do_floor(tag, l, F_LOWERANDCHANGE); }
            38 => { self.ev_do_floor(tag, l, F_LOWERTOLOWEST); }
            39 => self.ev_teleport(tag, side, m),
            40 => { self.ev_do_ceiling(tag, C_RAISETOHIGHEST); self.ev_do_floor(tag, l, F_LOWERTOLOWEST); }
            44 => { self.ev_do_ceiling(tag, C_LOWERANDCRUSH); }
            52 => { self.exit_level(); once = false; }
            53 => { self.ev_do_plat(l, P_PERPETUAL, 0); }
            54 => self.ev_stop_plat(tag),
            56 => { self.ev_do_floor(tag, l, F_RAISECRUSH); }
            57 => self.ev_crush_stop(tag),
            58 => { self.ev_do_floor(tag, l, F_RAISE24); }
            59 => { self.ev_do_floor(tag, l, F_RAISE24CHANGE); }
            100 => { self.ev_build_stairs(tag, true); }
            104 => for s in self.tagged(tag) { let m = self.min_light(s); self.sectors[s].lightlevel = m; },
            108 => { self.ev_do_door(tag, D_BLAZERAISE); }
            109 => { self.ev_do_door(tag, D_BLAZEOPEN); }
            110 => { self.ev_do_door(tag, D_BLAZECLOSE); }
            119 => { self.ev_do_floor(tag, l, F_RAISETONEAREST); }
            121 => { self.ev_do_plat(l, P_BLAZEDWUS, 0); }
            124 => { self.secret_exit_level(); once = false; }
            125 => if np { self.ev_teleport(tag, side, m); } else { once = false; },
            130 => { self.ev_do_floor(tag, l, F_RAISETURBO); }
            141 => { self.ev_do_ceiling(tag, C_SILENTCRUSH); }
            _ => {
                once = false;
                match sp {
                    72 => { self.ev_do_ceiling(tag, C_LOWERANDCRUSH); }
                    73 => { self.ev_do_ceiling(tag, C_CRUSHANDRAISE); }
                    74 => self.ev_crush_stop(tag),
                    75 => { self.ev_do_door(tag, D_CLOSE); }
                    76 => { self.ev_do_door(tag, D_CLOSE30); }
                    77 => { self.ev_do_ceiling(tag, C_FASTCRUSH); }
                    79 => self.ev_light_turn_on(tag, 35),
                    80 => self.ev_light_turn_on(tag, 0),
                    81 => self.ev_light_turn_on(tag, 255),
                    82 => { self.ev_do_floor(tag, l, F_LOWERTOLOWEST); }
                    83 => { self.ev_do_floor(tag, l, F_LOWER); }
                    84 => { self.ev_do_floor(tag, l, F_LOWERANDCHANGE); }
                    86 => { self.ev_do_door(tag, D_OPEN); }
                    87 => { self.ev_do_plat(l, P_PERPETUAL, 0); }
                    88 => { self.ev_do_plat(l, P_DWUS, 0); }
                    89 => self.ev_stop_plat(tag),
                    90 => { self.ev_do_door(tag, D_NORMAL); }
                    91 => { self.ev_do_floor(tag, l, F_RAISE); }
                    92 => { self.ev_do_floor(tag, l, F_RAISE24); }
                    93 => { self.ev_do_floor(tag, l, F_RAISE24CHANGE); }
                    94 => { self.ev_do_floor(tag, l, F_RAISECRUSH); }
                    95 => { self.ev_do_plat(l, P_NEARESTCHANGE, 0); }
                    96 => { self.ev_do_floor(tag, l, F_RAISETOTEXTURE); }
                    97 => self.ev_teleport(tag, side, m),
                    98 => { self.ev_do_floor(tag, l, F_TURBOLOWER); }
                    105 => { self.ev_do_door(tag, D_BLAZERAISE); }
                    106 => { self.ev_do_door(tag, D_BLAZEOPEN); }
                    107 => { self.ev_do_door(tag, D_BLAZECLOSE); }
                    120 => { self.ev_do_plat(l, P_BLAZEDWUS, 0); }
                    126 => if np { self.ev_teleport(tag, side, m); },
                    128 => { self.ev_do_floor(tag, l, F_RAISETONEAREST); }
                    129 => { self.ev_do_floor(tag, l, F_RAISETURBO); }
                    _ => {}
                }
            }
        }
        if once { self.lines[l].special = 0; }
    }

    // ---- §6.2
    pub fn use_special_line(&mut self, m: usize, l: usize, side: i32) -> bool {
        let sp = self.lines[l].special;
        if side != 0 && sp != 124 { return false; }
        if self.mobjs[m].player == NIL && (self.lines[l].flags & ML_SECRET != 0 || !matches!(sp, 1 | 32 | 33 | 34)) { return false; }
        let tag = self.lines[l].tag;
        let (done, again) = match sp {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => { self.ev_vertical_door(l, m); return true; }
            7 => (self.ev_build_stairs(tag, false), 0),
            9 => (self.ev_do_donut(tag), 0),
            11 => { self.change_switch_texture(l, false); self.exit_level(); return true; }
            14 => (self.ev_do_plat(l, P_RAISECHANGE, 32), 0),
            15 => (self.ev_do_plat(l, P_RAISECHANGE, 24), 0),
            18 => (self.ev_do_floor(tag, l, F_RAISETONEAREST), 0),
            20 => (self.ev_do_plat(l, P_NEARESTCHANGE, 0), 0),
            21 => (self.ev_do_plat(l, P_DWUS, 0), 0),
            23 => (self.ev_do_floor(tag, l, F_LOWERTOLOWEST), 0),
            29 => (self.ev_do_door(tag, D_NORMAL), 0),
            41 => (self.ev_do_ceiling(tag, C_LOWERTOFLOOR), 0),
            49 => (self.ev_do_ceiling(tag, C_CRUSHANDRAISE), 0),
            50 => (self.ev_do_door(tag, D_CLOSE), 0),
            51 => { self.change_switch_texture(l, false); self.secret_exit_level(); return true; }
            55 => (self.ev_do_floor(tag, l, F_RAISECRUSH), 0),
            71 => (self.ev_do_floor(tag, l, F_TURBOLOWER), 0),
            101 => (self.ev_do_floor(tag, l, F_RAISE), 0),
            102 => (self.ev_do_floor(tag, l, F_LOWER), 0),
            103 => (self.ev_do_door(tag, D_OPEN), 0),
            111 => (self.ev_do_door(tag, D_BLAZERAISE), 0),
            112 => (self.ev_do_door(tag, D_BLAZEOPEN), 0),
            113 => (self.ev_do_door(tag, D_BLAZECLOSE), 0),
            122 => (self.ev_do_plat(l, P_BLAZEDWUS, 0), 0),
            127 => (self.ev_build_stairs(tag, true), 0),
            131 => (self.ev_do_floor(tag, l, F_RAISETURBO), 0),
            133 | 135 | 137 => (self.ev_do_locked_door(l, m), 0),
            140 => (self.ev_do_floor(tag, l, F_RAISE512), 0),
            42 => (self.ev_do_door(tag, D_CLOSE), 1),
            43 => (self.ev_do_ceiling(tag, C_LOWERTOFLOOR), 1),
            45 => (self.ev_do_floor(tag, l, F_LOWER), 1),
            60 => (self.ev_do_floor(tag, l, F_LOWERTOLOWEST), 1),
            61 => (self.ev_do_door(tag, D_OPEN), 1),
            62 => (self.ev_do_plat(l, P_DWUS, 1), 1),
            63 => (self.ev_do_door(tag, D_NORMAL), 1),
            64 => (self.ev_do_floor(tag, l, F_RAISE), 1),
            65 => (self.ev_do_floor(tag, l, F_RAISECRUSH), 1),
            66 => (self.ev_do_plat(l, P_RAISECHANGE, 24), 1),
            67 => (self.ev_do_plat(l, P_RAISECHANGE, 32), 1),
            68 => (self.ev_do_plat(l, P_NEARESTCHANGE, 0), 1),
            69 => (self.ev_do_floor(tag, l, F_RAISETONEAREST), 1),
            70 => (self.ev_do_floor(tag, l, F_TURBOLOWER), 1),
            114 => (self.ev_do_door(tag, D_BLAZERAISE), 1),
            115 => (self.ev_do_door(tag, D_BLAZEOPEN), 1),
            116 => (self.ev_do_door(tag, D_BLAZECLOSE), 1),
            123 => (self.ev_do_plat(l, P_BLAZEDWUS, 0), 1),
            132 => (self.ev_do_floor(tag, l, F_RAISETURBO), 1),
            99 | 134 | 136 => (self.ev_do_locked_door(l, m), 1),
            138 => { self.ev_light_turn_on(tag, 255); (true, 1) }
            139 => { self.ev_light_turn_on(tag, 35); (true, 1) }
            _ => (false, 0),
        };
        if done { self.change_switch_texture(l, again == 1); }
        true
    }
    // ---- §6.3
    pub fn shoot_special_line(&mut self, m: usize, l: usize) {
        let sp = self.lines[l].special;
        if self.mobjs[m].player == NIL && sp != 46 { return; }
        let tag = self.lines[l].tag;
        match sp {
            24 => { self.ev_do_floor(tag, l, F_RAISE); self.change_switch_texture(l, false); }
            46 => { self.ev_do_door(tag, D_OPEN); self.change_switch_texture(l, true); }
            47 => { self.ev_do_plat(l, P_NEARESTCHANGE, 0); self.change_switch_texture(l, false); }
            _ => {}
        }
    }

    // ---- §7 doors
    pub fn t_vertical_door(&mut self, t: usize) {
        let ThData::Door(mut d) = self.thinkers[t].data else { return };
        let s = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.typ {
                        D_BLAZERAISE => { d.direction = -1; self.sec_snd(s, sfx_bdcls); }
                        D_NORMAL => { d.direction = -1; self.sec_snd(s, sfx_dorcls); }
                        D_CLOSE30 => { d.direction = 1; self.sec_snd(s, sfx_doropn); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.typ == D_RAISEIN5 { d.direction = 1; d.typ = D_NORMAL; self.sec_snd(s, sfx_doropn); }
            }
            -1 => {
                let dest = self.sectors[s].floorheight;
                match self.move_plane(s, d.speed, dest, 0, true, -1) {
                    Res::PastDest => match d.typ {
                        D_BLAZERAISE | D_BLAZECLOSE => { self.end_mover(s, t); self.sec_snd(s, sfx_bdcls); }
                        D_NORMAL | D_CLOSE => self.end_mover(s, t),
                        D_CLOSE30 => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    },
                    Res::Crushed => if d.typ != D_BLAZECLOSE && d.typ != D_CLOSE { d.direction = 1; self.sec_snd(s, sfx_doropn); },
                    Res::Ok => {}
                }
            }
            1 => if self.move_plane(s, d.speed, d.topheight, 0, true, 1) == Res::PastDest {
                match d.typ {
                    D_BLAZERAISE | D_NORMAL => { d.direction = 0; d.topcountdown = d.topwait; }
                    D_CLOSE30 | D_BLAZEOPEN | D_OPEN => self.end_mover(s, t),
                    _ => {}
                }
            },
            _ => {}
        }
        self.thinkers[t].data = ThData::Door(d);
    }
    pub fn ev_do_door(&mut self, tag: i32, typ: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) { continue; }
            rtn = true;
            let mut d = Door { typ, sector: s, topwait: VDOORWAIT, speed: VDOORSPEED, ..Door::default() };
            let ceil = self.sectors[s].ceilingheight;
            d.topheight = if typ == D_CLOSE30 { ceil } else { self.lcs(s) - 4 * FRACUNIT };
            let snd = match typ {
                D_BLAZECLOSE => { d.direction = -1; d.speed *= 4; sfx_bdcls }
                D_CLOSE | D_CLOSE30 => { d.direction = -1; sfx_dorcls }
                D_BLAZERAISE | D_BLAZEOPEN => { d.direction = 1; d.speed *= 4; if d.topheight != ceil { sfx_bdopn } else { 0 } }
                _ => { d.direction = 1; if d.topheight != ceil { sfx_doropn } else { 0 } }
            };
            self.new_mover(s, ThData::Door(d));
            if snd != 0 { self.sec_snd(s, snd); }
        }
        rtn
    }
    fn ev_vertical_door(&mut self, l: usize, m: usize) {
        let p = self.mobjs[m].player;
        let sp = self.lines[l].special;
        let lock = match sp { 26 | 32 => Some((0, 3, "PD_BLUEK")), 27 | 34 => Some((1, 4, "PD_YELLOWK")), 28 | 33 => Some((2, 5, "PD_REDK")), _ => None };
        if let Some((a, b, msg)) = lock {
            if p == NIL { return; }
            if !self.players[p].cards[a] && !self.players[p].cards[b] {
                self.set_message(p, msg);
                self.start_sound(Origin::None, sfx_oof);
                return;
            }
        }
        let sn = self.lines[l].sidenum[1];
        if sn < 0 { return; }
        let s = self.sides[sn as usize].sector;
        let t = self.sectors[s].specialdata;
        if t != NIL && matches!(sp, 1 | 26 | 27 | 28 | 117) {
            // §16 quirk 14: other movers are read through the door layout
            let dir = match &mut self.thinkers[t].data {
                ThData::Door(d) => &mut d.direction,
                ThData::Floor(f) => &mut f.newspecial,
                ThData::Ceiling(c) => &mut c.speed,
                ThData::Plat(pl) => &mut pl.wait,
                _ => return,
            };
            if *dir == -1 { *dir = 1; } else if p != NIL { *dir = -1; }
            return;
        }
        self.sec_snd(s, if sp == 117 || sp == 118 { sfx_bdopn } else { sfx_doropn });
        let mut d = Door { typ: D_NORMAL, sector: s, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Door::default() };
        match sp {
            31..=34 => { d.typ = D_OPEN; self.lines[l].special = 0; }
            117 => { d.typ = D_BLAZERAISE; d.speed *= 4; }
            118 => { d.typ = D_BLAZEOPEN; d.speed *= 4; self.lines[l].special = 0; }
            _ => {}
        }
        d.topheight = self.lcs(s) - 4 * FRACUNIT;
        self.new_mover(s, ThData::Door(d));
    }
    fn ev_do_locked_door(&mut self, l: usize, m: usize) -> bool {
        let p = self.mobjs[m].player;
        if p == NIL { return false; }
        let (a, b, msg) = match self.lines[l].special { 99 | 133 => (0, 3, "PD_BLUEO"), 134 | 135 => (2, 5, "PD_REDO"), _ => (1, 4, "PD_YELLOWO") };
        if !self.players[p].cards[a] && !self.players[p].cards[b] {
            self.set_message(p, msg);
            self.start_sound(Origin::None, sfx_oof);
            return false;
        }
        self.ev_do_door(self.lines[l].tag, D_BLAZEOPEN)
    }

    // ---- §8 floors
    pub fn t_move_floor(&mut self, t: usize) {
        let ThData::Floor(f) = self.thinkers[t].data else { return };
        let s = f.sector;
        let r = self.move_plane(s, f.speed, f.dest, f.crush, false, f.direction);
        if self.leveltime & 7 == 0 { self.sec_snd(s, sfx_stnmov); }
        if r == Res::PastDest {
            if (f.direction == 1 && f.typ == F_DONUT) || (f.direction == -1 && f.typ == F_LOWERANDCHANGE) {
                self.sectors[s].special = f.newspecial as i16 as i32;
                self.sectors[s].floorpic = f.texture;
            }
            self.end_mover(s, t);
            self.sec_snd(s, sfx_pstop);
        }
    }
    /// `l` (the triggering line) is only needed by raiseFloor24AndChange; NIL for boss deaths.
    pub fn ev_do_floor(&mut self, tag: i32, l: usize, typ: i32) -> bool {
        let mut rtn = false;
        for s in self.tagged(tag) {
            if self.busy(s) { continue; }
            rtn = true;
            let (fh, ch) = (self.sectors[s].floorheight, self.sectors[s].ceilingheight);
            let mut f = Floor { typ, sector: s, direction: 1, speed: FRACUNIT, ..Floor::default() };
            match typ {
                F_LOWER => { f.direction = -1; f.dest = self.hfs(s); }
                F_LOWERTOLOWEST => { f.direction = -1; f.dest = self.lfs(s); }
                F_TURBOLOWER => {
                    f.direction = -1; f.speed *= 4; f.dest = self.hfs(s);
                    if self.version <= Version::V1_2 || f.dest != fh { f.dest += 8 * FRACUNIT; }
                }
                F_RAISE | F_RAISECRUSH => {
                    f.dest = self.lcs(s).min(ch);
                    if typ == F_RAISECRUSH { f.crush = 1; f.dest -= 8 * FRACUNIT; }
                }
                F_RAISETURBO => { f.speed *= 4; f.dest = self.nhf(s, fh); }
                F_RAISETONEAREST => f.dest = self.nhf(s, fh),
                F_RAISE24 => f.dest = fh + 24 * FRACUNIT,
                F_RAISE512 => f.dest = fh + 512 * FRACUNIT,
                F_RAISE24CHANGE => {
                    f.dest = fh + 24 * FRACUNIT;
                    let o = self.lines[l].front;
                    self.sectors[s].floorpic = self.sectors[o].floorpic;
                    self.sectors[s].special = self.sectors[o].special;
                }
                F_RAISETOTEXTURE => {
                    let mut min = MAXINT;
                    for &l in self.sec_lines(s) {
                        if self.lines[l].flags & ML_TWOSIDED == 0 { continue; }
                        for sn in self.lines[l].sidenum {
                            let b = self.sides[sn as usize].bottom;
                            if b >= 0 { min = min.min(self.r.textures[b as usize].height << 16); }
                        }
                    }
                    f.dest = fh + min;
                }
                F_LOWERANDCHANGE => {
                    f.direction = -1;
                    f.dest = self.lfs(s);
                    f.texture = self.sectors[s].floorpic;
                    let first = self.sectors[s].firstline;
                    let mut sec = s;
                    let mut i = 0;
                    while i < self.sectors[sec].linecount {
                        let Some(&l) = self.linebuf.get(first + i) else { break };
                        if self.lines[l].flags & ML_TWOSIDED != 0 {
                            let sn = self.lines[l].sidenum;
                            let s0 = self.sides[sn[0] as usize].sector;
                            sec = if s0 == s { self.sides[sn[1] as usize].sector } else { s0 };
                            let o = &self.sectors[sec];
                            if self.version < Version::V1_5 || o.floorheight == f.dest { f.texture = o.floorpic; f.newspecial = o.special; break; }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            self.new_mover(s, ThData::Floor(f));
        }
        rtn
    }
    fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, size) = if turbo { (4 * FRACUNIT, 16 * FRACUNIT) } else { (FRACUNIT / 4, 8 * FRACUNIT) };
        let mut rtn = false;
        let mut secnum = -1;
        loop {
            secnum = self.next_tagged(tag, secnum);
            if secnum < 0 { return rtn; }
            let mut s = secnum as usize;
            if self.busy(s) { continue; }
            rtn = true;
            let mut height = self.sectors[s].floorheight + size;
            let tex = self.sectors[s].floorpic;
            loop {
                self.new_mover(s, ThData::Floor(Floor { crush: 10, sector: s, direction: 1, speed, dest: height, ..Floor::default() }));
                let mut next = NIL;
                for &l in self.sec_lines(s) {
                    let l = &self.lines[l];
                    if l.flags & ML_TWOSIDED == 0 || l.front != s || l.back == NIL { continue; }
                    if self.sectors[l.back].floorpic != tex { continue; }
                    height += size;
                    if self.busy(l.back) { continue; }
                    next = l.back;
                    break;
                }
                if next == NIL { break; }
                s = next;
                secnum = s as i32;
            }
        }
    }
    fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for s1 in self.tagged(tag) {
            if self.busy(s1) { continue; }
            rtn = true;
            let Some(&l0) = self.sec_lines(s1).first() else { continue };
            let s2 = self.next_sector(l0, s1);
            if s2 == NIL { continue; }
            let Some(l) = self.sec_lines(s2).iter().copied().find(|&l| self.lines[l].back != s1) else { continue };
            let s3 = self.lines[l].back;
            if s3 == NIL { continue; } // ch13 #23
            let (pic, dest) = (self.sectors[s3].floorpic, self.sectors[s3].floorheight);
            self.new_mover(s2, ThData::Floor(Floor { typ: F_DONUT, sector: s2, direction: 1, speed: FRACUNIT / 2, texture: pic, dest, ..Floor::default() }));
            self.new_mover(s1, ThData::Floor(Floor { typ: F_LOWER, sector: s1, direction: -1, speed: FRACUNIT / 2, dest, ..Floor::default() }));
        }
        rtn
    }

    // ---- §9 ceilings
    pub fn t_move_ceiling(&mut self, t: usize) {
        let ThData::Ceiling(mut c) = self.thinkers[t].data else { return };
        let s = c.sector;
        let mut remove = false;
        match c.direction {
            1 => {
                let r = self.move_plane(s, c.speed, c.topheight, 0, true, 1);
                if self.leveltime & 7 == 0 && c.typ != C_SILENTCRUSH { self.sec_snd(s, sfx_stnmov); }
                if r == Res::PastDest {
                    match c.typ {
                        C_RAISETOHIGHEST => remove = true,
                        C_SILENTCRUSH => { self.sec_snd(s, sfx_pstop); c.direction = -1; }
                        C_FASTCRUSH | C_CRUSHANDRAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let r = self.move_plane(s, c.speed, c.bottomheight, c.crush, true, -1);
                if self.leveltime & 7 == 0 && c.typ != C_SILENTCRUSH { self.sec_snd(s, sfx_stnmov); }
                if r == Res::PastDest {
                    match c.typ {
                        C_SILENTCRUSH => { self.sec_snd(s, sfx_pstop); c.speed = FRACUNIT; c.direction = 1; }
                        C_CRUSHANDRAISE => { c.speed = FRACUNIT; c.direction = 1; }
                        C_FASTCRUSH => c.direction = 1,
                        C_LOWERANDCRUSH | C_LOWERTOFLOOR => remove = true,
                        _ => {}
                    }
                } else if r == Res::Crushed && matches!(c.typ, C_SILENTCRUSH | C_CRUSHANDRAISE | C_LOWERANDCRUSH) { c.speed = FRACUNIT / 8; }
            }
            _ => {}
        }
        self.thinkers[t].data = ThData::Ceiling(c);
        if remove {
            if let Some(i) = self.activeceilings.iter().position(|&a| a == t) { self.activeceilings[i] = NIL; self.end_mover(s, t); }
        }
    }
    fn ev_do_ceiling(&mut self, tag: i32, typ: i32) -> bool {
        let mut rtn = false;
        if matches!(typ, C_FASTCRUSH | C_SILENTCRUSH | C_CRUSHANDRAISE) {
            for i in 0..30 {
                let t = self.activeceilings[i];
                if t == NIL { continue; }
                if let ThData::Ceiling(c) = &mut self.thinkers[t].data {
                    if c.tag == tag && c.direction == 0 { c.direction = c.olddirection; self.thinkers[t].func = Func::Active; }
                }
            }
        }
        for s in self.tagged(tag) {
            if self.busy(s) { continue; }
            rtn = true;
            let (fh, ch) = (self.sectors[s].floorheight, self.sectors[s].ceilingheight);
            let mut c = Ceiling { typ, sector: s, speed: FRACUNIT, direction: -1, tag, ..Ceiling::default() };
            match typ {
                C_FASTCRUSH | C_SILENTCRUSH | C_CRUSHANDRAISE => {
                    c.crush = 1; c.topheight = ch; c.bottomheight = fh + 8 * FRACUNIT;
                    if typ == C_FASTCRUSH { c.speed *= 2; }
                }
                C_LOWERANDCRUSH => c.bottomheight = fh + 8 * FRACUNIT,
                C_LOWERTOFLOOR => c.bottomheight = fh,
                _ => { c.topheight = self.hcs(s); c.direction = 1; }
            }
            let t = self.new_mover(s, ThData::Ceiling(c));
            if let Some(i) = self.activeceilings.iter().position(|&a| a == NIL) { self.activeceilings[i] = t; }
        }
        rtn
    }
    fn ev_crush_stop(&mut self, tag: i32) {
        for i in 0..30 {
            let t = self.activeceilings[i];
            if t == NIL { continue; }
            if let ThData::Ceiling(c) = &mut self.thinkers[t].data {
                if c.tag == tag && c.direction != 0 { c.olddirection = c.direction; c.direction = 0; self.thinkers[t].func = Func::Null; }
            }
        }
    }

    // ---- §10 platforms
    fn remove_active_plat(&mut self, s: usize, t: usize) {
        let Some(i) = self.activeplats.iter().position(|&a| a == t) else { fatal("P_RemoveActivePlat: can't find plat!") };
        self.activeplats[i] = NIL;
        self.end_mover(s, t);
    }
    pub fn t_plat_raise(&mut self, t: usize) {
        let ThData::Plat(mut p) = self.thinkers[t].data else { return };
        let s = p.sector;
        match p.status {
            PS_UP => {
                let r = self.move_plane(s, p.speed, p.high, p.crush, false, 1);
                if matches!(p.typ, P_RAISECHANGE | P_NEARESTCHANGE) && self.leveltime & 7 == 0 { self.sec_snd(s, sfx_stnmov); }
                if r == Res::Crushed && p.crush == 0 { p.count = p.wait; p.status = PS_DOWN; self.sec_snd(s, sfx_pstart); }
                else if r == Res::PastDest {
                    p.count = p.wait; p.status = PS_WAITING;
                    self.sec_snd(s, sfx_pstop);
                    match p.typ {
                        P_BLAZEDWUS | P_DWUS | P_RAISECHANGE => self.remove_active_plat(s, t),
                        P_NEARESTCHANGE if self.version > Version::V1_2 => self.remove_active_plat(s, t),
                        _ => {}
                    }
                }
            }
            PS_DOWN => if self.move_plane(s, p.speed, p.low, 0, false, -1) == Res::PastDest {
                p.count = p.wait; p.status = PS_WAITING;
                self.sec_snd(s, sfx_pstop);
            },
            PS_WAITING => {
                p.count -= 1;
                if p.count == 0 {
                    p.status = if self.sectors[s].floorheight == p.low { PS_UP } else { PS_DOWN };
                    self.sec_snd(s, sfx_pstart);
                }
            }
            _ => {}
        }
        self.thinkers[t].data = ThData::Plat(p);
    }
    fn ev_do_plat(&mut self, l: usize, typ: i32, amount: i32) -> bool {
        let tag = self.lines[l].tag;
        let mut rtn = false;
        if typ == P_PERPETUAL {
            for i in 0..30 {
                let t = self.activeplats[i];
                if t == NIL { continue; }
                if let ThData::Plat(p) = &mut self.thinkers[t].data {
                    if p.tag == tag && p.status == PS_STASIS { p.status = p.oldstatus; self.thinkers[t].func = Func::Active; }
                }
            }
        }
        for s in self.tagged(tag) {
            if self.busy(s) { continue; }
            rtn = true;
            let fh = self.sectors[s].floorheight;
            let mut p = Plat { typ, sector: s, tag, ..Plat::default() };
            let snd = match typ {
                P_NEARESTCHANGE | P_RAISECHANGE => {
                    p.speed = FRACUNIT / 2;
                    p.high = if typ == P_NEARESTCHANGE { self.nhf(s, fh) } else { fh + amount * FRACUNIT };
                    let o = self.sides[self.lines[l].sidenum[0] as usize].sector;
                    self.sectors[s].floorpic = self.sectors[o].floorpic;
                    if typ == P_NEARESTCHANGE { self.sectors[s].special = 0; }
                    sfx_stnmov
                }
                _ => {
                    p.low = self.lfs(s).min(fh);
                    p.wait = 105;
                    p.high = fh;
                    p.status = PS_DOWN;
                    p.speed = FRACUNIT * match typ { P_DWUS => 4, P_BLAZEDWUS => 8, _ => 1 };
                    if typ == P_PERPETUAL { p.high = self.hfs(s).max(fh); p.status = self.p_random() & 1; }
                    sfx_pstart
                }
            };
            let t = self.new_mover(s, ThData::Plat(p));
            self.sec_snd(s, snd);
            let Some(i) = self.activeplats.iter().position(|&a| a == NIL) else { fatal("P_AddActivePlat: no more plats!") };
            self.activeplats[i] = t;
        }
        rtn
    }
    fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            let t = self.activeplats[i];
            if t == NIL { continue; }
            if let ThData::Plat(p) = &mut self.thinkers[t].data {
                if p.tag == tag && p.status != PS_STASIS { p.oldstatus = p.status; p.status = PS_STASIS; self.thinkers[t].func = Func::Null; }
            }
        }
    }

    // ---- §11 lights
    pub fn t_fire_flicker(&mut self, t: usize) {
        let ThData::Flicker(mut f) = self.thinkers[t].data else { return };
        f.count -= 1;
        if f.count == 0 {
            let amount = (self.p_random() & 3) * 16;
            let ll = &mut self.sectors[f.sector].lightlevel;
            *ll = if *ll - amount < f.minlight { f.minlight } else { f.maxlight - amount };
            f.count = 4;
        }
        self.thinkers[t].data = ThData::Flicker(f);
    }
    pub fn t_light_flash(&mut self, t: usize) {
        let ThData::Flash(mut f) = self.thinkers[t].data else { return };
        f.count -= 1;
        if f.count == 0 {
            let r = self.p_random();
            let ll = &mut self.sectors[f.sector].lightlevel;
            if *ll == f.maxlight { *ll = f.minlight; f.count = (r & f.mintime) + 1; } else { *ll = f.maxlight; f.count = (r & f.maxtime) + 1; }
        }
        self.thinkers[t].data = ThData::Flash(f);
    }
    fn spawn_strobe(&mut self, s: usize, dark: i32, sync: bool) {
        let max = self.sectors[s].lightlevel;
        let mut min = self.min_light(s);
        if min == max { min = 0; }
        self.sectors[s].special = 0;
        let count = if sync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_thinker(ThData::Strobe(Strobe { sector: s, count, minlight: min, maxlight: max, darktime: dark, brighttime: 5 }));
    }
    pub fn t_strobe_flash(&mut self, t: usize) {
        let ThData::Strobe(mut f) = self.thinkers[t].data else { return };
        f.count -= 1;
        if f.count == 0 {
            let ll = &mut self.sectors[f.sector].lightlevel;
            if *ll == f.minlight { *ll = f.maxlight; f.count = f.brighttime; } else { *ll = f.minlight; f.count = f.darktime; }
        }
        self.thinkers[t].data = ThData::Strobe(f);
    }
    pub fn t_glow(&mut self, t: usize) {
        let ThData::Glow(mut g) = self.thinkers[t].data else { return };
        let ll = &mut self.sectors[g.sector].lightlevel;
        if g.direction == -1 {
            *ll -= 8;
            if *ll <= g.minlight { *ll += 8; g.direction = 1; }
        } else {
            *ll += 8;
            if *ll >= g.maxlight { *ll -= 8; g.direction = -1; }
        }
        self.thinkers[t].data = ThData::Glow(g);
    }
    fn ev_light_turn_on(&mut self, tag: i32, bright: i32) {
        let mut bright = bright;
        for s in self.tagged(tag) {
            if bright == 0 { bright = self.neighbours(s).map(|o| o.lightlevel).fold(0, i32::max); }
            self.sectors[s].lightlevel = bright;
        }
    }

    // ---- §12 switches, §13 animations
    pub fn init_switches_and_anims(&mut self) {
        let cut = match self.mode { GameMode::Shareware => 1, GameMode::Registered | GameMode::Retail => 2, GameMode::Commercial => 3 };
        self.switchlist = SWITCHES.iter().filter(|s| s.2 != 0 && s.2 <= cut).flat_map(|s| [self.r.texture_num(s.0.as_bytes()), self.r.texture_num(s.1.as_bytes())]).collect();
        let mut v = Vec::new();
        for &(istexture, end, start, speed) in ANIMDEFS.iter() {
            let (picnum, basepic) = if istexture {
                if self.r.check_texture(start.as_bytes()) == -1 { continue; }
                (self.r.texture_num(end.as_bytes()), self.r.texture_num(start.as_bytes()))
            } else {
                if self.wad.check(start) == -1 { continue; }
                (self.flat_num_s(end), self.flat_num_s(start))
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 { fatal(&format!("P_InitPicAnims: bad cycle from {start} to {end}")); }
            v.push(Anim { istexture, picnum, basepic, numpics, speed });
        }
        self.anims = v;
    }
    fn change_switch_texture(&mut self, l: usize, again: bool) {
        if !again { self.lines[l].special = 0; }
        let sd = self.lines[l].sidenum[0] as usize;
        let sound = if self.lines[l].special == 11 { sfx_swtchx } else { sfx_swtchn };
        for i in 0..self.switchlist.len() {
            let pic = self.switchlist[i];
            let side = &mut self.sides[sd];
            let wher = if pic == side.top { 0 } else if pic == side.mid { 1 } else if pic == side.bottom { 2 } else { continue };
            let o = if self.buttons[0].timer != 0 { Origin::Sector(self.buttons[0].sector) } else { Origin::None };
            self.start_sound(o, sound);
            let new = self.switchlist[i ^ 1];
            self.set_side_tex(sd, wher, new);
            if again { self.start_button(l, wher, pic); }
            return;
        }
    }
    fn set_side_tex(&mut self, sd: usize, wher: i32, pic: i32) {
        let side = &mut self.sides[sd];
        match wher { 0 => side.top = pic, 1 => side.mid = pic, _ => side.bottom = pic }
    }
    fn start_button(&mut self, l: usize, wher: i32, texture: i32) {
        if self.buttons.iter().any(|b| b.timer != 0 && b.line == l) { return; }
        let sector = self.lines[l].front;
        let Some(b) = self.buttons.iter_mut().find(|b| b.timer == 0) else { fatal("P_StartButton: no button slots left!") };
        *b = Button { line: l, wher, texture, timer: 35, sector };
    }
    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 { self.exit_level(); }
        }
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + (self.leveltime / a.speed + i) % a.numpics;
                if a.istexture { self.r.texturetranslation[i as usize] = pic; } else { self.r.flattranslation[i as usize] = pic; }
            }
        }
        for i in 0..self.linespecials.len() {
            let l = &self.lines[self.linespecials[i]];
            if l.special == 48 { self.sides[l.sidenum[0] as usize].textureoffset += FRACUNIT; }
        }
        for i in 0..16 {
            if self.buttons[i].timer == 0 { continue; }
            self.buttons[i].timer -= 1;
            if self.buttons[i].timer == 0 {
                let b = self.buttons[i];
                let sd = self.lines[b.line].sidenum[0] as usize;
                self.set_side_tex(sd, b.wher, b.texture);
                self.start_sound(Origin::Button(i), sfx_swtchn);
                self.buttons[i] = Button::default();
            }
        }
    }

    // ---- §14 teleport
    fn ev_teleport(&mut self, tag: i32, side: i32, m: usize) {
        if self.mobjs[m].flags & MF_MISSILE != 0 || side == 1 { return; }
        for s in self.tagged(tag) {
            for d in self.live_mobjs() {
                if self.mobjs[d].typ != MT_TELEPORTMAN || self.mobj_sector(d) != s { continue; }
                let old = self.mobjs[m];
                let d = self.mobjs[d];
                if !self.teleport_move(m, d.x, d.y) { return; }
                let t = &mut self.mobjs[m];
                if self.version != Version::Final { t.z = t.floorz; }
                let z = t.z;
                if t.player != NIL { let p = &mut self.players[t.player]; p.viewz = z + p.viewheight; }
                let fog = self.spawn_mobj(old.x, old.y, old.z, MT_TFOG);
                self.start_sound(Origin::Mobj(fog), sfx_telept);
                let fog = self.spawn_mobj(d.x + 20 * acos(d.angle), d.y + 20 * asin(d.angle), z, MT_TFOG);
                self.start_sound(Origin::Mobj(fog), sfx_telept);
                let t = &mut self.mobjs[m];
                if t.player != NIL { t.reactiontime = 18; }
                t.angle = d.angle;
                t.momx = 0; t.momy = 0; t.momz = 0;
                return;
            }
        }
    }
}
