//! Line and sector specials, switches, teleports, animations (p_spec, p_switch, p_telept).

use super::*;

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

pub const BUTTONTIME: i32 = 35;

impl Game {
    /// P_InitPicAnims
    pub fn init_picanims(&mut self) {
        self.anims.clear();
        for &(istexture, endname, startname, speed) in ANIMDEFS {
            let (picnum, basepic) = if istexture {
                if self.texnames.check_texture_num(startname) == -1 {
                    continue;
                }
                (self.texnames.texture_num(endname), self.texnames.texture_num(startname))
            } else {
                let s = self.texnames.flat_num(startname);
                if s == -1 {
                    continue;
                }
                (self.texnames.flat_num(endname), s)
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                continue;
            }
            self.anims.push(Anim { istexture, picnum, basepic, numpics, speed });
        }
    }

    /// P_InitSwitchList
    pub fn init_switchlist(&mut self) {
        let episode = match self.gamemode {
            GameMode::Shareware => 1,
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
        };
        self.switchlist.clear();
        for &(a, b, ep) in SWITCHES {
            if ep <= episode {
                let (ta, tb) = (self.texnames.check_texture_num(a), self.texnames.check_texture_num(b));
                if ta >= 0 && tb >= 0 {
                    self.switchlist.push(ta);
                    self.switchlist.push(tb);
                }
            }
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for b in &self.buttonlist {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        let fs = self.level.lines[line].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = Button { line, where_, btexture: texture, btimer: time, soundorg: fs };
                return;
            }
        }
    }

