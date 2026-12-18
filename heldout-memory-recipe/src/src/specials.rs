// p_spec.c, p_switch.c, p_doors.c, p_floor.c, p_ceilng.c, p_plats.c, p_lights.c, p_telept.c
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::tables::*;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum MoveResult { Ok, Crushed, PastDest }

pub const VDOORSPEED: Fixed = FRACUNIT * 2;
pub const VDOORWAIT: i32 = 150;
pub const FLOORSPEED: Fixed = FRACUNIT;
pub const CEILSPEED: Fixed = FRACUNIT;
pub const PLATWAIT: i32 = 3;
pub const PLATSPEED: Fixed = FRACUNIT;
pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

const ANIMDEFS: &[(bool, &str, &str, i32)] = &[
    (false, "NUKAGE3", "NUKAGE1", 8), (false, "FWATER4", "FWATER1", 8), (false, "SWATER4", "SWATER1", 8),
    (false, "LAVA4", "LAVA1", 8), (false, "BLOOD3", "BLOOD1", 8), (false, "RROCK08", "RROCK05", 8),
    (false, "SLIME04", "SLIME01", 8), (false, "SLIME08", "SLIME05", 8), (false, "SLIME12", "SLIME09", 8),
    (true, "BLODGR4", "BLODGR1", 8), (true, "SLADRIP3", "SLADRIP1", 8), (true, "BLODRIP4", "BLODRIP1", 8),
    (true, "FIREWALL", "FIREWALA", 8), (true, "GSTFONT3", "GSTFONT1", 8), (true, "FIRELAVA", "FIRELAV3", 8),
    (true, "FIREMAG3", "FIREMAG1", 8), (true, "FIREBLU2", "FIREBLU1", 8), (true, "ROCKRED3", "ROCKRED1", 8),
    (true, "BFALL4", "BFALL1", 8), (true, "SFALL4", "SFALL1", 8), (true, "WFALL4", "WFALL1", 8),
    (true, "DBRAIN4", "DBRAIN1", 8),
];

const SWITCHES: &[(&str, &str, i32)] = &[
    ("SW1BRCOM", "SW2BRCOM", 1), ("SW1BRN1", "SW2BRN1", 1), ("SW1BRN2", "SW2BRN2", 1), ("SW1BRNGN", "SW2BRNGN", 1),
    ("SW1BROWN", "SW2BROWN", 1), ("SW1COMM", "SW2COMM", 1), ("SW1COMP", "SW2COMP", 1), ("SW1DIRT", "SW2DIRT", 1),
    ("SW1EXIT", "SW2EXIT", 1), ("SW1GRAY", "SW2GRAY", 1), ("SW1GRAY1", "SW2GRAY1", 1), ("SW1METAL", "SW2METAL", 1),
    ("SW1PIPE", "SW2PIPE", 1), ("SW1SLAD", "SW2SLAD", 1), ("SW1STARG", "SW2STARG", 1), ("SW1STON1", "SW2STON1", 1),
    ("SW1STON2", "SW2STON2", 1), ("SW1STONE", "SW2STONE", 1), ("SW1STRTN", "SW2STRTN", 1),
    ("SW1BLUE", "SW2BLUE", 2), ("SW1CMT", "SW2CMT", 2), ("SW1GARG", "SW2GARG", 2), ("SW1GSTON", "SW2GSTON", 2),
    ("SW1HOT", "SW2HOT", 2), ("SW1LION", "SW2LION", 2), ("SW1SATYR", "SW2SATYR", 2), ("SW1SKIN", "SW2SKIN", 2),
    ("SW1VINE", "SW2VINE", 2), ("SW1WOOD", "SW2WOOD", 2),
    ("SW1PANEL", "SW2PANEL", 3), ("SW1ROCK", "SW2ROCK", 3), ("SW1MET2", "SW2MET2", 3), ("SW1WDMET", "SW2WDMET", 3),
    ("SW1BRIK", "SW2BRIK", 3), ("SW1MOD1", "SW2MOD1", 3), ("SW1ZIM", "SW2ZIM", 3), ("SW1STON6", "SW2STON6", 3),
    ("SW1TEK", "SW2TEK", 3), ("SW1MARB", "SW2MARB", 3), ("SW1SKULL", "SW2SKULL", 3),
];

