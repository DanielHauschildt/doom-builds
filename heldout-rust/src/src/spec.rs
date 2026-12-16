// Sector and line specials, movers, lights, switches, teleports (spec ch. 08)
use crate::defs::*;
use crate::game::*;
use crate::info::*;

// vldoor_e
pub const DOOR_NORMAL: i32 = 0;
pub const DOOR_CLOSE30_THEN_OPEN: i32 = 1;
pub const DOOR_CLOSE: i32 = 2;
pub const DOOR_OPEN: i32 = 3;
pub const DOOR_RAISE_IN_5_MINS: i32 = 4;
pub const DOOR_BLAZE_RAISE: i32 = 5;
pub const DOOR_BLAZE_OPEN: i32 = 6;
pub const DOOR_BLAZE_CLOSE: i32 = 7;
// floor_e
pub const FLOOR_LOWER: i32 = 0;
pub const FLOOR_LOWER_TO_LOWEST: i32 = 1;
pub const FLOOR_TURBO_LOWER: i32 = 2;
pub const FLOOR_RAISE: i32 = 3;
pub const FLOOR_RAISE_TO_NEAREST: i32 = 4;
pub const FLOOR_RAISE_TO_TEXTURE: i32 = 5;
pub const FLOOR_LOWER_AND_CHANGE: i32 = 6;
pub const FLOOR_RAISE_24: i32 = 7;
pub const FLOOR_RAISE_24_AND_CHANGE: i32 = 8;
pub const FLOOR_RAISE_CRUSH: i32 = 9;
pub const FLOOR_RAISE_TURBO: i32 = 10;
pub const FLOOR_DONUT_RAISE: i32 = 11;
pub const FLOOR_RAISE_512: i32 = 12;
// ceiling_e
pub const CEIL_LOWER_TO_FLOOR: i32 = 0;
pub const CEIL_RAISE_TO_HIGHEST: i32 = 1;
pub const CEIL_LOWER_AND_CRUSH: i32 = 2;
pub const CEIL_CRUSH_AND_RAISE: i32 = 3;
pub const CEIL_FAST_CRUSH_AND_RAISE: i32 = 4;
pub const CEIL_SILENT_CRUSH_AND_RAISE: i32 = 5;
// plat
pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;
pub const PLAT_PERPETUAL_RAISE: i32 = 0;
pub const PLAT_DOWN_WAIT_UP_STAY: i32 = 1;
pub const PLAT_RAISE_AND_CHANGE: i32 = 2;
pub const PLAT_RAISE_TO_NEAREST_AND_CHANGE: i32 = 3;
pub const PLAT_BLAZE_DWUS: i32 = 4;

const VDOORSPEED: Fixed = 2 * FRACUNIT;
const VDOORWAIT: i32 = 150;
const FLOORSPEED: Fixed = FRACUNIT;
const CEILSPEED: Fixed = FRACUNIT;
const PLATSPEED: Fixed = FRACUNIT;
const PLATWAIT: i32 = 3;
const GLOWSPEED: i32 = 8;
const STROBEBRIGHT: i32 = 5;
const FASTDARK: i32 = 15;
const SLOWDARK: i32 = 35;
const MAXINT: i32 = 0x7fffffff;

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum MoveResult { Ok, Crushed, PastDest }

macro_rules! th_get {
    ($self:ident, $id:expr, $variant:ident) => {
        match &$self.thinkers[$id].kind { ThinkerKind::$variant(d) => d.clone(), _ => unreachable!() }
    };
}
macro_rules! th_set {
    ($self:ident, $id:expr, $variant:ident, $val:expr) => {
        $self.thinkers[$id].kind = ThinkerKind::$variant($val)
    };
}