    /// P_ChangeSwitchTexture
    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.lines[line].special = 0;
        }
        let s0 = self.level.lines[line].sidenum[0].max(0) as usize;
        let side = self.level.sides[s0];
        let sound = if self.level.lines[line].special == 11 { SFX_SWTCHX } else { SFX_SWTCHN };
        // the original makes the sound at the origin of the first button of the list
        let org = match self.buttonlist[0].soundorg {
            Some(s) => SoundOrigin::Sector(s),
            None => SoundOrigin::None,
        };
        for i in 0..self.switchlist.len() {
            let other = self.switchlist[i ^ 1];
            let sw = self.switchlist[i];
            let w = if sw == side.toptexture {
                self.level.sides[s0].toptexture = other;
                0
            } else if sw == side.midtexture {
                self.level.sides[s0].midtexture = other;
                1
            } else if sw == side.bottomtexture {
                self.level.sides[s0].bottomtexture = other;
                2
            } else {
                continue;
            };
            self.start_sound(org, sound);
            if use_again {
                self.start_button(line, w, sw, BUTTONTIME);
            }
            return;
        }
    }

    /// P_FindSectorFromLineTag
    pub fn find_sector_from_tag(&self, tag: i32, start: i32) -> i32 {
        for i in (start + 1) as usize..self.level.sectors.len() {
            if self.level.sectors[i].tag == tag {
                return i as i32;
            }
        }
        -1
    }

    /// getNextSector
    pub fn next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[line];
        if l.flags & ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == Some(sec) {
            return l.backsector;
        }
        l.frontsector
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

    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut min: Option<Fixed> = None;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                let h = self.level.sectors[o].floorheight;
                if h > currentheight {
                    min = Some(min.map_or(h, |m: Fixed| m.min(h)));
                }
            }
        }
        min.unwrap_or(currentheight)
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                height = height.min(self.level.sectors[o].ceilingheight);
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                height = height.max(self.level.sectors[o].ceilingheight);
            }
        }
        height
    }

    pub fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &l in &self.level.sectors[sec].lines {
            if let Some(o) = self.next_sector(l, sec) {
                min = min.min(self.level.sectors[o].lightlevel);
            }
        }
        min
    }

    /// P_CrossSpecialLine
    pub fn cross_special_line(&mut self, l: usize, side: i32, thing: MobjId) {
        let special = self.level.lines[l].special;
        let t = self.mo(thing);
        if t.player.is_none() {
            match t.kind {
                MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT => return,
                _ => {}
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let is_player = t.player.is_some();
        use DoorType as D;
        use FloorType as F;
        let mut once = true;
        match special {
            2 => {
                self.ev_do_door(l, D::Open);
            }
            3 => {
                self.ev_do_door(l, D::Close);
            }
            4 => {
                self.ev_do_door(l, D::Normal);
            }
            5 => {
                self.ev_do_floor(l, F::RaiseFloor);
            }
            6 => {
                self.ev_do_ceiling(l, CeilingType::FastCrushAndRaise);
            }
            8 => {
                self.ev_build_stairs(l, false);
            }
            10 => {
                self.ev_do_plat(l, PlatType::DownWaitUpStay, 0);
            }
            12 => self.ev_light_turn_on(l, 0),
            13 => self.ev_light_turn_on(l, 255),
            16 => {
                self.ev_do_door(l, D::Close30ThenOpen);
            }
            17 => self.ev_start_light_strobing(l),
            19 => {
                self.ev_do_floor(l, F::LowerFloor);
            }
            22 => {
                self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0);
            }
            25 => {
                self.ev_do_ceiling(l, CeilingType::CrushAndRaise);
            }
            30 => {
                self.ev_do_floor(l, F::RaiseToTexture);
            }
            35 => self.ev_light_turn_on(l, 35),
            36 => {
                self.ev_do_floor(l, F::TurboLower);
            }
            37 => {
                self.ev_do_floor(l, F::LowerAndChange);
            }
            38 => {
                self.ev_do_floor(l, F::LowerFloorToLowest);
            }
            39 => {
                self.ev_teleport(l, side, thing);
            }
            40 => {
                self.ev_do_ceiling(l, CeilingType::RaiseToHighest);
                self.ev_do_floor(l, F::LowerFloorToLowest);
            }
            44 => {
                self.ev_do_ceiling(l, CeilingType::LowerAndCrush);
            }
            52 => {
                self.exit_level();
                once = false;
            }
            53 => {
                self.ev_do_plat(l, PlatType::PerpetualRaise, 0);
            }
            54 => self.ev_stop_plat(l),
            56 => {
                self.ev_do_floor(l, F::RaiseFloorCrush);
            }
            57 => {
                self.ev_ceiling_crush_stop(l);
            }
            58 => {
                self.ev_do_floor(l, F::RaiseFloor24);
            }
            59 => {
                self.ev_do_floor(l, F::RaiseFloor24AndChange);
            }
            104 => self.ev_turn_tag_lights_off(l),
            108 => {
                self.ev_do_door(l, D::BlazeRaise);
            }
            109 => {
                self.ev_do_door(l, D::BlazeOpen);
            }
            100 => {
                self.ev_build_stairs(l, true);
            }
            110 => {
                self.ev_do_door(l, D::BlazeClose);
            }
            119 => {
                self.ev_do_floor(l, F::RaiseFloorToNearest);
            }
            121 => {
                self.ev_do_plat(l, PlatType::BlazeDWUS, 0);
            }
            124 => {
                self.secret_exit_level();
                once = false;
            }
            125 => {
                once = false;
                if !is_player {
                    self.ev_teleport(l, side, thing);
                    self.level.lines[l].special = 0;
                }
            }
            130 => {
                self.ev_do_floor(l, F::RaiseFloorTurbo);
            }
            141 => {
                self.ev_do_ceiling(l, CeilingType::SilentCrushAndRaise);
            }
            _ => {
                once = false;
                match special {
                    72 => {
                        self.ev_do_ceiling(l, CeilingType::LowerAndCrush);
                    }
                    73 => {
                        self.ev_do_ceiling(l, CeilingType::CrushAndRaise);
                    }
                    74 => {
                        self.ev_ceiling_crush_stop(l);
                    }
                    75 => {
                        self.ev_do_door(l, D::Close);
                    }
                    76 => {
                        self.ev_do_door(l, D::Close30ThenOpen);
                    }
                    77 => {
                        self.ev_do_ceiling(l, CeilingType::FastCrushAndRaise);
                    }
                    79 => self.ev_light_turn_on(l, 35),
                    80 => self.ev_light_turn_on(l, 0),
                    81 => self.ev_light_turn_on(l, 255),
                    82 => {
                        self.ev_do_floor(l, F::LowerFloorToLowest);
                    }
                    83 => {
                        self.ev_do_floor(l, F::LowerFloor);
                    }
                    84 => {
                        self.ev_do_floor(l, F::LowerAndChange);
                    }
                    86 => {
                        self.ev_do_door(l, D::Open);
                    }
                    87 => {
                        self.ev_do_plat(l, PlatType::PerpetualRaise, 0);
                    }
                    88 => {
                        self.ev_do_plat(l, PlatType::DownWaitUpStay, 0);
                    }
                    89 => self.ev_stop_plat(l),
                    90 => {
                        self.ev_do_door(l, D::Normal);
                    }
                    91 => {
                        self.ev_do_floor(l, F::RaiseFloor);
                    }
                    92 => {
                        self.ev_do_floor(l, F::RaiseFloor24);
                    }
                    93 => {
                        self.ev_do_floor(l, F::RaiseFloor24AndChange);
                    }
                    94 => {
                        self.ev_do_floor(l, F::RaiseFloorCrush);
                    }
                    95 => {
                        self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0);
                    }
                    96 => {
                        self.ev_do_floor(l, F::RaiseToTexture);
                    }
                    97 => {
                        self.ev_teleport(l, side, thing);
                    }
                    98 => {
                        self.ev_do_floor(l, F::TurboLower);
                    }
                    105 => {
                        self.ev_do_door(l, D::BlazeRaise);
                    }
                    106 => {
                        self.ev_do_door(l, D::BlazeOpen);
                    }
                    107 => {
                        self.ev_do_door(l, D::BlazeClose);
                    }
                    120 => {
                        self.ev_do_plat(l, PlatType::BlazeDWUS, 0);
                    }
                    126 => {
                        if !is_player {
                            self.ev_teleport(l, side, thing);
                        }
                    }
                    128 => {
                        self.ev_do_floor(l, F::RaiseFloorToNearest);
                    }
                    129 => {
                        self.ev_do_floor(l, F::RaiseFloorTurbo);
                    }
                    _ => {}
                }
            }
        }
        if once {
            self.level.lines[l].special = 0;
        }
    }

    /// P_ShootSpecialLine
    pub fn shoot_special_line(&mut self, thing: MobjId, l: usize) {
        let special = self.level.lines[l].special;
        if self.mo(thing).player.is_none() && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(l, FloorType::RaiseFloor);
                self.change_switch_texture(l, false);
            }
            46 => {
                self.ev_do_door(l, DoorType::Open);
                self.change_switch_texture(l, true);
            }
            47 => {
                self.ev_do_plat(l, PlatType::RaiseToNearestAndChange, 0);
                self.change_switch_texture(l, false);
            }
            _ => {}
        }
    }

    /// P_UseSpecialLine
    pub fn use_special_line(&mut self, thing: MobjId, l: usize, side: i32) -> bool {
        let special = self.level.lines[l].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mo(thing).player.is_none() {
            if self.level.lines[l].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        use DoorType as D;
        use FloorType as F;
        use PlatType as P;
        // switches (false) and buttons (true)
        let sw = |g: &mut Game, ok: bool, again: bool| {
            if ok {
                g.change_switch_texture(l, again);
            }
        };
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(l, thing),
            7 => {
                let r = self.ev_build_stairs(l, false);
                sw(self, r, false)
            }
            9 => {
                let r = self.ev_do_donut(l);
                sw(self, r, false)
            }
            11 => {
                self.change_switch_texture(l, false);
                self.exit_level();
            }
            14 => {
                let r = self.ev_do_plat(l, P::RaiseAndChange, 32);
                sw(self, r, false)
            }
            15 => {
                let r = self.ev_do_plat(l, P::RaiseAndChange, 24);
                sw(self, r, false)
            }
            18 => {
                let r = self.ev_do_floor(l, F::RaiseFloorToNearest);
                sw(self, r, false)
            }
            20 => {
                let r = self.ev_do_plat(l, P::RaiseToNearestAndChange, 0);
                sw(self, r, false)
            }
            21 => {
                let r = self.ev_do_plat(l, P::DownWaitUpStay, 0);
                sw(self, r, false)
            }
            23 => {
                let r = self.ev_do_floor(l, F::LowerFloorToLowest);
                sw(self, r, false)
            }
            29 => {
                let r = self.ev_do_door(l, D::Normal);
                sw(self, r, false)
            }
            41 => {
                let r = self.ev_do_ceiling(l, CeilingType::LowerToFloor);
                sw(self, r, false)
            }
            71 => {
                let r = self.ev_do_floor(l, F::TurboLower);
                sw(self, r, false)
            }
            49 => {
                let r = self.ev_do_ceiling(l, CeilingType::CrushAndRaise);
                sw(self, r, false)
            }
            50 => {
                let r = self.ev_do_door(l, D::Close);
                sw(self, r, false)
            }
            51 => {
                self.change_switch_texture(l, false);
                self.secret_exit_level();
            }
            55 => {
                let r = self.ev_do_floor(l, F::RaiseFloorCrush);
                sw(self, r, false)
            }
            101 => {
                let r = self.ev_do_floor(l, F::RaiseFloor);
                sw(self, r, false)
            }
            102 => {
                let r = self.ev_do_floor(l, F::LowerFloor);
                sw(self, r, false)
            }
            103 => {
                let r = self.ev_do_door(l, D::Open);
                sw(self, r, false)
            }
            111 => {
                let r = self.ev_do_door(l, D::BlazeRaise);
                sw(self, r, false)
            }
            112 => {
                let r = self.ev_do_door(l, D::BlazeOpen);
                sw(self, r, false)
            }
            113 => {
                let r = self.ev_do_door(l, D::BlazeClose);
                sw(self, r, false)
            }
            122 => {
                let r = self.ev_do_plat(l, P::BlazeDWUS, 0);
                sw(self, r, false)
            }
            127 => {
                let r = self.ev_build_stairs(l, true);
                sw(self, r, false)
            }
            131 => {
                let r = self.ev_do_floor(l, F::RaiseFloorTurbo);
                sw(self, r, false)
            }
            133 | 135 | 137 => {
                let r = self.ev_do_locked_door(l, D::BlazeOpen, thing);
                sw(self, r, false)
            }
            140 => {
                let r = self.ev_do_floor(l, F::RaiseFloor512);
                sw(self, r, false)
            }
            42 => {
                let r = self.ev_do_door(l, D::Close);
                sw(self, r, true)
            }
            43 => {
                let r = self.ev_do_ceiling(l, CeilingType::LowerToFloor);
                sw(self, r, true)
            }
            45 => {
                let r = self.ev_do_floor(l, F::LowerFloor);
                sw(self, r, true)
            }
            60 => {
                let r = self.ev_do_floor(l, F::LowerFloorToLowest);
                sw(self, r, true)
            }
            61 => {
                let r = self.ev_do_door(l, D::Open);
                sw(self, r, true)
            }
            62 => {
                let r = self.ev_do_plat(l, P::DownWaitUpStay, 1);
                sw(self, r, true)
            }
            63 => {
                let r = self.ev_do_door(l, D::Normal);
                sw(self, r, true)
            }
            64 => {
                let r = self.ev_do_floor(l, F::RaiseFloor);
                sw(self, r, true)
            }
            66 => {
                let r = self.ev_do_plat(l, P::RaiseAndChange, 24);
                sw(self, r, true)
            }
            67 => {
                let r = self.ev_do_plat(l, P::RaiseAndChange, 32);
                sw(self, r, true)
            }
            65 => {
                let r = self.ev_do_floor(l, F::RaiseFloorCrush);
                sw(self, r, true)
            }
            68 => {
                let r = self.ev_do_plat(l, P::RaiseToNearestAndChange, 0);
                sw(self, r, true)
            }
            69 => {
                let r = self.ev_do_floor(l, F::RaiseFloorToNearest);
                sw(self, r, true)
            }
            70 => {
                let r = self.ev_do_floor(l, F::TurboLower);
                sw(self, r, true)
            }
            114 => {
                let r = self.ev_do_door(l, D::BlazeRaise);
                sw(self, r, true)
            }
            115 => {
                let r = self.ev_do_door(l, D::BlazeOpen);
                sw(self, r, true)
            }
            116 => {
                let r = self.ev_do_door(l, D::BlazeClose);
                sw(self, r, true)
            }
            123 => {
                let r = self.ev_do_plat(l, P::BlazeDWUS, 0);
                sw(self, r, true)
            }
            132 => {
                let r = self.ev_do_floor(l, F::RaiseFloorTurbo);
                sw(self, r, true)
            }
            99 | 134 | 136 => {
                let r = self.ev_do_locked_door(l, D::BlazeOpen, thing);
                sw(self, r, true)
            }
            138 => {
                self.ev_light_turn_on(l, 255);
                self.change_switch_texture(l, true);
            }
            139 => {
                self.ev_light_turn_on(l, 35);
                self.change_switch_texture(l, true);
            }
            _ => {}
        }
        true
    }

    /// P_PlayerInSpecialSector
    pub fn player_in_special_sector(&mut self, p: usize) {
        let Some(mo) = self.players[p].mo else { return };
        let sec = self.sector_of(mo);
        if self.mo(mo).z != self.level.sectors[sec].floorheight {
            return;
        }
        let ironfeet = self.players[p].powers[PW_IRONFEET] != 0;
        let tick = self.leveltime & 0x1f == 0;
        match self.level.sectors[sec].special {
            5 => {
                if !ironfeet && tick {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if !ironfeet && tick {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if !ironfeet || self.p_random() < 5 {
                    if tick {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                self.players[p].secretcount += 1;
                self.level.sectors[sec].special = 0;
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if tick {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            _ => {}
        }
    }

    /// P_UpdateSpecials
    pub fn update_specials(&mut self) {
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed + i) % a.numpics);
                let t = if a.istexture { &mut self.texturetranslation } else { &mut self.flattranslation };
                if let Some(v) = t.get_mut(i as usize) {
                    *v = pic;
                }
            }
        }
        for &l in &self.linespeciallist {
            if self.level.lines[l].special == 48 {
                let s = self.level.lines[l].sidenum[0];
                if s >= 0 {
                    self.level.sides[s as usize].textureoffset += FRACUNIT;
                }
            }
        }
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let s = self.level.lines[b.line].sidenum[0].max(0) as usize;
                    match b.where_ {
                        0 => self.level.sides[s].toptexture = b.btexture,
                        1 => self.level.sides[s].midtexture = b.btexture,
                        _ => self.level.sides[s].bottomtexture = b.btexture,
                    }
                    let org = match b.soundorg {
                        Some(s) => SoundOrigin::Sector(s),
                        None => SoundOrigin::None,
                    };
                    self.start_sound(org, SFX_SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    /// P_SpawnSpecials
    pub fn spawn_specials(&mut self) {
        for s in 0..self.level.sectors.len() {
            match self.level.sectors[s].special {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => {
                    self.spawn_strobe_flash(s, 15, false);
                    self.level.sectors[s].special = 4;
                }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => self.spawn_fire_flicker(s),
                _ => {}
            }
        }
        self.linespeciallist = (0..self.level.lines.len()).filter(|&i| self.level.lines[i].special == 48).collect();
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    /// EV_Teleport
    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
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
            let mut dest = None;
            for t in &self.thinkers {
                if let Thinker::Mobj(id) = t {
                    let m = &self.mobjs[*id as usize];
                    if m.kind == MT_TELEPORTMAN && self.level.subsectors[m.subsector].sector == i {
                        dest = Some(*id);
                        break;
                    }
                }
            }
            let Some(m) = dest else { continue };
            let t = self.mo(thing).clone();
            let d = self.mo(m).clone();
            if !self.teleport_move(thing, d.x, d.y) {
                return false;
            }
            let fz = self.mo(thing).floorz;
            self.mo_mut(thing).z = fz;
            if let Some(p) = t.player {
                self.players[p].viewz = fz + self.players[p].viewheight;
            }
            let fog = self.spawn_mobj(t.x, t.y, t.z, MT_TFOG);
            self.mobj_sound(fog, SFX_TELEPT);
            let an = fine(d.angle);
            let fog = self.spawn_mobj(d.x + 20 * finecosine(an), d.y + 20 * finesine(an), fz, MT_TFOG);
            self.mobj_sound(fog, SFX_TELEPT);
            let mm = self.mo_mut(thing);
            if t.player.is_some() {
                mm.reactiontime = 18;
            }
            mm.angle = d.angle;
            mm.momx = 0;
            mm.momy = 0;
            mm.momz = 0;
            return true;
        }
        false
    }
}