impl Game {
    pub fn p_init_pic_anims(&mut self) {
        self.anims.clear();
        for &(istex, endname, startname, speed) in ANIMDEFS {
            let (picnum, basepic);
            if istex {
                let Some(b) = self.rd.check_texture_num(startname) else { continue };
                basepic = b;
                picnum = self.rd.texture_num(endname);
            } else {
                if self.wad.check_num(startname).is_none() { continue; }
                picnum = self.rd.flat_num(&self.wad, endname);
                basepic = self.rd.flat_num(&self.wad, startname);
            }
            let numpics = picnum as i32 - basepic as i32 + 1;
            if numpics < 2 {
                eprintln!("P_InitPicAnims: bad cycle from {} to {}", startname, endname);
                continue;
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics: numpics as usize, speed });
        }
    }

    pub fn p_init_switch_list(&mut self) {
        let episode = match self.gamemode {
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
            _ => 1,
        };
        self.switchlist.clear();
        for &(n1, n2, ep) in SWITCHES {
            if ep <= episode {
                let a = self.rd.texture_num(n1);
                let b = self.rd.texture_num(n2);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    // ---------- helpers ----------
    pub fn get_next_sector(&self, li: usize, sec: usize) -> Option<usize> {
        let l = &self.lv.lines[li];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == sec { l.backsector } else { Some(l.frontsector) }
    }
    fn lines_of(&self, sec: usize) -> Vec<usize> { self.lv.sectors[sec].lines.clone() }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.lv.sectors[sec].floorheight;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].floorheight < floor { floor = self.lv.sectors[o].floorheight; }
            }
        }
        floor
    }
    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].floorheight > floor { floor = self.lv.sectors[o].floorheight; }
            }
        }
        floor
    }
    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut list = Vec::new();
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].floorheight > currentheight {
                    list.push(self.lv.sectors[o].floorheight);
                }
                if list.len() >= 20 { break; }
            }
        }
        if list.is_empty() { return currentheight; }
        *list.iter().min().unwrap()
    }
    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = i32::MAX;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].ceilingheight < h { h = self.lv.sectors[o].ceilingheight; }
            }
        }
        h
    }
    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut h = 0;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].ceilingheight > h { h = self.lv.sectors[o].ceilingheight; }
            }
        }
        h
    }
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.lv.sectors.len() {
            if self.lv.sectors[i].tag == tag { return i as i32; }
        }
        -1
    }
    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &li in &self.lv.sectors[sec].lines {
            if let Some(o) = self.get_next_sector(li, sec) {
                if self.lv.sectors[o].lightlevel < min { min = self.lv.sectors[o].lightlevel; }
            }
        }
        min
    }

    // ---------- line triggers ----------
    pub fn p_cross_special_line(&mut self, linenum: usize, side: i32, thing: MobjId) {
        let special = self.lv.lines[linenum].special;
        let isplayer = self.mobjs[thing].player.is_some();
        if !isplayer {
            match self.mobjs[thing].type_ {
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
                _ => {}
            }
            match special {
                39 | 97 | 125 | 126 | 4 | 10 | 88 => {}
                _ => return,
            }
        }
        let l = linenum;
        let clear = |g: &mut Game| g.lv.lines[l].special = 0;
        match special {
            2 => { self.ev_do_door(l, DoorType::Open); clear(self); }
            3 => { self.ev_do_door(l, DoorType::Close); clear(self); }
            4 => { self.ev_do_door(l, DoorType::Normal); clear(self); }
            5 => { self.ev_do_floor(l, FloorType::RaiseFloor); clear(self); }
            6 => { self.ev_do_ceiling(l, CeilingType::FastCrushAndRaise); clear(self); }
            8 => { self.ev_build_stairs(l, false); clear(self); }
            10 => { self.ev_do_plat(l, PlatType::DownWaitUpStay, 0); clear(self); }
            12 => { self.ev_light_turn_on(l, 0); clear(self); }
            13 => { self.ev_light_turn_on(l, 255); clear(self); }
            16 => { self.ev_do_door(l, DoorType::Close30ThenOpen); clear(self); }
            17 => { self.ev_start_light_strobing(l); clear(self); }
            19 => { self.ev_do_floor(l, FloorType::LowerFloor); clear(self); }
            22 => { self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0); clear(self); }
            25 => { self.ev_do_ceiling(l, CeilingType::CrushAndRaise); clear(self); }
            30 => { self.ev_do_floor(l, FloorType::RaiseToTexture); clear(self); }
            35 => { self.ev_light_turn_on(l, 35); clear(self); }
            36 => { self.ev_do_floor(l, FloorType::TurboLower); clear(self); }
            37 => { self.ev_do_floor(l, FloorType::LowerAndChange); clear(self); }
            38 => { self.ev_do_floor(l, FloorType::LowerFloorToLowest); clear(self); }
            39 => { self.ev_teleport(l, side, thing); clear(self); }
            40 => { self.ev_do_ceiling(l, CeilingType::RaiseToHighest); self.ev_do_floor(l, FloorType::LowerFloorToLowest); clear(self); }
            44 => { self.ev_do_ceiling(l, CeilingType::LowerAndCrush); clear(self); }
            52 => self.g_exit_level(),
            53 => { self.ev_do_plat(l, PlatType::PerpetualRaise, 0); clear(self); }
            54 => { self.ev_stop_plat(l); clear(self); }
            56 => { self.ev_do_floor(l, FloorType::RaiseFloorCrush); clear(self); }
            57 => { self.ev_ceiling_crush_stop(l); clear(self); }
            58 => { self.ev_do_floor(l, FloorType::RaiseFloor24); clear(self); }
            59 => { self.ev_do_floor(l, FloorType::RaiseFloor24AndChange); clear(self); }
            104 => { self.ev_turn_tag_lights_off(l); clear(self); }
            108 => { self.ev_do_door(l, DoorType::BlazeRaise); clear(self); }
            109 => { self.ev_do_door(l, DoorType::BlazeOpen); clear(self); }
            100 => { self.ev_build_stairs(l, true); clear(self); }
            110 => { self.ev_do_door(l, DoorType::BlazeClose); clear(self); }
            119 => { self.ev_do_floor(l, FloorType::RaiseFloorToNearest); clear(self); }
            121 => { self.ev_do_plat(l, PlatType::BlazeDWUS, 0); clear(self); }
            124 => self.g_secret_exit_level(),
            125 => { if !isplayer { self.ev_teleport(l, side, thing); clear(self); } }
            130 => { self.ev_do_floor(l, FloorType::RaiseFloorTurbo); clear(self); }
            141 => { self.ev_do_ceiling(l, CeilingType::SilentCrushAndRaise); clear(self); }
            72 => { self.ev_do_ceiling(l, CeilingType::LowerAndCrush); }
            73 => { self.ev_do_ceiling(l, CeilingType::CrushAndRaise); }
            74 => { self.ev_ceiling_crush_stop(l); }
            75 => { self.ev_do_door(l, DoorType::Close); }
            76 => { self.ev_do_door(l, DoorType::Close30ThenOpen); }
            77 => { self.ev_do_ceiling(l, CeilingType::FastCrushAndRaise); }
            79 => self.ev_light_turn_on(l, 35),
            80 => self.ev_light_turn_on(l, 0),
            81 => self.ev_light_turn_on(l, 255),
            82 => { self.ev_do_floor(l, FloorType::LowerFloorToLowest); }
            83 => { self.ev_do_floor(l, FloorType::LowerFloor); }
            84 => { self.ev_do_floor(l, FloorType::LowerAndChange); }
            86 => { self.ev_do_door(l, DoorType::Open); }
            87 => { self.ev_do_plat(l, PlatType::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(l, PlatType::DownWaitUpStay, 0); }
            89 => self.ev_stop_plat(l),
            90 => { self.ev_do_door(l, DoorType::Normal); }
            91 => { self.ev_do_floor(l, FloorType::RaiseFloor); }
            92 => { self.ev_do_floor(l, FloorType::RaiseFloor24); }
            93 => { self.ev_do_floor(l, FloorType::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(l, FloorType::RaiseFloorCrush); }
            95 => { self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(l, FloorType::RaiseToTexture); }
            97 => { self.ev_teleport(l, side, thing); }
            98 => { self.ev_do_floor(l, FloorType::TurboLower); }
            105 => { self.ev_do_door(l, DoorType::BlazeRaise); }
            106 => { self.ev_do_door(l, DoorType::BlazeOpen); }
            107 => { self.ev_do_door(l, DoorType::BlazeClose); }
            120 => { self.ev_do_plat(l, PlatType::BlazeDWUS, 0); }
            126 => { if !isplayer { self.ev_teleport(l, side, thing); } }
            128 => { self.ev_do_floor(l, FloorType::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(l, FloorType::RaiseFloorTurbo); }
            _ => {}
        }
    }

    pub fn p_shoot_special_line(&mut self, thing: MobjId, line: usize) {
        let special = self.lv.lines[line].special;
        if self.mobjs[thing].player.is_none() && special != 46 {
            return;
        }
        match special {
            24 => { self.ev_do_floor(line, FloorType::RaiseFloor); self.p_change_switch_texture(line, false); }
            46 => { self.ev_do_door(line, DoorType::Open); self.p_change_switch_texture(line, true); }
            47 => { self.ev_do_plat(line, PlatType::RaiseToNearestAndChange, 0); self.p_change_switch_texture(line, false); }
            _ => {}
        }
    }

    pub fn p_player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.lv.subsectors[self.mobjs[mo].subsector].sector;
        if self.mobjs[mo].z != self.lv.sectors[sec].floorheight {
            return;
        }
        match self.lv.sectors[sec].special {
            5 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && (self.leveltime & 0x1f) == 0 {
                    self.p_damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && (self.leveltime & 0x1f) == 0 {
                    self.p_damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if (self.leveltime & 0x1f) == 0 {
                        self.p_damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.lv.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if (self.leveltime & 0x1f) == 0 {
                    self.p_damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.g_exit_level();
                }
            }
            _ => {}
        }
    }

    pub fn p_update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 {
                self.g_exit_level();
            }
        }
        for a in self.anims.clone() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed) as usize + i) % a.numpics;
                if a.istexture {
                    if i < self.rd.texturetranslation.len() { self.rd.texturetranslation[i] = pic; }
                } else if i < self.rd.flattranslation.len() {
                    self.rd.flattranslation[i] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.lv.lines[li].special == 48 {
                let s = self.lv.lines[li].sidenum[0] as usize;
                self.lv.sides[s].textureoffset += FRACUNIT;
            }
        }
        for i in 0..MAXBUTTONS {
            if let Some(mut b) = self.buttonlist[i] {
                b.btimer -= 1;
                self.buttonlist[i] = Some(b);
                if b.btimer == 0 {
                    let s = self.lv.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.lv.sides[s].toptexture = b.btexture,
                        1 => self.lv.sides[s].midtexture = b.btexture,
                        _ => self.lv.sides[s].bottomtexture = b.btexture,
                    }
                    let sec = self.lv.lines[b.line].frontsector;
                    self.s_start_sound_sec(sec, SFX_SWTCHN);
                    self.buttonlist[i] = None;
                }
            }
        }
    }

    pub fn ev_do_donut(&mut self, line: usize) -> bool {
        let tag = self.lv.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let s1 = secnum as usize;
            if self.lv.sectors[s1].specialdata.is_some() { continue; }
            rtn = true;
            let Some(&l0) = self.lv.sectors[s1].lines.first() else { continue };
            let Some(s2) = self.get_next_sector(l0, s1) else { continue };
            for li in self.lines_of(s2) {
                let l = self.lv.lines[li];
                if l.backsector == Some(s1) { continue; }
                let Some(s3) = l.backsector else { continue };
                let f = FloorMove {
                    type_: FloorType::DonutRaise, crush: false, direction: 1, sector: s2, speed: FLOORSPEED / 2,
                    texture: self.lv.sectors[s3].floorpic, newspecial: 0, floordestheight: self.lv.sectors[s3].floorheight,
                };
                let t = self.add_thinker(Thinker::Floor(f));
                self.lv.sectors[s2].specialdata = Some(t);
                let f = FloorMove {
                    type_: FloorType::LowerFloor, crush: false, direction: -1, sector: s1, speed: FLOORSPEED / 2,
                    texture: 0, newspecial: 0, floordestheight: self.lv.sectors[s3].floorheight,
                };
                let t = self.add_thinker(Thinker::Floor(f));
                self.lv.sectors[s1].specialdata = Some(t);
                break;
            }
        }
        rtn
    }

    pub fn p_spawn_specials(&mut self) {
        self.levelTimer = false;
        if self.deathmatch != 0 {
            if crate::args::check_parm("-avg").is_some() {
                self.levelTimer = true;
                self.levelTimeCount = 20 * 60 * 35;
            }
            if let Some(t) = crate::args::parm_value("-timer") {
                self.levelTimer = true;
                self.levelTimeCount = t.parse::<i32>().unwrap_or(0) * 60 * 35;
            }
        }
        for i in 0..self.lv.sectors.len() {
            match self.lv.sectors[i].special {
                0 => {}
                1 => self.p_spawn_light_flash(i),
                2 => self.p_spawn_strobe_flash(i, FASTDARK, false),
                3 => self.p_spawn_strobe_flash(i, SLOWDARK, false),
                4 => {
                    self.p_spawn_strobe_flash(i, FASTDARK, false);
                    self.lv.sectors[i].special = 4;
                }
                8 => self.p_spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => self.p_spawn_door_close_in_30(i),
                12 => self.p_spawn_strobe_flash(i, SLOWDARK, true),
                13 => self.p_spawn_strobe_flash(i, FASTDARK, true),
                14 => self.p_spawn_door_raise_in_5_mins(i),
                17 => self.p_spawn_fire_flicker(i),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.lv.lines.len() {
            if self.lv.lines[i].special == 48 {
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        self.buttonlist = [None; MAXBUTTONS];
    }

    // ---------- switches ----------
    fn p_start_button(&mut self, line: usize, w: i32, texture: usize, time: i32) {
        for i in 0..MAXBUTTONS {
            if let Some(b) = self.buttonlist[i] {
                if b.btimer != 0 && b.line == line { return; }
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].is_none() {
                let sec = self.lv.lines[line].frontsector;
                let so = (self.lv.sectors[sec].soundorg_x, self.lv.sectors[sec].soundorg_y);
                self.buttonlist[i] = Some(Button { line, where_: w, btexture: texture, btimer: time, soundorg: Some(so) });
                return;
            }
        }
        eprintln!("P_StartButton: no button slots left!");
    }

    pub fn p_change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lv.lines[line].special = 0;
        }
        let s = self.lv.lines[line].sidenum[0] as usize;
        let side = self.lv.sides[s];
        let sound = if self.lv.lines[line].special == 11 { SFX_SWTCHX } else { SFX_SWTCHN };
        // vanilla bug: sound originates from buttonlist[0]'s origin
        let org = match self.buttonlist[0] {
            Some(b) => crate::sound::SoundOrg::Sector(self.lv.lines[b.line].frontsector),
            None => crate::sound::SoundOrg::None,
        };
        for i in 0..self.numswitches * 2 {
            let sw = self.switchlist[i];
            if sw == side.toptexture {
                self.s_start_sound_org(org, sound);
                self.lv.sides[s].toptexture = self.switchlist[i ^ 1];
                if use_again { self.p_start_button(line, 0, sw, BUTTONTIME); }
                return;
            } else if sw == side.midtexture {
                self.s_start_sound_org(org, sound);
                self.lv.sides[s].midtexture = self.switchlist[i ^ 1];
                if use_again { self.p_start_button(line, 1, sw, BUTTONTIME); }
                return;
            } else if sw == side.bottomtexture {
                self.s_start_sound_org(org, sound);
                self.lv.sides[s].bottomtexture = self.switchlist[i ^ 1];
                if use_again { self.p_start_button(line, 2, sw, BUTTONTIME); }
                return;
            }
        }
    }

    pub fn p_use_special_line(&mut self, thing: MobjId, line: usize, side: i32) -> bool {
        let special = self.lv.lines[line].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lv.lines[line].flags & ML_SECRET != 0 { return false; }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        let l = line;
        macro_rules! sw { ($cond:expr, $again:expr) => { if $cond { self.p_change_switch_texture(l, $again); } } }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(l, thing),
            7 => sw!(self.ev_build_stairs(l, false), false),
            9 => sw!(self.ev_do_donut(l), false),
            11 => { self.p_change_switch_texture(l, false); self.g_exit_level(); }
            14 => sw!(self.ev_do_plat(l, PlatType::RaiseAndChange, 32), false),
            15 => sw!(self.ev_do_plat(l, PlatType::RaiseAndChange, 24), false),
            18 => sw!(self.ev_do_floor(l, FloorType::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0), false),
            21 => sw!(self.ev_do_plat(l, PlatType::DownWaitUpStay, 0), false),
            23 => sw!(self.ev_do_floor(l, FloorType::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door(l, DoorType::Normal), false),
            41 => sw!(self.ev_do_ceiling(l, CeilingType::LowerToFloor), false),
            71 => sw!(self.ev_do_floor(l, FloorType::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(l, CeilingType::CrushAndRaise), false),
            50 => sw!(self.ev_do_door(l, DoorType::Close), false),
            51 => { self.p_change_switch_texture(l, false); self.g_secret_exit_level(); }
            55 => sw!(self.ev_do_floor(l, FloorType::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(l, FloorType::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(l, FloorType::LowerFloor), false),
            103 => sw!(self.ev_do_door(l, DoorType::Open), false),
            111 => sw!(self.ev_do_door(l, DoorType::BlazeRaise), false),
            112 => sw!(self.ev_do_door(l, DoorType::BlazeOpen), false),
            113 => sw!(self.ev_do_door(l, DoorType::BlazeClose), false),
            122 => sw!(self.ev_do_plat(l, PlatType::BlazeDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(l, true), false),
            131 => sw!(self.ev_do_floor(l, FloorType::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(l, DoorType::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(l, FloorType::RaiseFloor512), false),
            42 => sw!(self.ev_do_door(l, DoorType::Close), true),
            43 => sw!(self.ev_do_ceiling(l, CeilingType::LowerToFloor), true),
            45 => sw!(self.ev_do_floor(l, FloorType::LowerFloor), true),
            60 => sw!(self.ev_do_floor(l, FloorType::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door(l, DoorType::Open), true),
            62 => sw!(self.ev_do_plat(l, PlatType::DownWaitUpStay, 1), true),
            63 => sw!(self.ev_do_door(l, DoorType::Normal), true),
            64 => sw!(self.ev_do_floor(l, FloorType::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(l, PlatType::RaiseAndChange, 24), true),
            67 => sw!(self.ev_do_plat(l, PlatType::RaiseAndChange, 32), true),
            65 => sw!(self.ev_do_floor(l, FloorType::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0), true),
            69 => sw!(self.ev_do_floor(l, FloorType::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(l, FloorType::TurboLower), true),
            114 => sw!(self.ev_do_door(l, DoorType::BlazeRaise), true),
            115 => sw!(self.ev_do_door(l, DoorType::BlazeOpen), true),
            116 => sw!(self.ev_do_door(l, DoorType::BlazeClose), true),
            123 => sw!(self.ev_do_plat(l, PlatType::BlazeDWUS, 0), true),
            132 => sw!(self.ev_do_floor(l, FloorType::RaiseFloorTurbo), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(l, DoorType::BlazeOpen, thing), true),
            138 => { self.ev_light_turn_on(l, 255); self.p_change_switch_texture(l, true); }
            139 => { self.ev_light_turn_on(l, 35); self.p_change_switch_texture(l, true); }
            _ => {}
        }
        true
    }

    // ---------- plane movement ----------
    pub fn t_move_plane(&mut self, sector: usize, speed: Fixed, dest: Fixed, crush: bool, floor_or_ceiling: i32, direction: i32) -> MoveResult {
        if floor_or_ceiling == 0 {
            match direction {
                -1 => {
                    let fh = self.lv.sectors[sector].floorheight;
                    if fh.wrapping_sub(speed) < dest {
                        self.lv.sectors[sector].floorheight = dest;
                        if self.p_change_sector(sector, crush) {
                            self.lv.sectors[sector].floorheight = fh;
                            self.p_change_sector(sector, crush);
                        }
                        return MoveResult::PastDest;
                    } else {
                        self.lv.sectors[sector].floorheight = fh - speed;
                        if self.p_change_sector(sector, crush) {
                            self.lv.sectors[sector].floorheight = fh;
                            self.p_change_sector(sector, crush);
                            return MoveResult::Crushed;
                        }
                    }
                }
                1 => {
                    let fh = self.lv.sectors[sector].floorheight;
                    if fh.wrapping_add(speed) > dest {
                        self.lv.sectors[sector].floorheight = dest;
                        if self.p_change_sector(sector, crush) {
                            self.lv.sectors[sector].floorheight = fh;
                            self.p_change_sector(sector, crush);
                        }
                        return MoveResult::PastDest;
                    } else {
                        self.lv.sectors[sector].floorheight = fh + speed;
                        if self.p_change_sector(sector, crush) {
                            if crush { return MoveResult::Crushed; }
                            self.lv.sectors[sector].floorheight = fh;
                            self.p_change_sector(sector, crush);
                            return MoveResult::Crushed;
                        }
                    }
                }
                _ => {}
            }
        } else {
            match direction {
                -1 => {
                    let ch = self.lv.sectors[sector].ceilingheight;
                    if ch.wrapping_sub(speed) < dest {
                        self.lv.sectors[sector].ceilingheight = dest;
                        if self.p_change_sector(sector, crush) {
                            self.lv.sectors[sector].ceilingheight = ch;
                            self.p_change_sector(sector, crush);
                        }
                        return MoveResult::PastDest;
                    } else {
                        self.lv.sectors[sector].ceilingheight = ch - speed;
                        if self.p_change_sector(sector, crush) {
                            if crush { return MoveResult::Crushed; }
                            self.lv.sectors[sector].ceilingheight = ch;
                            self.p_change_sector(sector, crush);
                            return MoveResult::Crushed;
                        }
                    }
                }
                1 => {
                    let ch = self.lv.sectors[sector].ceilingheight;
                    if ch.wrapping_add(speed) > dest {
                        self.lv.sectors[sector].ceilingheight = dest;
                        if self.p_change_sector(sector, crush) {
                            self.lv.sectors[sector].ceilingheight = ch;
                            self.p_change_sector(sector, crush);
                        }
                        return MoveResult::PastDest;
                    } else {
                        self.lv.sectors[sector].ceilingheight = ch + speed;
                        self.p_change_sector(sector, crush);
                    }
                }
                _ => {}
            }
        }
        MoveResult::Ok
    }

    // ---------- doors ----------
    pub fn t_vertical_door(&mut self, ti: usize) {
        let Thinker::Door(mut d) = self.thinkers[ti] else { return };
        let sec = d.sector;
        let mut removed = false;
        match d.direction {
            0 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 {
                    match d.type_ {
                        DoorType::BlazeRaise => { d.direction = -1; self.s_start_sound_sec(sec, SFX_BDCLS); }
                        DoorType::Normal => { d.direction = -1; self.s_start_sound_sec(sec, SFX_DORCLS); }
                        DoorType::Close30ThenOpen => { d.direction = 1; self.s_start_sound_sec(sec, SFX_DOROPN); }
                        _ => {}
                    }
                }
            }
            2 => {
                d.topcountdown -= 1;
                if d.topcountdown == 0 && d.type_ == DoorType::RaiseIn5Mins {
                    d.direction = 1;
                    d.type_ = DoorType::Normal;
                    self.s_start_sound_sec(sec, SFX_DOROPN);
                }
            }
            -1 => {
                let fh = self.lv.sectors[sec].floorheight;
                let res = self.t_move_plane(sec, d.speed, fh, false, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DoorType::BlazeRaise | DoorType::BlazeClose => {
                            self.lv.sectors[sec].specialdata = None;
                            self.remove_thinker(ti);
                            removed = true;
                            self.s_start_sound_sec(sec, SFX_BDCLS);
                        }
                        DoorType::Normal | DoorType::Close => {
                            self.lv.sectors[sec].specialdata = None;
                            self.remove_thinker(ti);
                            removed = true;
                        }
                        DoorType::Close30ThenOpen => {
                            d.direction = 0;
                            d.topcountdown = 35 * 30;
                        }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match d.type_ {
                        DoorType::BlazeClose | DoorType::Close => {}
                        _ => {
                            d.direction = 1;
                            self.s_start_sound_sec(sec, SFX_DOROPN);
                        }
                    }
                }
            }
            1 => {
                let res = self.t_move_plane(sec, d.speed, d.topheight, false, 1, d.direction);
                if res == MoveResult::PastDest {
                    match d.type_ {
                        DoorType::BlazeRaise | DoorType::Normal => {
                            d.direction = 0;
                            d.topcountdown = d.topwait;
                        }
                        DoorType::Close30ThenOpen | DoorType::BlazeOpen | DoorType::Open => {
                            self.lv.sectors[sec].specialdata = None;
                            self.remove_thinker(ti);
                            removed = true;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if !removed {
            if let Thinker::Door(ref mut cur) = self.thinkers[ti] {
                // preserve external modifications of direction made during this tic (none expected)
                *cur = d;
            }
        }
    }

    pub fn ev_do_locked_door(&mut self, line: usize, type_: DoorType, thing: MobjId) -> bool {
        let Some(pn) = self.mobjs[thing].player else { return false };
        let special = self.lv.lines[line].special;
        let p = &self.players[pn];
        let fail = match special {
            99 | 133 => if !p.cards[IT_BLUECARD] && !p.cards[IT_BLUESKULL] { Some("PD_BLUEO") } else { None },
            134 | 135 => if !p.cards[IT_REDCARD] && !p.cards[IT_REDSKULL] { Some("PD_REDO") } else { None },
            136 | 137 => if !p.cards[IT_YELLOWCARD] && !p.cards[IT_YELLOWSKULL] { Some("PD_YELLOWO") } else { None },
            _ => None,
        };
        if let Some(m) = fail {
            self.players[pn].message = Some(self.s(m));
            self.s_start_sound(None, SFX_OOF);
            return false;
        }
        self.ev_do_door(line, type_)
    }

    pub fn ev_do_door(&mut self, line: usize, type_: DoorType) -> bool {
        let tag = self.lv.lines[line].tag;
        self.ev_do_door_tag(tag, type_)
    }

    pub fn ev_do_door_tag(&mut self, tag: i32, type_: DoorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let mut d = Door { type_, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 0 };
            let ti = self.add_thinker(Thinker::Removed);
            self.lv.sectors[sec].specialdata = Some(ti);
            let ch = self.lv.sectors[sec].ceilingheight;
            match type_ {
                DoorType::BlazeClose => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec) - 4 * FRACUNIT;
                    d.direction = -1;
                    d.speed = VDOORSPEED * 4;
                    self.s_start_sound_sec(sec, SFX_BDCLS);
                }
                DoorType::Close => {
                    d.topheight = self.find_lowest_ceiling_surrounding(sec) - 4 * FRACUNIT;
                    d.direction = -1;
                    self.s_start_sound_sec(sec, SFX_DORCLS);
                }
                DoorType::Close30ThenOpen => {
                    d.topheight = ch;
                    d.direction = -1;
                    self.s_start_sound_sec(sec, SFX_DORCLS);
                }
                DoorType::BlazeRaise | DoorType::BlazeOpen => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    d.speed = VDOORSPEED * 4;
                    if d.topheight != ch { self.s_start_sound_sec(sec, SFX_BDOPN); }
                }
                DoorType::Normal | DoorType::Open => {
                    d.direction = 1;
                    d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
                    if d.topheight != ch { self.s_start_sound_sec(sec, SFX_DOROPN); }
                }
                _ => {}
            }
            self.thinkers[ti] = Thinker::Door(d);
        }
        rtn
    }

    /// read/write the field that a vldoor_t's "direction" aliases in other mover structs
    fn alias_direction_get(&self, ti: usize) -> i32 {
        match self.thinkers[ti] {
            Thinker::Door(d) => d.direction,
            Thinker::Plat(p) => p.wait,
            Thinker::Ceiling(c) => c.speed,
            Thinker::Floor(f) => f.newspecial,
            _ => 0,
        }
    }
    fn alias_direction_set(&mut self, ti: usize, v: i32) {
        match self.thinkers[ti] {
            Thinker::Door(ref mut d) => d.direction = v,
            Thinker::Plat(ref mut p) => p.wait = v,
            Thinker::Ceiling(ref mut c) => c.speed = v,
            Thinker::Floor(ref mut f) => f.newspecial = v,
            _ => {}
        }
    }

    pub fn ev_vertical_door(&mut self, line: usize, thing: MobjId) {
        let special = self.lv.lines[line].special;
        let player = self.mobjs[thing].player;
        let lock = match special {
            26 | 32 => Some((IT_BLUECARD, IT_BLUESKULL, "PD_BLUEK")),
            27 | 34 => Some((IT_YELLOWCARD, IT_YELLOWSKULL, "PD_YELLOWK")),
            28 | 33 => Some((IT_REDCARD, IT_REDSKULL, "PD_REDK")),
            _ => None,
        };
        if let Some((c1, c2, msg)) = lock {
            let Some(pn) = player else { return };
            if !self.players[pn].cards[c1] && !self.players[pn].cards[c2] {
                self.players[pn].message = Some(self.s(msg));
                self.s_start_sound(None, SFX_OOF);
                return;
            }
        }
        let s1 = self.lv.lines[line].sidenum[1];
        if s1 < 0 { return; }
        let sec = self.lv.sides[s1 as usize].sector;
        if let Some(ti) = self.lv.sectors[sec].specialdata {
            match special {
                1 | 26 | 27 | 28 | 117 => {
                    if self.alias_direction_get(ti) == -1 {
                        self.alias_direction_set(ti, 1);
                    } else {
                        if player.is_none() { return; }
                        self.alias_direction_set(ti, -1);
                    }
                    return;
                }
                _ => {}
            }
        }
        match special {
            117 | 118 => self.s_start_sound_sec(sec, SFX_BDOPN),
            _ => self.s_start_sound_sec(sec, SFX_DOROPN),
        }
        let mut d = Door { type_: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 1, topwait: VDOORWAIT, topcountdown: 0 };
        match special {
            1 | 26 | 27 | 28 => d.type_ = DoorType::Normal,
            31 | 32 | 33 | 34 => { d.type_ = DoorType::Open; self.lv.lines[line].special = 0; }
            117 => { d.type_ = DoorType::BlazeRaise; d.speed = VDOORSPEED * 4; }
            118 => { d.type_ = DoorType::BlazeOpen; self.lv.lines[line].special = 0; d.speed = VDOORSPEED * 4; }
            _ => {}
        }
        d.topheight = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let ti = self.add_thinker(Thinker::Door(d));
        self.lv.sectors[sec].specialdata = Some(ti);
    }

    pub fn p_spawn_door_close_in_30(&mut self, sec: usize) {
        let d = Door { type_: DoorType::Normal, sector: sec, topheight: 0, speed: VDOORSPEED, direction: 0, topwait: VDOORWAIT, topcountdown: 30 * 35 };
        let ti = self.add_thinker(Thinker::Door(d));
        self.lv.sectors[sec].specialdata = Some(ti);
        self.lv.sectors[sec].special = 0;
    }

    pub fn p_spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let top = self.find_lowest_ceiling_surrounding(sec).wrapping_sub(4 * FRACUNIT);
        let d = Door { type_: DoorType::RaiseIn5Mins, sector: sec, topheight: top, speed: VDOORSPEED, direction: 2, topwait: VDOORWAIT, topcountdown: 5 * 60 * 35 };
        let ti = self.add_thinker(Thinker::Door(d));
        self.lv.sectors[sec].specialdata = Some(ti);
        self.lv.sectors[sec].special = 0;
    }

    // ---------- floors ----------
    pub fn t_move_floor(&mut self, ti: usize) {
        let Thinker::Floor(f) = self.thinkers[ti] else { return };
        let sec = f.sector;
        let res = self.t_move_plane(sec, f.speed, f.floordestheight, f.crush, 0, f.direction);
        if self.leveltime & 7 == 0 {
            self.s_start_sound_sec(sec, SFX_STNMOV);
        }
        if res == MoveResult::PastDest {
            self.lv.sectors[sec].specialdata = None;
            if f.direction == 1 {
                if f.type_ == FloorType::DonutRaise {
                    self.lv.sectors[sec].special = f.newspecial;
                    self.lv.sectors[sec].floorpic = f.texture;
                }
            } else if f.direction == -1 && f.type_ == FloorType::LowerAndChange {
                self.lv.sectors[sec].special = f.newspecial;
                self.lv.sectors[sec].floorpic = f.texture;
            }
            self.remove_thinker(ti);
            self.s_start_sound_sec(sec, SFX_PSTOP);
        }
    }

    pub fn ev_do_floor(&mut self, line: usize, ft: FloorType) -> bool {
        let tag = self.lv.lines[line].tag;
        self.ev_do_floor_impl(Some(line), tag, ft)
    }
    pub fn ev_do_floor_tag(&mut self, tag: i32, ft: FloorType) -> bool {
        self.ev_do_floor_impl(None, tag, ft)
    }

    fn ev_do_floor_impl(&mut self, line: Option<usize>, tag: i32, ft: FloorType) -> bool {
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let ti = self.add_thinker(Thinker::Removed);
            self.lv.sectors[sec].specialdata = Some(ti);
            let mut f = FloorMove { type_: ft, crush: false, sector: sec, direction: 0, newspecial: 0, texture: 0, floordestheight: 0, speed: FLOORSPEED };
            let s = self.lv.sectors[sec].clone();
            match ft {
                FloorType::LowerFloor => {
                    f.direction = -1;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                }
                FloorType::LowerFloorToLowest => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                }
                FloorType::TurboLower => {
                    f.direction = -1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_highest_floor_surrounding(sec);
                    if f.floordestheight != s.floorheight { f.floordestheight += 8 * FRACUNIT; }
                }
                FloorType::RaiseFloorCrush | FloorType::RaiseFloor => {
                    if ft == FloorType::RaiseFloorCrush { f.crush = true; }
                    f.direction = 1;
                    f.floordestheight = self.find_lowest_ceiling_surrounding(sec);
                    if f.floordestheight > s.ceilingheight { f.floordestheight = s.ceilingheight; }
                    if ft == FloorType::RaiseFloorCrush { f.floordestheight -= 8 * FRACUNIT; }
                }
                FloorType::RaiseFloorTurbo => {
                    f.direction = 1;
                    f.speed = FLOORSPEED * 4;
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                FloorType::RaiseFloorToNearest => {
                    f.direction = 1;
                    f.floordestheight = self.find_next_highest_floor(sec, s.floorheight);
                }
                FloorType::RaiseFloor24 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight + 24 * FRACUNIT;
                }
                FloorType::RaiseFloor512 => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight + 512 * FRACUNIT;
                }
                FloorType::RaiseFloor24AndChange => {
                    f.direction = 1;
                    f.floordestheight = s.floorheight + 24 * FRACUNIT;
                    if let Some(l) = line {
                        let fs = self.lv.lines[l].frontsector;
                        self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                        self.lv.sectors[sec].special = self.lv.sectors[fs].special;
                    }
                }
                FloorType::RaiseToTexture => {
                    let mut minsize = i32::MAX;
                    f.direction = 1;
                    for &li in &s.lines {
                        let l = self.lv.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            for sd in 0..2 {
                                let side = self.lv.sides[l.sidenum[sd] as usize];
                                let h = self.rd.textures.get(side.bottomtexture).map(|t| t.height << FRACBITS).unwrap_or(0);
                                if h < minsize { minsize = h; }
                            }
                        }
                    }
                    f.floordestheight = s.floorheight.wrapping_add(minsize);
                }
                FloorType::LowerAndChange => {
                    f.direction = -1;
                    f.floordestheight = self.find_lowest_floor_surrounding(sec);
                    f.texture = s.floorpic;
                    // vanilla quirk: `sec` is reassigned inside the loop, so the loop bound
                    // becomes the linecount of the last examined neighbouring sector.
                    let mut bound = s.lines.len();
                    let mut i = 0;
                    while i < bound && i < s.lines.len() {
                        let li = s.lines[i];
                        i += 1;
                        let l = self.lv.lines[li];
                        if l.flags & ML_TWOSIDED != 0 {
                            let other = if self.lv.sides[l.sidenum[0] as usize].sector == sec {
                                self.lv.sides[l.sidenum[1] as usize].sector
                            } else {
                                self.lv.sides[l.sidenum[0] as usize].sector
                            };
                            bound = self.lv.sectors[other].lines.len();
                            if self.lv.sectors[other].floorheight == f.floordestheight {
                                f.texture = self.lv.sectors[other].floorpic;
                                f.newspecial = self.lv.sectors[other].special;
                                break;
                            }
                        }
                    }
                }
                _ => {}
            }
            self.thinkers[ti] = Thinker::Floor(f);
        }
        rtn
    }

    pub fn ev_build_stairs(&mut self, line: usize, turbo: bool) -> bool {
        let tag = self.lv.lines[line].tag;
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let mut sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let (speed, stairsize) = if turbo { (FLOORSPEED * 4, 16 * FRACUNIT) } else { (FLOORSPEED / 4, 8 * FRACUNIT) };
            let mut height = self.lv.sectors[sec].floorheight + stairsize;
            let f = FloorMove { type_: FloorType::RaiseFloor, crush: false, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
            let ti = self.add_thinker(Thinker::Floor(f));
            self.lv.sectors[sec].specialdata = Some(ti);
            let texture = self.lv.sectors[sec].floorpic;
            loop {
                let mut ok = false;
                for li in self.lines_of(sec) {
                    let l = self.lv.lines[li];
                    if l.flags & ML_TWOSIDED == 0 { continue; }
                    if l.frontsector != secnum as usize { continue; }
                    let Some(tsec) = l.backsector else { continue };
                    if self.lv.sectors[tsec].floorpic != texture { continue; }
                    height += stairsize;
                    if self.lv.sectors[tsec].specialdata.is_some() { continue; }
                    sec = tsec;
                    secnum = tsec as i32;
                    let f = FloorMove { type_: FloorType::RaiseFloor, crush: false, sector: sec, direction: 1, newspecial: 0, texture: 0, floordestheight: height, speed };
                    let ti = self.add_thinker(Thinker::Floor(f));
                    self.lv.sectors[sec].specialdata = Some(ti);
                    ok = true;
                    break;
                }
                if !ok { break; }
            }
        }
        rtn
    }

    // ---------- ceilings ----------
    pub fn t_move_ceiling(&mut self, ti: usize) {
        let Thinker::Ceiling(mut c) = self.thinkers[ti] else { return };
        let sec = c.sector;
        let mut removed = false;
        match c.direction {
            1 => {
                let res = self.t_move_plane(sec, c.speed, c.topheight, false, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != CeilingType::SilentCrushAndRaise {
                    self.s_start_sound_sec(sec, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CeilingType::RaiseToHighest => { removed = self.p_remove_active_ceiling(ti); }
                        CeilingType::SilentCrushAndRaise => { self.s_start_sound_sec(sec, SFX_PSTOP); c.direction = -1; }
                        CeilingType::FastCrushAndRaise | CeilingType::CrushAndRaise => c.direction = -1,
                        _ => {}
                    }
                }
            }
            -1 => {
                let res = self.t_move_plane(sec, c.speed, c.bottomheight, c.crush, 1, c.direction);
                if self.leveltime & 7 == 0 && c.type_ != CeilingType::SilentCrushAndRaise {
                    self.s_start_sound_sec(sec, SFX_STNMOV);
                }
                if res == MoveResult::PastDest {
                    match c.type_ {
                        CeilingType::SilentCrushAndRaise => { self.s_start_sound_sec(sec, SFX_PSTOP); c.speed = CEILSPEED; c.direction = 1; }
                        CeilingType::CrushAndRaise => { c.speed = CEILSPEED; c.direction = 1; }
                        CeilingType::FastCrushAndRaise => c.direction = 1,
                        CeilingType::LowerAndCrush | CeilingType::LowerToFloor => { removed = self.p_remove_active_ceiling(ti); }
                        _ => {}
                    }
                } else if res == MoveResult::Crushed {
                    match c.type_ {
                        CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush => c.speed = CEILSPEED / 8,
                        _ => {}
                    }
                }
            }
            _ => {}
        }
        if !removed {
            if let Thinker::Ceiling(ref mut cur) = self.thinkers[ti] {
                *cur = c;
            }
        }
    }

    fn p_remove_active_ceiling(&mut self, ti: usize) -> bool {
        for i in 0..MAXCEILINGS {
            if self.activeceilings[i] == Some(ti) {
                if let Thinker::Ceiling(c) = self.thinkers[ti] {
                    self.lv.sectors[c.sector].specialdata = None;
                }
                self.remove_thinker(ti);
                self.activeceilings[i] = None;
                return true;
            }
        }
        false
    }

    pub fn ev_do_ceiling(&mut self, line: usize, type_: CeilingType) -> bool {
        let tag = self.lv.lines[line].tag;
        match type_ {
            CeilingType::FastCrushAndRaise | CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise => {
                for i in 0..MAXCEILINGS {
                    if let Some(ti) = self.activeceilings[i] {
                        if let Thinker::Ceiling(ref mut c) = self.thinkers[ti] {
                            if c.tag == tag && c.direction == 0 {
                                c.direction = c.olddirection;
                                c.active = true;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let s = &self.lv.sectors[sec];
            let mut c = Ceiling { type_, sector: sec, bottomheight: 0, topheight: 0, speed: 0, crush: false, direction: 0, tag: s.tag, olddirection: 0, active: true };
            match type_ {
                CeilingType::FastCrushAndRaise => {
                    c.crush = true;
                    c.topheight = s.ceilingheight;
                    c.bottomheight = s.floorheight + 8 * FRACUNIT;
                    c.direction = -1;
                    c.speed = CEILSPEED * 2;
                }
                CeilingType::SilentCrushAndRaise | CeilingType::CrushAndRaise | CeilingType::LowerAndCrush | CeilingType::LowerToFloor => {
                    if type_ == CeilingType::SilentCrushAndRaise || type_ == CeilingType::CrushAndRaise {
                        c.crush = true;
                        c.topheight = s.ceilingheight;
                    }
                    c.bottomheight = s.floorheight;
                    if type_ != CeilingType::LowerToFloor { c.bottomheight += 8 * FRACUNIT; }
                    c.direction = -1;
                    c.speed = CEILSPEED;
                }
                CeilingType::RaiseToHighest => {
                    c.topheight = self.find_highest_ceiling_surrounding(sec);
                    c.direction = 1;
                    c.speed = CEILSPEED;
                }
            }
            let ti = self.add_thinker(Thinker::Ceiling(c));
            self.lv.sectors[sec].specialdata = Some(ti);
            for i in 0..MAXCEILINGS {
                if self.activeceilings[i].is_none() {
                    self.activeceilings[i] = Some(ti);
                    break;
                }
            }
        }
        rtn
    }

    pub fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.lv.lines[line].tag;
        let mut rtn = false;
        for i in 0..MAXCEILINGS {
            if let Some(ti) = self.activeceilings[i] {
                if let Thinker::Ceiling(ref mut c) = self.thinkers[ti] {
                    if c.tag == tag && c.direction != 0 {
                        c.olddirection = c.direction;
                        c.active = false;
                        c.direction = 0;
                        rtn = true;
                    }
                }
            }
        }
        rtn
    }

    // ---------- plats ----------
    pub fn t_plat_raise(&mut self, ti: usize) {
        let Thinker::Plat(mut p) = self.thinkers[ti] else { return };
        let sec = p.sector;
        let mut removed = false;
        match p.status {
            PlatStatus::Up => {
                let res = self.t_move_plane(sec, p.speed, p.high, p.crush, 0, 1);
                if (p.type_ == PlatType::RaiseAndChange || p.type_ == PlatType::RaiseToNearestAndChange) && self.leveltime & 7 == 0 {
                    self.s_start_sound_sec(sec, SFX_STNMOV);
                }
                if res == MoveResult::Crushed && !p.crush {
                    p.count = p.wait;
                    p.status = PlatStatus::Down;
                    self.s_start_sound_sec(sec, SFX_PSTART);
                } else if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PlatStatus::Waiting;
                    self.s_start_sound_sec(sec, SFX_PSTOP);
                    match p.type_ {
                        PlatType::BlazeDWUS | PlatType::DownWaitUpStay | PlatType::RaiseAndChange | PlatType::RaiseToNearestAndChange => {
                            removed = self.p_remove_active_plat(ti);
                        }
                        _ => {}
                    }
                }
            }
            PlatStatus::Down => {
                let res = self.t_move_plane(sec, p.speed, p.low, false, 0, -1);
                if res == MoveResult::PastDest {
                    p.count = p.wait;
                    p.status = PlatStatus::Waiting;
                    self.s_start_sound_sec(sec, SFX_PSTOP);
                }
            }
            PlatStatus::Waiting => {
                p.count -= 1;
                if p.count == 0 {
                    if self.lv.sectors[sec].floorheight == p.low { p.status = PlatStatus::Up; } else { p.status = PlatStatus::Down; }
                    self.s_start_sound_sec(sec, SFX_PSTART);
                }
            }
            PlatStatus::InStasis => {}
        }
        if !removed {
            if let Thinker::Plat(ref mut cur) = self.thinkers[ti] {
                *cur = p;
            }
        }
    }

    fn p_remove_active_plat(&mut self, ti: usize) -> bool {
        for i in 0..MAXPLATS {
            if self.activeplats[i] == Some(ti) {
                if let Thinker::Plat(p) = self.thinkers[ti] {
                    self.lv.sectors[p.sector].specialdata = None;
                }
                self.remove_thinker(ti);
                self.activeplats[i] = None;
                return true;
            }
        }
        eprintln!("P_RemoveActivePlat: can't find plat!");
        false
    }

    pub fn ev_do_plat(&mut self, line: usize, type_: PlatType, amount: i32) -> bool {
        let tag = self.lv.lines[line].tag;
        if type_ == PlatType::PerpetualRaise {
            for i in 0..MAXPLATS {
                if let Some(ti) = self.activeplats[i] {
                    if let Thinker::Plat(ref mut p) = self.thinkers[ti] {
                        if p.tag == tag && p.status == PlatStatus::InStasis {
                            p.status = p.oldstatus;
                            p.active = true;
                        }
                    }
                }
            }
        }
        let mut secnum = -1;
        let mut rtn = false;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            rtn = true;
            let ti = self.add_thinker(Thinker::Removed);
            self.lv.sectors[sec].specialdata = Some(ti);
            let mut p = Plat { sector: sec, speed: 0, low: 0, high: 0, wait: 0, count: 0, status: PlatStatus::Up, oldstatus: PlatStatus::Up, crush: false, tag, type_, active: true };
            let fh = self.lv.sectors[sec].floorheight;
            match type_ {
                PlatType::RaiseToNearestAndChange => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lv.sides[self.lv.lines[line].sidenum[0] as usize].sector;
                    self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                    p.high = self.find_next_highest_floor(sec, fh);
                    p.wait = 0;
                    p.status = PlatStatus::Up;
                    self.lv.sectors[sec].special = 0;
                    self.s_start_sound_sec(sec, SFX_STNMOV);
                }
                PlatType::RaiseAndChange => {
                    p.speed = PLATSPEED / 2;
                    let fs = self.lv.sides[self.lv.lines[line].sidenum[0] as usize].sector;
                    self.lv.sectors[sec].floorpic = self.lv.sectors[fs].floorpic;
                    p.high = fh + amount * FRACUNIT;
                    p.wait = 0;
                    p.status = PlatStatus::Up;
                    self.s_start_sound_sec(sec, SFX_STNMOV);
                }
                PlatType::DownWaitUpStay | PlatType::BlazeDWUS => {
                    p.speed = if type_ == PlatType::BlazeDWUS { PLATSPEED * 8 } else { PLATSPEED * 4 };
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = fh;
                    p.wait = 35 * PLATWAIT;
                    p.status = PlatStatus::Down;
                    self.s_start_sound_sec(sec, SFX_PSTART);
                }
                PlatType::PerpetualRaise => {
                    p.speed = PLATSPEED;
                    p.low = self.find_lowest_floor_surrounding(sec);
                    if p.low > fh { p.low = fh; }
                    p.high = self.find_highest_floor_surrounding(sec);
                    if p.high < fh { p.high = fh; }
                    p.wait = 35 * PLATWAIT;
                    p.status = if self.p_random() & 1 != 0 { PlatStatus::Down } else { PlatStatus::Up };
                    self.s_start_sound_sec(sec, SFX_PSTART);
                }
            }
            self.thinkers[ti] = Thinker::Plat(p);
            let mut added = false;
            for i in 0..MAXPLATS {
                if self.activeplats[i].is_none() {
                    self.activeplats[i] = Some(ti);
                    added = true;
                    break;
                }
            }
            if !added { eprintln!("P_AddActivePlat: no more plats!"); }
        }
        rtn
    }

    pub fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.lv.lines[line].tag;
        for i in 0..MAXPLATS {
            if let Some(ti) = self.activeplats[i] {
                if let Thinker::Plat(ref mut p) = self.thinkers[ti] {
                    if p.status != PlatStatus::InStasis && p.tag == tag {
                        p.oldstatus = p.status;
                        p.status = PlatStatus::InStasis;
                        p.active = false;
                    }
                }
            }
        }
    }

    // ---------- lights ----------
    pub fn t_fire_flicker(&mut self, ti: usize) {
        let Thinker::Fire(mut f) = self.thinkers[ti] else { return };
        f.count -= 1;
        if f.count == 0 {
            let amount = (self.p_random() & 3) * 16;
            let s = &mut self.lv.sectors[f.sector];
            if s.lightlevel - amount < f.minlight { s.lightlevel = f.minlight; } else { s.lightlevel = f.maxlight - amount; }
            f.count = 4;
        }
        self.thinkers[ti] = Thinker::Fire(f);
    }
    pub fn p_spawn_fire_flicker(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let ll = self.lv.sectors[sec].lightlevel;
        let f = FireFlicker { sector: sec, maxlight: ll, minlight: self.find_min_surrounding_light(sec, ll) + 16, count: 4 };
        self.add_thinker(Thinker::Fire(f));
    }
    pub fn t_light_flash(&mut self, ti: usize) {
        let Thinker::Flash(mut f) = self.thinkers[ti] else { return };
        f.count -= 1;
        if f.count == 0 {
            if self.lv.sectors[f.sector].lightlevel == f.maxlight {
                self.lv.sectors[f.sector].lightlevel = f.minlight;
                f.count = (self.p_random() & f.mintime) + 1;
            } else {
                self.lv.sectors[f.sector].lightlevel = f.maxlight;
                f.count = (self.p_random() & f.maxtime) + 1;
            }
        }
        self.thinkers[ti] = Thinker::Flash(f);
    }
    pub fn p_spawn_light_flash(&mut self, sec: usize) {
        self.lv.sectors[sec].special = 0;
        let ll = self.lv.sectors[sec].lightlevel;
        let minl = self.find_min_surrounding_light(sec, ll);
        let ti = self.add_thinker(Thinker::Removed);
        let count = (self.p_random() & 64) + 1;
        self.thinkers[ti] = Thinker::Flash(LightFlash { sector: sec, maxlight: ll, minlight: minl, maxtime: 64, mintime: 7, count });
    }
    pub fn t_strobe_flash(&mut self, ti: usize) {
        let Thinker::Strobe(mut f) = self.thinkers[ti] else { return };
        f.count -= 1;
        if f.count == 0 {
            if self.lv.sectors[f.sector].lightlevel == f.minlight {
                self.lv.sectors[f.sector].lightlevel = f.maxlight;
                f.count = f.brighttime;
            } else {
                self.lv.sectors[f.sector].lightlevel = f.minlight;
                f.count = f.darktime;
            }
        }
        self.thinkers[ti] = Thinker::Strobe(f);
    }
    pub fn p_spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let ti = self.add_thinker(Thinker::Removed);
        let ll = self.lv.sectors[sec].lightlevel;
        let mut minl = self.find_min_surrounding_light(sec, ll);
        if minl == ll { minl = 0; }
        self.lv.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.thinkers[ti] = Thinker::Strobe(Strobe { sector: sec, darktime: fast_or_slow, brighttime: STROBEBRIGHT, maxlight: ll, minlight: minl, count });
    }
    pub fn ev_start_light_strobing(&mut self, line: usize) {
        let tag = self.lv.lines[line].tag;
        let mut secnum = -1;
        loop {
            secnum = self.find_sector_from_tag(tag, secnum);
            if secnum < 0 { break; }
            let sec = secnum as usize;
            if self.lv.sectors[sec].specialdata.is_some() { continue; }
            self.p_spawn_strobe_flash(sec, SLOWDARK, false);
        }
    }
    pub fn ev_turn_tag_lights_off(&mut self, line: usize) {
        let tag = self.lv.lines[line].tag;
        for j in 0..self.lv.sectors.len() {
            if self.lv.sectors[j].tag == tag {
                let mut min = self.lv.sectors[j].lightlevel;
                for &li in &self.lv.sectors[j].lines {
                    if let Some(t) = self.get_next_sector(li, j) {
                        if self.lv.sectors[t].lightlevel < min { min = self.lv.sectors[t].lightlevel; }
                    }
                }
                self.lv.sectors[j].lightlevel = min;
            }
        }
    }
    pub fn ev_light_turn_on(&mut self, line: usize, mut bright: i32) {
        let tag = self.lv.lines[line].tag;
        for i in 0..self.lv.sectors.len() {
            if self.lv.sectors[i].tag == tag {
                if bright == 0 {
                    for &li in &self.lv.sectors[i].lines {
                        if let Some(t) = self.get_next_sector(li, i) {
                            if self.lv.sectors[t].lightlevel > bright { bright = self.lv.sectors[t].lightlevel; }
                        }
                    }
                }
                self.lv.sectors[i].lightlevel = bright;
            }
        }
    }
    pub fn t_glow(&mut self, ti: usize) {
        let Thinker::Glow(mut g) = self.thinkers[ti] else { return };
        let s = &mut self.lv.sectors[g.sector];
        match g.direction {
            -1 => {
                s.lightlevel -= GLOWSPEED;
                if s.lightlevel <= g.minlight { s.lightlevel += GLOWSPEED; g.direction = 1; }
            }
            1 => {
                s.lightlevel += GLOWSPEED;
                if s.lightlevel >= g.maxlight { s.lightlevel -= GLOWSPEED; g.direction = -1; }
            }
            _ => {}
        }
        self.thinkers[ti] = Thinker::Glow(g);
    }
    pub fn p_spawn_glowing_light(&mut self, sec: usize) {
        let ll = self.lv.sectors[sec].lightlevel;
        let g = Glow { sector: sec, minlight: self.find_min_surrounding_light(sec, ll), maxlight: ll, direction: -1 };
        self.add_thinker(Thinker::Glow(g));
        self.lv.sectors[sec].special = 0;
    }

    // ---------- teleport ----------
    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.lv.lines[line].tag;
        for i in 0..self.lv.sectors.len() {
            if self.lv.sectors[i].tag != tag { continue; }
            for k in 0..self.thinkers.len() {
                let Thinker::Mobj(m) = self.thinkers[k] else { continue };
                if self.mobjs[m].type_ != MT_TELEPORTMAN { continue; }
                if self.lv.subsectors[self.mobjs[m].subsector].sector != i { continue; }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my, ma) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
                if !self.p_teleport_move(thing, mx, my) { return false; }
                self.mobjs[thing].z = self.mobjs[thing].floorz;
                if let Some(pn) = self.mobjs[thing].player {
                    self.players[pn].viewz = self.mobjs[thing].z + self.players[pn].viewheight;
                }
                let fog = self.p_spawn_mobj(oldx, oldy, oldz, MT_TFOG);
                self.s_start_sound(Some(fog), SFX_TELEPT);
                let an = (ma >> ANGLETOFINESHIFT) as usize;
                let tz = self.mobjs[thing].z;
                let fog = self.p_spawn_mobj(mx + 20 * finecosine(an), my + 20 * finesine(an), tz, MT_TFOG);
                self.s_start_sound(Some(fog), SFX_TELEPT);
                if self.mobjs[thing].player.is_some() {
                    self.mobjs[thing].reactiontime = 18;
                }
                let t = &mut self.mobjs[thing];
                t.angle = ma;
                t.momx = 0; t.momy = 0; t.momz = 0;
                return true;
            }
        }
        false
    }
}