impl Game {
    // ---------------- utilities ----------------
    fn get_side(&self, sec: usize, i: usize, side: usize) -> usize {
        self.lines[self.sector_line(sec, i)].sidenum[side] as usize
    }
    fn get_sector(&self, sec: usize, i: usize, side: usize) -> usize {
        self.sides[self.get_side(sec, i, side)].sector
    }
    fn two_sided(&self, sec: usize, i: usize) -> bool {
        self.lines[self.sector_line(sec, i)].flags & ML_TWOSIDED != 0
    }
    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.lines[line];
        if l.flags & ML_TWOSIDED == 0 { return None; }
        if l.frontsector == Some(sec) { return l.backsector; }
        l.frontsector
    }
    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.sectors[sec].floorheight;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].floorheight < floor { floor = self.sectors[o].floorheight; }
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].floorheight > floor { floor = self.sectors[o].floorheight; }
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for i in 0..self.sectors[sec].linecount {
            let o = match self.get_next_sector(self.sector_line(sec, i), sec) { Some(o) => o, None => continue };
            if self.sectors[o].floorheight > height {
                if list.len() == 21 { height = self.sectors[o].floorheight; }
                else if list.len() == 22 { crate::fatal("Sector with more than 22 adjoining sectors"); }
                list.push(self.sectors[o].floorheight);
            }
        }
        if list.is_empty() {
            return if self.gameversion < EXE_DOOM_1_5 { 0 } else { currentheight };
        }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = MAXINT;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].ceilingheight < h { h = self.sectors[o].ceilingheight; }
            }
        }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].ceilingheight > h { h = self.sectors[o].ceilingheight; }
            }
        }
        h
    }
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.sectors.len() {
            if self.sectors[i].tag == tag { return i as i32; }
        }
        -1
    }
    fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for i in 0..self.sectors[sec].linecount {
            if let Some(o) = self.get_next_sector(self.sector_line(sec, i), sec) {
                if self.sectors[o].lightlevel < min { min = self.sectors[o].lightlevel; }
            }
        }
        min
    }

    // ---------------- T_MovePlane ----------------
    pub fn move_plane(&mut self, sec: usize, speed: Fixed, dest: Fixed, crush: i32, floor_or_ceiling: i32, direction: i32) -> MoveResult {
        if floor_or_ceiling == 0 {
            if direction == -1 {
                if self.sectors[sec].floorheight.wrapping_sub(speed) < dest {
                    let lastpos = self.sectors[sec].floorheight;
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crush) {
                        self.sectors[sec].floorheight = lastpos;
                        self.change_sector(sec, crush);
                    }
                    return MoveResult::PastDest;
                } else {
                    let lastpos = self.sectors[sec].floorheight;
                    self.sectors[sec].floorheight = lastpos.wrapping_sub(speed);
                    if self.change_sector(sec, crush) {
                        self.sectors[sec].floorheight = lastpos;
                        self.change_sector(sec, crush);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if self.sectors[sec].floorheight.wrapping_add(speed) > dest {
                    let lastpos = self.sectors[sec].floorheight;
                    self.sectors[sec].floorheight = dest;
                    if self.change_sector(sec, crush) {
                        self.sectors[sec].floorheight = lastpos;
                        self.change_sector(sec, crush);
                    }
                    return MoveResult::PastDest;
                } else {
                    let lastpos = self.sectors[sec].floorheight;
                    self.sectors[sec].floorheight = lastpos.wrapping_add(speed);
                    if self.change_sector(sec, crush) {
                        if crush == 1 { return MoveResult::Crushed; }
                        self.sectors[sec].floorheight = lastpos;
                        self.change_sector(sec, crush);
                        return MoveResult::Crushed;
                    }
                }
            }
        } else if floor_or_ceiling == 1 {
            if direction == -1 {
                if self.sectors[sec].ceilingheight.wrapping_sub(speed) < dest {
                    let lastpos = self.sectors[sec].ceilingheight;
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crush) {
                        self.sectors[sec].ceilingheight = lastpos;
                        self.change_sector(sec, crush);
                    }
                    return MoveResult::PastDest;
                } else {
                    let lastpos = self.sectors[sec].ceilingheight;
                    self.sectors[sec].ceilingheight = lastpos.wrapping_sub(speed);
                    if self.change_sector(sec, crush) {
                        if crush == 1 { return MoveResult::Crushed; }
                        self.sectors[sec].ceilingheight = lastpos;
                        self.change_sector(sec, crush);
                        return MoveResult::Crushed;
                    }
                }
            } else if direction == 1 {
                if self.sectors[sec].ceilingheight.wrapping_add(speed) > dest {
                    let lastpos = self.sectors[sec].ceilingheight;
                    self.sectors[sec].ceilingheight = dest;
                    if self.change_sector(sec, crush) {
                        self.sectors[sec].ceilingheight = lastpos;
                        self.change_sector(sec, crush);
                    }
                    return MoveResult::PastDest;
                } else {
                    self.sectors[sec].ceilingheight = self.sectors[sec].ceilingheight.wrapping_add(speed);
                    self.change_sector(sec, crush);
                }
            }
        }
        MoveResult::Ok
    }

    fn sec_sound(&mut self, sec: usize, sfx: i32) { self.start_sound(SoundOrigin::Sector(sec), sfx); }

    // ---------------- sector specials ----------------
    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.sector_of(mo);
        if self.mobjs[mo].z != self.sectors[sec].floorheight { return; }
        match self.sectors[sec].special {
            5 => if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 10); },
            7 => if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 5); },
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                }
            }
            9 => { self.players[pn].secretcount += 1; self.sectors[sec].special = 0; }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                if self.players[pn].health <= 10 { self.g_exit_level(); }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.deathmatch != 0 {
            if self.avg_parm { self.level_timer = true; self.level_time_count = 20 * 60 * 35; }
            if let Some(t) = self.timer_parm { self.level_timer = true; self.level_time_count = t * 60 * 35; }
        }
        for s in 0..self.sectors.len() {
            match self.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, FASTDARK, false),
                3 => self.spawn_strobe_flash(s, SLOWDARK, false),
                4 => { self.spawn_strobe_flash(s, FASTDARK, false); self.sectors[s].special = 4; }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, SLOWDARK, true),
                13 => self.spawn_strobe_flash(s, FASTDARK, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => if self.gameversion > EXE_DOOM_1_2 { self.spawn_fire_flicker(s); },
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for l in 0..self.lines.len() {
            if self.lines[l].special == 48 {
                if self.linespeciallist.len() >= 64 { crate::fatal("Too many scrolling wall linedefs"); }
                self.linespeciallist.push(l);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 { self.g_exit_level(); }
        }
        let lt = self.leveltime;
        for a in self.anims.iter() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture { self.gfx.texturetranslation[i as usize] = pic; }
                else { self.gfx.flattranslation[i as usize] = pic; }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let l = self.linespeciallist[k];
            if self.lines[l].special == 48 {
                let s = self.lines[l].sidenum[0] as usize;
                self.sides[s].textureoffset = self.sides[s].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    if let Some(line) = b.line {
                        let s = self.lines[line].sidenum[0] as usize;
                        match b.where_ {
                            0 => self.sides[s].toptexture = b.btexture,
                            1 => self.sides[s].midtexture = b.btexture,
                            _ => self.sides[s].bottomtexture = b.btexture,
                        }
                    }
                    self.start_sound(SoundOrigin::Button(i), sfx_swtchn);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    // ---------------- line triggers ----------------
    pub fn cross_special_line(&mut self, line: usize, side: i32, thing: usize) {
        let special = self.lines[line].special;
        if self.mobjs[thing].player.is_none() {
            if self.gameversion <= EXE_DOOM_1_2 {
                if special > 98 && special != 104 { return; }
            } else {
                match self.mobjs[thing].type_ {
                    MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
                    _ => {}
                }
            }
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let tag = self.lines[line].tag;
        let once = |g: &mut Game| g.lines[line].special = 0;
        match special {
            2 => { self.ev_do_door(tag, DOOR_OPEN); once(self); }
            3 => { self.ev_do_door(tag, DOOR_CLOSE); once(self); }
            4 => { self.ev_do_door(tag, DOOR_NORMAL); once(self); }
            5 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE); once(self); }
            6 => { self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door(tag, DOOR_CLOSE30_THEN_OPEN); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(Some(line), tag, FLOOR_LOWER); once(self); }
            22 => { self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE); once(self); }
            30 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TO_TEXTURE); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(Some(line), tag, FLOOR_TURBO_LOWER); once(self); }
            37 => { self.ev_do_floor(Some(line), tag, FLOOR_LOWER_AND_CHANGE); once(self); }
            38 => { self.ev_do_floor(Some(line), tag, FLOOR_LOWER_TO_LOWEST); once(self); }
            39 => { self.ev_teleport(line, side, thing); once(self); }
            40 => {
                self.ev_do_ceiling(tag, CEIL_RAISE_TO_HIGHEST);
                self.ev_do_floor(Some(line), tag, FLOOR_LOWER_TO_LOWEST);
                once(self);
            }
            44 => { self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH); once(self); }
            52 => self.g_exit_level(),
            53 => { self.ev_do_plat(line, PLAT_PERPETUAL_RAISE, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_CRUSH); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_24); once(self); }
            59 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_24_AND_CHANGE); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door(tag, DOOR_BLAZE_RAISE); once(self); }
            109 => { self.ev_do_door(tag, DOOR_BLAZE_OPEN); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door(tag, DOOR_BLAZE_CLOSE); once(self); }
            119 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TO_NEAREST); once(self); }
            121 => { self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0); once(self); }
            124 => self.g_secret_exit_level(),
            125 => {
                if self.mobjs[thing].player.is_none() {
                    self.ev_teleport(line, side, thing);
                    once(self);
                }
            }
            130 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TURBO); once(self); }
            141 => { self.ev_do_ceiling(tag, CEIL_SILENT_CRUSH_AND_RAISE); once(self); }
            // retriggerable
            72 => { self.ev_do_ceiling(tag, CEIL_LOWER_AND_CRUSH); }
            73 => { self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door(tag, DOOR_CLOSE); }
            76 => { self.ev_do_door(tag, DOOR_CLOSE30_THEN_OPEN); }
            77 => { self.ev_do_ceiling(tag, CEIL_FAST_CRUSH_AND_RAISE); }
            79 => { self.ev_light_turn_on(tag, 35); }
            80 => { self.ev_light_turn_on(tag, 0); }
            81 => { self.ev_light_turn_on(tag, 255); }
            82 => { self.ev_do_floor(Some(line), tag, FLOOR_LOWER_TO_LOWEST); }
            83 => { self.ev_do_floor(Some(line), tag, FLOOR_LOWER); }
            84 => { self.ev_do_floor(Some(line), tag, FLOOR_LOWER_AND_CHANGE); }
            86 => { self.ev_do_door(tag, DOOR_OPEN); }
            87 => { self.ev_do_plat(line, PLAT_PERPETUAL_RAISE, 0); }
            88 => { self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 0); }
            89 => { self.ev_stop_plat(tag); }
            90 => { self.ev_do_door(tag, DOOR_NORMAL); }
            91 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE); }
            92 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_24); }
            93 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_24_AND_CHANGE); }
            94 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_CRUSH); }
            95 => { self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); }
            96 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TO_TEXTURE); }
            97 => { self.ev_teleport(line, side, thing); }
            98 => { self.ev_do_floor(Some(line), tag, FLOOR_TURBO_LOWER); }
            105 => { self.ev_do_door(tag, DOOR_BLAZE_RAISE); }
            106 => { self.ev_do_door(tag, DOOR_BLAZE_OPEN); }
            107 => { self.ev_do_door(tag, DOOR_BLAZE_CLOSE); }
            120 => { self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0); }
            126 => { if self.mobjs[thing].player.is_none() { self.ev_teleport(line, side, thing); } }
            128 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TO_NEAREST); }
            129 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TURBO); }
            _ => {}
        }
    }

    pub fn shoot_special_line(&mut self, thing: usize, line: usize) {
        let special = self.lines[line].special;
        if self.mobjs[thing].player.is_none() && special != 46 { return; }
        let tag = self.lines[line].tag;
        match special {
            24 => { self.ev_do_floor(Some(line), tag, FLOOR_RAISE); self.change_switch_texture(line, false); }
            46 => { self.ev_do_door(tag, DOOR_OPEN); self.change_switch_texture(line, true); }
            47 => { self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0); self.change_switch_texture(line, false); }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: usize, line: usize, side: i32) -> bool {
        let special = self.lines[line].special;
        if side != 0 && special != 124 { return false; }
        if self.mobjs[thing].player.is_none() {
            if self.lines[line].flags & ML_SECRET != 0 { return false; }
            match special { 1 | 32 | 33 | 34 => {}, _ => return false }
        }
        let tag = self.lines[line].tag;
        macro_rules! sw { ($e:expr, $again:expr) => {{ if $e { self.change_switch_texture(line, $again); } }} }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => { self.change_switch_texture(line, false); self.g_exit_level(); }
            14 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TO_NEAREST), false),
            20 => sw!(self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 0), false),
            23 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_LOWER_TO_LOWEST), false),
            29 => sw!(self.ev_do_door(tag, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR), false),
            71 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_TURBO_LOWER), false),
            49 => sw!(self.ev_do_ceiling(tag, CEIL_CRUSH_AND_RAISE), false),
            50 => sw!(self.ev_do_door(tag, DOOR_CLOSE), false),
            51 => { self.change_switch_texture(line, false); self.g_secret_exit_level(); }
            55 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_CRUSH), false),
            101 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE), false),
            102 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_LOWER), false),
            103 => sw!(self.ev_do_door(tag, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(tag, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(tag, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(tag, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_512), false),
            42 => sw!(self.ev_do_door(tag, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(tag, CEIL_LOWER_TO_FLOOR), true),
            45 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_LOWER), true),
            60 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_LOWER_TO_LOWEST), true),
            61 => sw!(self.ev_do_door(tag, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(line, PLAT_DOWN_WAIT_UP_STAY, 1), true),
            63 => sw!(self.ev_do_door(tag, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE), true),
            66 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(line, PLAT_RAISE_AND_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_CRUSH), true),
            68 => sw!(self.ev_do_plat(line, PLAT_RAISE_TO_NEAREST_AND_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TO_NEAREST), true),
            70 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_TURBO_LOWER), true),
            114 => sw!(self.ev_do_door(tag, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(tag, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(tag, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(line, PLAT_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(Some(line), tag, FLOOR_RAISE_TURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), true),
            138 => { self.ev_light_turn_on(tag, 255); self.change_switch_texture(line, true); }
            139 => { self.ev_light_turn_on(tag, 35); self.change_switch_texture(line, true); }
            _ => {}
        }
        true
    }

    // ---------------- switches ----------------
    pub fn init_switch_list(&mut self) {
        let cutoff = match self.gamemode {
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
            _ => 1,
        };
        self.switchlist.clear();
        for &(n1, n2, ep) in SWITCHLIST.iter() {
            if ep <= cutoff {
                let a = self.gfx.texture_num(n1);
                let b = self.gfx.texture_num(n2);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for &(istex, endname, startname, speed) in ANIMDEFS.iter() {
            let (picnum, basepic);
            if istex {
                if self.gfx.check_texture_num(startname) == -1 { continue; }
                picnum = self.gfx.texture_num(endname);
                basepic = self.gfx.texture_num(startname);
            } else {
                if self.wad.check_num(startname) == -1 { continue; }
                picnum = self.gfx.flat_num(&self.wad, endname);
                basepic = self.gfx.flat_num(&self.wad, startname);
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", startname, endname));
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
    }

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again { self.lines[line].special = 0; }
        let s = self.lines[line].sidenum[0] as usize;
        let mut sound = sfx_swtchn;
        if self.lines[line].special == 11 { sound = sfx_swtchx; }
        let origin = match self.buttonlist[0].soundorg { Some(sec) => SoundOrigin::Sector(sec), None => SoundOrigin::None };
        for i in 0..self.numswitches * 2 {
            let sw = self.switchlist[i];
            let partner = self.switchlist[i ^ 1];
            let where_ = if sw == self.sides[s].toptexture { 0 }
                else if sw == self.sides[s].midtexture { 1 }
                else if sw == self.sides[s].bottomtexture { 2 }
                else { continue };
            self.start_sound(origin, sound);
            match where_ {
                0 => self.sides[s].toptexture = partner,
                1 => self.sides[s].midtexture = partner,
                _ => self.sides[s].bottomtexture = partner,
            }
            if use_again { self.start_button(line, where_, sw, 35); }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 && self.buttonlist[i].line == Some(line) { return; }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer == 0 {
                self.buttonlist[i] = Button { line: Some(line), where_, btexture: texture, btimer: time, soundorg: self.lines[line].frontsector };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ---------------- doors ----------------
    pub fn t_vertical_door(&mut self, id: usize) {
        let mut d = th_get!(self, id, Door);
        let sec = d.sector;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DOOR_BLAZE_RAISE => { d.direction = -1; self.sec_sound(sec, sfx_bdcls); }
                        DOOR_NORMAL => { d.direction = -1; self.sec_sound(sec, sfx_dorcls); }
                        DOOR_CLOSE30_THEN_OPEN => { d.direction = 1; self.sec_sound(sec, sfx_doropn); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DOOR_RAISE_IN_5_MINS {
                    d.direction = 1;
                    d.type_ = DOOR_NORMAL;
                    self.sec_sound(sec, sfx_doropn);
                }
            }
            -1 => {
                let fh = self.sectors[sec].floorheight;
                let res = self.move_plane(sec, d.speed, fh, 0, 1, -1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_BLAZE_CLOSE => {
                            self.sectors[sec].specialdata = None;
                            self.remove_thinker(id);
                            self.sec_sound(sec, sfx_bdcls);
                        }
                        DOOR_NORMAL | DOOR_CLOSE => {
                            self.sectors[sec].specialdata = None;
                            self.remove_thinker(id);
                        }
                        DOOR_CLOSE30_THEN_OPEN => { d.direction = 0; d.topcountdown = 35 * 30; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DOOR_BLAZE_CLOSE | DOOR_CLOSE => {}
                        _ => { d.direction = 1; self.sec_sound(sec, sfx_doropn); }
                    }
                }
            }
            1 => {
                let res = self.move_plane(sec, d.speed, d.topheight, 0, 1, 1);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DOOR_BLAZE_RAISE | DOOR_NORMAL => { d.direction = 0; d.topcountdown = d.topwait; }
                        DOOR_CLOSE30_THEN_OPEN | DOOR_BLAZE_OPEN | DOOR_OPEN => {
                            self.sectors[sec].specialdata = None;
                            self.remove_thinker(id);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        th_set!(self, id, Door, d);
    }

    pub fn ev_do_door(&mut self, tag: i32, type_: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut d = Door { type_, sector: sec, topwait: VDOORWAIT, speed: VDOORSPEED, ..Default::default() };
            match type_ {
                DOOR_BLAZE_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.sec_sound(sec, sfx_bdcls);
                }
                DOOR_CLOSE => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.direction = -1;
                    self.sec_sound(sec, sfx_dorcls);
                }
                DOOR_CLOSE30_THEN_OPEN => {
                    d.topheight = self.sectors[sec].ceilingheight;
                    d.direction = -1;
                    self.sec_sound(sec, sfx_dorcls);
                }
                DOOR_BLAZE_RAISE | DOOR_BLAZE_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != self.sectors[sec].ceilingheight { self.sec_sound(sec, sfx_bdopn); }
                }
                DOOR_NORMAL | DOOR_OPEN => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != self.sectors[sec].ceilingheight { self.sec_sound(sec, sfx_doropn); }
                }
                _ => {}
            }
            // thinker is added before the sound in the original, but sound order doesn't affect thinkers
            let id = self.add_thinker(ThinkerKind::Door(d));
            self.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_do_locked_door(&mut self, line: usize, type_: i32, thing: usize) -> bool {
        let pn = match self.mobjs[thing].player { Some(p) => p, None => return false };
        let c = self.players[pn].cards;
        let (ok, msg) = match self.lines[line].special {
            99 | 133 => (c[IT_BLUECARD] || c[IT_BLUESKULL], "PD_BLUEO"),
            134 | 135 => (c[IT_REDCARD] || c[IT_REDSKULL], "PD_REDO"),
            136 | 137 => (c[IT_YELLOWCARD] || c[IT_YELLOWSKULL], "PD_YELLOWO"),
            _ => (true, ""),
        };
        if !ok {
            let t = self.text(msg);
            self.players[pn].message = Some(t);
            self.start_sound(SoundOrigin::None, sfx_oof);
            return false;
        }
        let tag = self.lines[line].tag;
        self.ev_do_door(tag, type_)
    }

    pub fn ev_vertical_door(&mut self, line: usize, thing: usize) {
        let player = self.mobjs[thing].player;
        let special = self.lines[line].special;
        let key = match special {
            26 | 32 => Some((IT_BLUECARD, IT_BLUESKULL, "PD_BLUEK")),
            27 | 34 => Some((IT_YELLOWCARD, IT_YELLOWSKULL, "PD_YELLOWK")),
            28 | 33 => Some((IT_REDCARD, IT_REDSKULL, "PD_REDK")),
            _ => None,
        };
        if let Some((a, b, msg)) = key {
            let pn = match player { Some(p) => p, None => return };
            if !self.players[pn].cards[a] && !self.players[pn].cards[b] {
                let t = self.text(msg);
                self.players[pn].message = Some(t);
                self.start_sound(SoundOrigin::None, sfx_oof);
                return;
            }
        }
        let sec = self.sides[self.lines[line].sidenum[1] as usize].sector;
        if let Some(sd) = self.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    // door->direction aliasing (spec ch08 quirk 14)
                    let dir = match &self.thinkers[sd].kind {
                        ThinkerKind::Door(d) => d.direction,
                        ThinkerKind::Ceiling(c) => c.speed,
                        ThinkerKind::Floor(f) => f.newspecial,
                        ThinkerKind::Plat(p) => p.wait,
                        _ => 0,
                    };
                    let newdir = if dir == -1 { 1 } else {
                        if player.is_none() { return; }
                        -1
                    };
                    match &mut self.thinkers[sd].kind {
                        ThinkerKind::Door(d) => d.direction = newdir,
                        ThinkerKind::Ceiling(c) => c.speed = newdir,
                        ThinkerKind::Floor(f) => f.newspecial = newdir,
                        ThinkerKind::Plat(p) => p.wait = newdir,
                        _ => {}
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.sec_sound(sec, sfx_bdopn),
            _ => self.sec_sound(sec, sfx_doropn),
        }
        let mut d = Door { sector: sec, direction: 1, speed: VDOORSPEED, topwait: VDOORWAIT, ..Default::default() };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DOOR_NORMAL,
            31 | 32 | 33 | 34 => { d.type_ = DOOR_OPEN; self.lines[line].special = 0; }
            117 => { d.type_ = DOOR_BLAZE_RAISE; d.speed = VDOORSPEED * 4; }
            118 => { d.type_ = DOOR_BLAZE_OPEN; d.speed = VDOORSPEED * 4; self.lines[line].special = 0; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let id = self.add_thinker(ThinkerKind::Door(d));
        self.sectors[sec].specialdata = Some(id);
    }

    fn spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { sector: sec, direction: 0, type_: DOOR_NORMAL, speed: VDOORSPEED, topcountdown: 30 * 35, ..Default::default() };
        let id = self.add_thinker(ThinkerKind::Door(d));
        self.sectors[sec].specialdata = Some(id);
        self.sectors[sec].special = 0;
    }

    fn spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let d = Door {
            sector: sec, direction: 2, type_: DOOR_RAISE_IN_5_MINS, speed: VDOORSPEED,
            topheight: self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT),
            topwait: VDOORWAIT, topcountdown: 5 * 60 * 35,
        };
        let id = self.add_thinker(ThinkerKind::Door(d));
        self.sectors[sec].specialdata = Some(id);
        self.sectors[sec].special = 0;
    }

    // ---------------- floors ----------------
    pub fn t_move_floor(&mut self, id: usize) {
        let f = th_get!(self, id, Floor);
        let sec = f.sector;
        let res = self.move_plane(sec, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 { self.sec_sound(sec, sfx_stnmov); }
        if res == MoveResult::PastDest {
            self.sectors[sec].specialdata = None;
            if f.direction == 1 && f.type_ == FLOOR_DONUT_RAISE {
                self.sectors[sec].special = f.newspecial;
                self.sectors[sec].floorpic = f.texture as i32;
            }
            if f.direction == -1 && f.type_ == FLOOR_LOWER_AND_CHANGE {
                self.sectors[sec].special = f.newspecial;
                self.sectors[sec].floorpic = f.texture as i32;
            }
            self.remove_thinker(id);
            self.sec_sound(sec, sfx_pstop);
        }
    }

    pub fn ev_do_floor(&mut self, line: Option<usize>, tag: i32, ftype: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut f = FloorMove { type_: ftype, crush: 0, sector: sec, ..Default::default() };
            let fh = self.sectors[sec].floorheight;
            match ftype {
                FLOOR_LOWER => { f.direction = -1; f.speed = FLOORSPEED; f.floordestheight = self.find_highest_floor_surrounding(sec); }
                FLOOR_LOWER_TO_LOWEST => { f.direction = -1; f.speed = FLOORSPEED; f.floordestheight = self.find_lowest_floor_surrounding(sec); }
                FLOOR_TURBO_LOWER => {
                    f.direction = -1; f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if self.gameversion <= EXE_DOOM_1_2 || f.floordestheight != fh {
                        f.floordestheight = f.floordestheight.wrapping_add(8 * FRACUNIT);
                    }
                }
                FLOOR_RAISE_CRUSH | FLOOR_RAISE => {
                    if ftype == FLOOR_RAISE_CRUSH { f.crush = 1; }
                    f.direction = 1; f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > self.sectors[sec].ceilingheight { f.floordestheight = self.sectors[sec].ceilingheight; }
                    if ftype == FLOOR_RAISE_CRUSH { f.floordestheight = f.floordestheight.wrapping_sub(8 * FRACUNIT); }
                }
                FLOOR_RAISE_TURBO => { f.direction = 1; f.speed = FLOORSPEED * 4; f.floordestheight = self.find_next_highest_floor(sec, fh); }
                FLOOR_RAISE_TO_NEAREST => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = self.find_next_highest_floor(sec, fh); }
                FLOOR_RAISE_24 => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(24 * FRACUNIT); }
                FLOOR_RAISE_512 => { f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(512 * FRACUNIT); }
                FLOOR_RAISE_24_AND_CHANGE => {
                    f.direction = 1; f.speed = FLOORSPEED; f.floordestheight = fh.wrapping_add(24 * FRACUNIT);
                    if let Some(l) = line {
                        if let Some(fs) = self.lines[l].frontsector {
                            self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                            self.sectors[sec].special = self.sectors[fs].special;
                        }
                    }
                }
                FLOOR_RAISE_TO_TEXTURE => {
                    let mut minsize = MAXINT;
                    f.direction = 1; f.speed = FLOORSPEED;
                    for i in 0..self.sectors[sec].linecount {
                        if self.two_sided(sec, i) {
                            for sd in 0..2 {
                                let s = self.get_side(sec, i, sd);
                                let bt = self.sides[s].bottomtexture;
                                if bt >= 0 {
                                    let h = self.gfx.textureheight[bt as usize];
                                    if h < minsize { minsize = h; }
                                }
                            }
                        }
                    }
                    f.floordestheight = fh.wrapping_add(minsize);
                }
                FLOOR_LOWER_AND_CHANGE => {
                    f.direction = -1; f.speed = FLOORSPEED;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = self.sectors[sec].floorpic as i16;
                    let total = self.linebuffer.len();
                    let mut cur = sec;
                    let mut i = 0;
                    while i < self.sectors[cur].linecount {
                        if self.sectors[sec].lines_start + i >= total { break; }
                        if self.two_sided(sec, i) {
                            let s0 = self.get_side(sec, i, 0);
                            cur = if self.sides[s0].sector == sec { self.get_sector(sec, i, 1) } else { self.get_sector(sec, i, 0) };
                            if self.gameversion < EXE_DOOM_1_5 || self.sectors[cur].floorheight == f.floordestheight {
                                f.texture = self.sectors[cur].floorpic as i16;
                                f.newspecial = self.sectors[cur].special;
                                break;
                            }
                        }
                        i += 1;
                    }
                }
                _ => {}
            }
            let id = self.add_thinker(ThinkerKind::Floor(f));
            self.sectors[sec].specialdata = Some(id);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, tag: i32, turbo: bool) -> bool {
        let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let mut sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut height = self.sectors[sec].floorheight.wrapping_add(stairsize);
            let f = FloorMove { type_: FLOOR_LOWER, crush: 10, sector: sec, direction: 1, speed, floordestheight: height, ..Default::default() };
            let id = self.add_thinker(ThinkerKind::Floor(f));
            self.sectors[sec].specialdata = Some(id);
            let texture = self.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for i in 0..self.sectors[sec].linecount {
                    let l = self.sector_line(sec, i);
                    if self.lines[l].flags & ML_TWOSIDED == 0 { continue; }
                    if self.lines[l].frontsector != Some(secnum as usize) { continue; }
                    let tsec = match self.lines[l].backsector { Some(t) => t, None => continue };
                    if self.sectors[tsec].floorpic != texture { continue; }
                    height = height.wrapping_add(stairsize);
                    if self.sectors[tsec].specialdata.is_some() { continue; }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = FloorMove { type_: FLOOR_LOWER, crush: 10, sector: sec, direction: 1, speed, floordestheight: height, ..Default::default() };
                    let id = self.add_thinker(ThinkerKind::Floor(f));
                    self.sectors[sec].specialdata = Some(id);
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    pub fn ev_do_donut(&mut self, tag: i32) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s1 = secnum as usize;
            if self.sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            let l0 = self.sector_line(s1, 0);
            let s2 = match self.get_next_sector(l0, s1) { Some(s) => s, None => continue };
            for i in 0..self.sectors[s2].linecount {
                let li = self.sector_line(s2, i);
                if self.lines[li].backsector == Some(s1) { continue; }
                let s3 = match self.lines[li].backsector { Some(s) => s, None => crate::fatal("EV_DoDonut: one-sided line in donut ring") };
                let a = FloorMove {
                    type_: FLOOR_DONUT_RAISE, crush: 0, direction: 1, sector: s2, speed: FLOORSPEED / 2,
                    texture: self.sectors[s3].floorpic as i16, newspecial: 0, floordestheight: self.sectors[s3].floorheight,
                };
                let id = self.add_thinker(ThinkerKind::Floor(a));
                self.sectors[s2].specialdata = Some(id);
                let b = FloorMove {
                    type_: FLOOR_LOWER, crush: 0, direction: -1, sector: s1, speed: FLOORSPEED / 2,
                    floordestheight: self.sectors[s3].floorheight, ..Default::default()
                };
                let id = self.add_thinker(ThinkerKind::Floor(b));
                self.sectors[s1].specialdata = Some(id);
                break;
            }
        }
        rtn
    }

    // ---------------- ceilings ----------------
    pub fn t_move_ceiling(&mut self, id: usize) {
        let mut c = th_get!(self, id, Ceiling);
        let sec = c.sector;
        let mut removed = false;
        match c.direction {
            1 => {
                let res = self.move_plane(sec, c.speed, c.topheight, 0, 1, 1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE { self.sec_sound(sec, sfx_stnmov); }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_RAISE_TO_HIGHEST => { self.remove_active_ceiling(id); removed = true; }
                        CEIL_SILENT_CRUSH_AND_RAISE => { self.sec_sound(sec, sfx_pstop); c.direction = -1; }
                        CEIL_FAST_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.move_plane(sec, c.speed, c.bottomheight, c.crush, 1, -1);
                if self.leveltime & 7 == 0 && c.type_ != CEIL_SILENT_CRUSH_AND_RAISE { self.sec_sound(sec, sfx_stnmov); }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE => { self.sec_sound(sec, sfx_pstop); c.speed = CEILSPEED; c.direction = 1; }
                        CEIL_CRUSH_AND_RAISE => { c.speed = CEILSPEED; c.direction = 1; }
                        CEIL_FAST_CRUSH_AND_RAISE => c.direction = 1,
                        CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => { self.remove_active_ceiling(id); removed = true; }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        let _ = removed;
        th_set!(self, id, Ceiling, c);
    }

    pub fn ev_do_ceiling(&mut self, tag: i32, ctype: i32) -> bool {
        match ctype {
            CEIL_FAST_CRUSH_AND_RAISE | CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE => self.activate_in_stasis_ceiling(tag),
            _ => {}
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut c = Ceiling { sector: sec, crush: 0, ..Default::default() };
            let (fh, ch) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
            match ctype {
                CEIL_FAST_CRUSH_AND_RAISE => {
                    c.crush = 1; c.topheight = ch; c.bottomheight = fh.wrapping_add(8 * FRACUNIT);
                    c.direction = -1; c.speed = CEILSPEED * 2;
                }
                CEIL_SILENT_CRUSH_AND_RAISE | CEIL_CRUSH_AND_RAISE | CEIL_LOWER_AND_CRUSH | CEIL_LOWER_TO_FLOOR => {
                    if ctype == CEIL_SILENT_CRUSH_AND_RAISE || ctype == CEIL_CRUSH_AND_RAISE {
                        c.crush = 1;
                        c.topheight = ch;
                    }
                    c.bottomheight = fh;
                    if ctype != CEIL_LOWER_TO_FLOOR { c.bottomheight = c.bottomheight.wrapping_add(8 * FRACUNIT); }
                    c.direction = -1; c.speed = CEILSPEED;
                }
                CEIL_RAISE_TO_HIGHEST => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1; c.speed = CEILSPEED;
                }
                _ => {}
            }
            c.tag = self.sectors[sec].tag;
            c.type_ = ctype;
            let id = self.add_thinker(ThinkerKind::Ceiling(c));
            self.sectors[sec].specialdata = Some(id);
            self.add_active_ceiling(id);
        }
        rtn
    }

    fn add_active_ceiling(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeceilings[i].is_none() { self.activeceilings[i] = Some(id); return; }
        }
    }

    fn remove_active_ceiling(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeceilings[i] == Some(id) {
                let sec = th_get!(self, id, Ceiling).sector;
                self.sectors[sec].specialdata = None;
                self.remove_thinker(id);
                self.activeceilings[i] = None;
                return;
            }
        }
    }

    fn activate_in_stasis_ceiling(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let ThinkerKind::Ceiling(c) = &mut self.thinkers[id].kind {
                    if c.tag == tag && c.direction == 0 {
                        c.direction = c.olddirection;
                        self.thinkers[id].func = ThinkFunc::Active;
                    }
                }
            }
        }
    }

    pub fn ev_ceiling_crush_stop(&mut self, tag: i32) -> bool {
        let mut rtn = false;
        for i in 0..30 {
            if let Some(id) = self.activeceilings[i] {
                if let ThinkerKind::Ceiling(c) = &mut self.thinkers[id].kind {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.direction = 0;
                        self.thinkers[id].func = ThinkFunc::Null;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    // ---------------- plats ----------------
    pub fn t_plat_raise(&mut self, id: usize) {
        let mut p = th_get!(self, id, Plat);
        let sec = p.sector;
        match p.status {
            PLAT_UP => {
                let res = self.move_plane(sec, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == PLAT_RAISE_AND_CHANGE || p.type_ == PLAT_RAISE_TO_NEAREST_AND_CHANGE) && self.leveltime & 7 == 0 {
                    self.sec_sound(sec, sfx_stnmov);
                }
                if res == MoveResult::Crushed && p.crush == 0 {
                    p.count = p.wait;
                    p.status = PLAT_DOWN;
                    self.sec_sound(sec, sfx_pstart);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(sec, sfx_pstop);
                    th_set!(self, id, Plat, p.clone());
                    match p.type_ {
                        PLAT_BLAZE_DWUS | PLAT_DOWN_WAIT_UP_STAY | PLAT_RAISE_AND_CHANGE => self.remove_active_plat(id),
                        PLAT_RAISE_TO_NEAREST_AND_CHANGE => if self.gameversion > EXE_DOOM_1_2 { self.remove_active_plat(id); },
                        _ => {}
                    }
                    return;
                }
            }
            PLAT_DOWN => {
                let res = self.move_plane(sec, p.speed, p.low, 0, 0, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PLAT_WAITING;
                    self.sec_sound(sec, sfx_pstop);
                }
            }
            PLAT_WAITING => {
                p.count = p.count.wrapping_sub(1);
                if p.count == 0 {
                    p.status = if self.sectors[sec].floorheight == p.low { PLAT_UP } else { PLAT_DOWN };
                    self.sec_sound(sec, sfx_pstart);
                }
            }
            _ => {}
        }
        th_set!(self, id, Plat, p);
    }

    pub fn ev_do_plat(&mut self, line: usize, ptype: i32, amount: i32) -> bool {
        let tag = self.lines[line].tag;
        if ptype == PLAT_PERPETUAL_RAISE { self.activate_in_stasis(tag); }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut p = Plat { type_: ptype, sector: sec, crush: 0, tag, ..Default::default() };
            let fh = self.sectors[sec].floorheight;
            // thinker is created first (specialdata) in the original; RNG order unaffected
            match ptype {
                PLAT_RAISE_TO_NEAREST_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.sides[self.lines[line].sidenum[0] as usize].sector;
                    self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.sectors[sec].special = 0;
                    self.sec_sound(sec, sfx_stnmov);
                }
                PLAT_RAISE_AND_CHANGE => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.sides[self.lines[line].sidenum[0] as usize].sector;
                    self.sectors[sec].floorpic = self.sectors[fs].floorpic;
                    p.high = fh.wrapping_add(amount * FRACUNIT);
                    p.wait = 0;
                    p.status = PLAT_UP;
                    self.sec_sound(sec, sfx_stnmov);
                }
                PLAT_DOWN_WAIT_UP_STAY | PLAT_BLAZE_DWUS => {
                    p.speed = if ptype == PLAT_BLAZE_DWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PLAT_DOWN;
                    self.sec_sound(sec, sfx_pstart);
                }
                PLAT_PERPETUAL_RAISE => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * PLATWAIT;
                    p.status = self.p_random() & 1;
                    self.sec_sound(sec, sfx_pstart);
                }
                _ => {}
            }
            let id = self.add_thinker(ThinkerKind::Plat(p));
            self.sectors[sec].specialdata = Some(id);
            self.add_active_plat(id);
        }
        rtn
    }

    fn activate_in_stasis(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let ThinkerKind::Plat(p) = &mut self.thinkers[id].kind {
                    if p.tag == tag && p.status == PLAT_IN_STASIS {
                        p.status = p.oldstatus;
                        self.thinkers[id].func = ThinkFunc::Active;
                    }
                }
            }
        }
    }

    pub fn ev_stop_plat(&mut self, tag: i32) {
        for i in 0..30 {
            if let Some(id) = self.activeplats[i] {
                if let ThinkerKind::Plat(p) = &mut self.thinkers[id].kind {
                    if p.status != PLAT_IN_STASIS && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PLAT_IN_STASIS;
                        self.thinkers[id].func = ThinkFunc::Null;
                    }
                }
            }
        }
    }

    fn add_active_plat(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeplats[i].is_none() { self.activeplats[i] = Some(id); return; }
        }
        crate::fatal("P_AddActivePlat: no more plats!");
    }

    fn remove_active_plat(&mut self, id: usize) {
        for i in 0..30 {
            if self.activeplats[i] == Some(id) {
                let sec = th_get!(self, id, Plat).sector;
                self.sectors[sec].specialdata = None;
                self.remove_thinker(id);
                self.activeplats[i] = None;
                return;
            }
        }
        crate::fatal("P_RemoveActivePlat: can't find plat!");
    }

    // ---------------- lights ----------------
    pub fn t_fire_flicker(&mut self, id: usize) {
        let mut f = th_get!(self, id, Fire);
        f.count -= 1;
        if f.count == 0 {
            let amount = (self.p_random() & 3) * 16;
            let s = f.sector;
            if self.sectors[s].lightlevel - amount < f.minlight { self.sectors[s].lightlevel = f.minlight; }
            else { self.sectors[s].lightlevel = f.maxlight - amount; }
            f.count = 4;
        }
        th_set!(self, id, Fire, f);
    }

    fn spawn_fire_flicker(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let ll = self.sectors[sec].lightlevel;
        let f = FireFlicker { sector: sec, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll) + 16, count: 4 };
        self.add_thinker(ThinkerKind::Fire(f));
    }

    pub fn t_light_flash(&mut self, id: usize) {
        let mut f = th_get!(self, id, Flash);
        f.count -= 1;
        if f.count == 0 {
            let s = f.sector;
            if self.sectors[s].lightlevel == f.maxlight {
                self.sectors[s].lightlevel = f.minlight;
                f.count = (self.p_random() & f.mintime) + 1;
            } else {
                self.sectors[s].lightlevel = f.maxlight;
                f.count = (self.p_random() & f.maxtime) + 1;
            }
        }
        th_set!(self, id, Flash, f);
    }

    fn spawn_light_flash(&mut self, sec: usize) {
        self.sectors[sec].special = 0;
        let ll = self.sectors[sec].lightlevel;
        let mut f = LightFlash { sector: sec, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll), maxtime: 64, mintime: 7, count: 0 };
        f.count = (self.p_random() & f.maxtime) + 1;
        self.add_thinker(ThinkerKind::Flash(f));
    }

    pub fn t_strobe_flash(&mut self, id: usize) {
        let mut f = th_get!(self, id, Strobe);
        f.count -= 1;
        if f.count == 0 {
            let s = f.sector;
            if self.sectors[s].lightlevel == f.minlight {
                self.sectors[s].lightlevel = f.maxlight;
                f.count = f.brighttime;
            } else {
                self.sectors[s].lightlevel = f.minlight;
                f.count = f.darktime;
            }
        }
        th_set!(self, id, Strobe, f);
    }

    fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let ll = self.sectors[sec].lightlevel;
        let mut f = Strobe { sector: sec, darktime: fast_or_slow, brighttime: STROBEBRIGHT, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll), count: 0 };
        if f.minlight == f.maxlight { f.minlight = 0; }
        self.sectors[sec].special = 0;
        f.count = if in_sync { 1 } else { (self.p_random() & 7) + 1 };
        self.add_thinker(ThinkerKind::Strobe(f));
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.sectors[sec].specialdata.is_some() { continue; }
            self.spawn_strobe_flash(sec, SLOWDARK, false);
        }
    }

    pub fn t_glow(&mut self, id: usize) {
        let mut g = th_get!(self, id, Glow);
        let s = g.sector;
        match g.direction {
            -1 => {
                self.sectors[s].lightlevel -= GLOWSPEED;
                if self.sectors[s].lightlevel <= g.minlight {
                    self.sectors[s].lightlevel += GLOWSPEED;
                    g.direction = 1;
                }
            }
            1 => {
                self.sectors[s].lightlevel += GLOWSPEED;
                if self.sectors[s].lightlevel >= g.maxlight {
                    self.sectors[s].lightlevel -= GLOWSPEED;
                    g.direction = -1;
                }
            }
            _ => {}
        }
        th_set!(self, id, Glow, g);
    }

    fn spawn_glowing_light(&mut self, sec: usize) {
        let ll = self.sectors[sec].lightlevel;
        let g = Glow { sector: sec, minlight: self.find_min_surrounding_light(sec, ll), maxlight: ll, direction: -1 };
        self.sectors[sec].special = 0;
        self.add_thinker(ThinkerKind::Glow(g));
    }

    fn ev_light_turn_on(&mut self, tag: i32, mut bright: i32) {
        for j in 0..self.sectors.len() {
            if self.sectors[j].tag == tag {
                if bright == 0 {
                    for i in 0..self.sectors[j].linecount {
                        if let Some(o) = self.get_next_sector(self.sector_line(j, i), j) {
                            if self.sectors[o].lightlevel > bright { bright = self.sectors[o].lightlevel; }
                        }
                    }
                }
                self.sectors[j].lightlevel = bright;
            }
        }
    }

    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for j in 0..self.sectors.len() {
            if self.sectors[j].tag == tag {
                let mut min = self.sectors[j].lightlevel;
                for i in 0..self.sectors[j].linecount {
                    if let Some(o) = self.get_next_sector(self.sector_line(j, i), j) {
                        if self.sectors[o].lightlevel < min { min = self.sectors[o].lightlevel; }
                    }
                }
                self.sectors[j].lightlevel = min;
            }
        }
    }

    // ---------------- teleport ----------------
    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: usize) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.lines[line].tag;
        for i in 0..self.sectors.len() {
            if self.sectors[i].tag != tag { continue; }
            for m in self.mobj_list() {
                if self.mobjs[m].type_ != MT_TELEPORTMAN { continue; }
                if self.sector_of(m) != i { continue; }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my) = (self.mobjs[m].x, self.mobjs[m].y);
                if !self.teleport_move(thing, mx, my) { return false; }
                if self.gameversion != EXE_FINAL { self.mobjs[thing].z = self.mobjs[thing].floorz; }
                if let Some(pn) = self.mobjs[thing].player {
                    self.players[pn].viewz = self.mobjs[thing].z.wrapping_add(self.players[pn].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
                self.mobj_sound(fog, sfx_telept);
                let an = fine(self.mobjs[m].angle);
                let tz = self.mobjs[thing].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), tz, MT_TFOG);
                self.mobj_sound(fog, sfx_telept);
                if self.mobjs[thing].player.is_some() { self.mobjs[thing].reactiontime = 18; }
                let ang = self.mobjs[m].angle;
                let t = &mut self.mobjs[thing];
                t.angle = ang;
                t.momx = 0; t.momy = 0; t.momz = 0;
                return true;
            }
        }
        false
    }
}
