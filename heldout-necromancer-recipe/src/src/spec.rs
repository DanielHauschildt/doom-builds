//! Line and sector specials, switches, animations, teleports (chapter 08).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::wad::fatal;

impl Game {
    // ---------- neighbors (§0.2) ----------
    pub fn next_sector(&self, ln: usize, sec: usize) -> Option<usize> {
        let l = &self.level.lines[ln];
        if l.flags & ML_TWOSIDED == 0 { return None; }
        if l.frontsector == Some(sec) { return l.backsector; }
        l.frontsector
    }

    pub fn find_lowest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = self.level.sectors[sec].floorheight;
        for &ln in self.level.sector_lines(sec) {
            if let Some(o) = self.next_sector(ln, sec) {
                if self.level.sectors[o].floorheight < floor { floor = self.level.sectors[o].floorheight; }
            }
        }
        floor
    }

    pub fn find_highest_floor_surrounding(&self, sec: usize) -> Fixed {
        let mut floor = -500 * FRACUNIT;
        for &ln in self.level.sector_lines(sec) {
            if let Some(o) = self.next_sector(ln, sec) {
                if self.level.sectors[o].floorheight > floor { floor = self.level.sectors[o].floorheight; }
            }
        }
        floor
    }

    pub fn find_next_highest_floor(&self, sec: usize, currentheight: Fixed) -> Fixed {
        let mut height = currentheight;
        let mut list: Vec<Fixed> = Vec::new();
        for &ln in self.level.sector_lines(sec) {
            let Some(o) = self.next_sector(ln, sec) else { continue; };
            let fh = self.level.sectors[o].floorheight;
            if fh > height {
                if list.len() == 21 { height = fh; }
                else if list.len() == 22 { fatal("Sector with more than 22 adjoining sectors. Vanilla will crash here"); }
                list.push(fh);
            }
        }
        if list.is_empty() { return currentheight; }
        *list.iter().min().unwrap()
    }

    pub fn find_lowest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = i32::MAX;
        for &ln in self.level.sector_lines(sec) {
            if let Some(o) = self.next_sector(ln, sec) {
                if self.level.sectors[o].ceilingheight < height { height = self.level.sectors[o].ceilingheight; }
            }
        }
        height
    }

    pub fn find_highest_ceiling_surrounding(&self, sec: usize) -> Fixed {
        let mut height = 0;
        for &ln in self.level.sector_lines(sec) {
            if let Some(o) = self.next_sector(ln, sec) {
                if self.level.sectors[o].ceilingheight > height { height = self.level.sectors[o].ceilingheight; }
            }
        }
        height
    }

    fn find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let mut min = max;
        for &ln in self.level.sector_lines(sec) {
            if let Some(o) = self.next_sector(ln, sec) {
                if self.level.sectors[o].lightlevel < min { min = self.level.sectors[o].lightlevel; }
            }
        }
        min
    }

    /// Tagged sectors in map order.
    pub fn tagged_sectors(&self, tag: i32) -> Vec<usize> {
        (0..self.level.numsectors).filter(|&i| self.level.sectors[i].tag == tag).collect()
    }

    // ---------- crossing (§1.1) ----------
    pub fn cross_special_line(&mut self, ln: usize, side: i32, thing: usize) {
        let special = self.level.lines[ln].special;
        if self.mobjs[thing].player.is_none() {
            match self.mobjs[thing].type_ {
                MT_ROCKET | MT_PLASMASHOT | MT_BFGSHOT | MT_IMPSHOT | MT_CACODEMONSHOT | MT_BARONSHOT => return,
                _ => {}
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) { return; }
        }
        let tag = self.level.lines[ln].tag;
        self.vtrace(format_args!("cross line {} special {} by {} side {}", ln, special, thing, side));
        let once = |g: &mut Game| g.level.lines[ln].special = 0;
        match special {
            2 => { self.ev_do_door(tag, 3); once(self); }
            3 => { self.ev_do_door(tag, 2); once(self); }
            4 => { self.ev_do_door(tag, 0); once(self); }
            5 => { self.ev_do_floor(ln, 3); once(self); }
            6 => { self.ev_do_ceiling(tag, 4); once(self); }
            8 => { self.ev_build_stairs(tag, false); once(self); }
            10 => { self.ev_do_plat(ln, 1, 0); once(self); }
            12 => { self.ev_light_turn_on(tag, 0); once(self); }
            13 => { self.ev_light_turn_on(tag, 255); once(self); }
            16 => { self.ev_do_door(tag, 1); once(self); }
            17 => { self.ev_start_light_strobing(tag); once(self); }
            19 => { self.ev_do_floor(ln, 0); once(self); }
            22 => { self.ev_do_plat(ln, 3, 0); once(self); }
            25 => { self.ev_do_ceiling(tag, 3); once(self); }
            30 => { self.ev_do_floor(ln, 5); once(self); }
            35 => { self.ev_light_turn_on(tag, 35); once(self); }
            36 => { self.ev_do_floor(ln, 2); once(self); }
            37 => { self.ev_do_floor(ln, 6); once(self); }
            38 => { self.ev_do_floor(ln, 1); once(self); }
            39 => { self.ev_teleport(ln, side, thing); once(self); }
            40 => { self.ev_do_ceiling(tag, 1); self.ev_do_floor(ln, 1); once(self); }
            44 => { self.ev_do_ceiling(tag, 2); once(self); }
            52 => self.g_exit_level(),
            53 => { self.ev_do_plat(ln, 0, 0); once(self); }
            54 => { self.ev_stop_plat(tag); once(self); }
            56 => { self.ev_do_floor(ln, 9); once(self); }
            57 => { self.ev_ceiling_crush_stop(tag); once(self); }
            58 => { self.ev_do_floor(ln, 7); once(self); }
            59 => { self.ev_do_floor(ln, 8); once(self); }
            104 => { self.ev_turn_tag_lights_off(tag); once(self); }
            108 => { self.ev_do_door(tag, 5); once(self); }
            109 => { self.ev_do_door(tag, 6); once(self); }
            100 => { self.ev_build_stairs(tag, true); once(self); }
            110 => { self.ev_do_door(tag, 7); once(self); }
            119 => { self.ev_do_floor(ln, 4); once(self); }
            121 => { self.ev_do_plat(ln, 4, 0); once(self); }
            124 => self.g_secret_exit_level(),
            125 => { if self.mobjs[thing].player.is_none() { self.ev_teleport(ln, side, thing); once(self); } }
            130 => { self.ev_do_floor(ln, 10); once(self); }
            141 => { self.ev_do_ceiling(tag, 5); once(self); }
            72 => { self.ev_do_ceiling(tag, 2); }
            73 => { self.ev_do_ceiling(tag, 3); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door(tag, 2); }
            76 => { self.ev_do_door(tag, 1); }
            77 => { self.ev_do_ceiling(tag, 4); }
            79 => { self.ev_light_turn_on(tag, 35); }
            80 => { self.ev_light_turn_on(tag, 0); }
            81 => { self.ev_light_turn_on(tag, 255); }
            82 => { self.ev_do_floor(ln, 1); }
            83 => { self.ev_do_floor(ln, 0); }
            84 => { self.ev_do_floor(ln, 6); }
            86 => { self.ev_do_door(tag, 3); }
            87 => { self.ev_do_plat(ln, 0, 0); }
            88 => { self.ev_do_plat(ln, 1, 0); }
            89 => { self.ev_stop_plat(tag); }
            90 => { self.ev_do_door(tag, 0); }
            91 => { self.ev_do_floor(ln, 3); }
            92 => { self.ev_do_floor(ln, 7); }
            93 => { self.ev_do_floor(ln, 8); }
            94 => { self.ev_do_floor(ln, 9); }
            95 => { self.ev_do_plat(ln, 3, 0); }
            96 => { self.ev_do_floor(ln, 5); }
            97 => { self.ev_teleport(ln, side, thing); }
            98 => { self.ev_do_floor(ln, 2); }
            105 => { self.ev_do_door(tag, 5); }
            106 => { self.ev_do_door(tag, 6); }
            107 => { self.ev_do_door(tag, 7); }
            120 => { self.ev_do_plat(ln, 4, 0); }
            126 => { if self.mobjs[thing].player.is_none() { self.ev_teleport(ln, side, thing); } }
            128 => { self.ev_do_floor(ln, 4); }
            129 => { self.ev_do_floor(ln, 10); }
            _ => {}
        }
    }

    // ---------- using (§1.2) ----------
    pub fn use_special_line(&mut self, thing: usize, ln: usize, side: i32) -> bool {
        let special = self.level.lines[ln].special;
        if side != 0 { return special == 124; }
        if self.mobjs[thing].player.is_none() {
            if self.level.lines[ln].flags & ML_SECRET != 0 { return false; }
            if !matches!(special, 1 | 32 | 33 | 34) { return false; }
        }
        let tag = self.level.lines[ln].tag;
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(ln, thing),
            7 => { if self.ev_build_stairs(tag, false) { self.change_switch_texture(ln, false); } }
            9 => { if self.ev_do_donut(tag) { self.change_switch_texture(ln, false); } }
            11 => { self.change_switch_texture(ln, false); self.g_exit_level(); }
            14 => { if self.ev_do_plat(ln, 2, 32) { self.change_switch_texture(ln, false); } }
            15 => { if self.ev_do_plat(ln, 2, 24) { self.change_switch_texture(ln, false); } }
            18 => { if self.ev_do_floor(ln, 4) { self.change_switch_texture(ln, false); } }
            20 => { if self.ev_do_plat(ln, 3, 0) { self.change_switch_texture(ln, false); } }
            21 => { if self.ev_do_plat(ln, 1, 0) { self.change_switch_texture(ln, false); } }
            23 => { if self.ev_do_floor(ln, 1) { self.change_switch_texture(ln, false); } }
            29 => { if self.ev_do_door(tag, 0) { self.change_switch_texture(ln, false); } }
            41 => { if self.ev_do_ceiling(tag, 0) { self.change_switch_texture(ln, false); } }
            71 => { if self.ev_do_floor(ln, 2) { self.change_switch_texture(ln, false); } }
            49 => { if self.ev_do_ceiling(tag, 3) { self.change_switch_texture(ln, false); } }
            50 => { if self.ev_do_door(tag, 2) { self.change_switch_texture(ln, false); } }
            51 => { self.change_switch_texture(ln, false); self.g_secret_exit_level(); }
            55 => { if self.ev_do_floor(ln, 9) { self.change_switch_texture(ln, false); } }
            101 => { if self.ev_do_floor(ln, 3) { self.change_switch_texture(ln, false); } }
            102 => { if self.ev_do_floor(ln, 0) { self.change_switch_texture(ln, false); } }
            103 => { if self.ev_do_door(tag, 3) { self.change_switch_texture(ln, false); } }
            111 => { if self.ev_do_door(tag, 5) { self.change_switch_texture(ln, false); } }
            112 => { if self.ev_do_door(tag, 6) { self.change_switch_texture(ln, false); } }
            113 => { if self.ev_do_door(tag, 7) { self.change_switch_texture(ln, false); } }
            122 => { if self.ev_do_plat(ln, 4, 0) { self.change_switch_texture(ln, false); } }
            127 => { if self.ev_build_stairs(tag, true) { self.change_switch_texture(ln, false); } }
            131 => { if self.ev_do_floor(ln, 10) { self.change_switch_texture(ln, false); } }
            133 | 135 | 137 => { if self.ev_do_locked_door(ln, 6, thing) { self.change_switch_texture(ln, false); } }
            140 => { if self.ev_do_floor(ln, 12) { self.change_switch_texture(ln, false); } }
            42 => { if self.ev_do_door(tag, 2) { self.change_switch_texture(ln, true); } }
            43 => { if self.ev_do_ceiling(tag, 0) { self.change_switch_texture(ln, true); } }
            45 => { if self.ev_do_floor(ln, 0) { self.change_switch_texture(ln, true); } }
            60 => { if self.ev_do_floor(ln, 1) { self.change_switch_texture(ln, true); } }
            61 => { if self.ev_do_door(tag, 3) { self.change_switch_texture(ln, true); } }
            62 => { if self.ev_do_plat(ln, 1, 1) { self.change_switch_texture(ln, true); } }
            63 => { if self.ev_do_door(tag, 0) { self.change_switch_texture(ln, true); } }
            64 => { if self.ev_do_floor(ln, 3) { self.change_switch_texture(ln, true); } }
            66 => { if self.ev_do_plat(ln, 2, 24) { self.change_switch_texture(ln, true); } }
            67 => { if self.ev_do_plat(ln, 2, 32) { self.change_switch_texture(ln, true); } }
            65 => { if self.ev_do_floor(ln, 9) { self.change_switch_texture(ln, true); } }
            68 => { if self.ev_do_plat(ln, 3, 0) { self.change_switch_texture(ln, true); } }
            69 => { if self.ev_do_floor(ln, 4) { self.change_switch_texture(ln, true); } }
            70 => { if self.ev_do_floor(ln, 2) { self.change_switch_texture(ln, true); } }
            114 => { if self.ev_do_door(tag, 5) { self.change_switch_texture(ln, true); } }
            115 => { if self.ev_do_door(tag, 6) { self.change_switch_texture(ln, true); } }
            116 => { if self.ev_do_door(tag, 7) { self.change_switch_texture(ln, true); } }
            123 => { if self.ev_do_plat(ln, 4, 0) { self.change_switch_texture(ln, true); } }
            132 => { if self.ev_do_floor(ln, 10) { self.change_switch_texture(ln, true); } }
            99 | 134 | 136 => { if self.ev_do_locked_door(ln, 6, thing) { self.change_switch_texture(ln, true); } }
            138 => { self.ev_light_turn_on(tag, 255); self.change_switch_texture(ln, true); }
            139 => { self.ev_light_turn_on(tag, 35); self.change_switch_texture(ln, true); }
            _ => {}
        }
        true
    }

    // ---------- shooting (§1.3) ----------
    pub fn shoot_special_line(&mut self, thing: usize, ln: usize) {
        let special = self.level.lines[ln].special;
        if self.mobjs[thing].player.is_none() && special != 46 { return; }
        let tag = self.level.lines[ln].tag;
        match special {
            24 => { self.ev_do_floor(ln, 3); self.change_switch_texture(ln, false); }
            46 => { self.ev_do_door(tag, 3); self.change_switch_texture(ln, true); }
            47 => { self.ev_do_plat(ln, 3, 0); self.change_switch_texture(ln, false); }
            _ => {}
        }
    }

    // ---------- standing in a sector (§3.2) ----------
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.mo_sector(mo);
        if self.mobjs[mo].z != self.level.sectors[sec].floorheight { return; }
        let special = self.level.sectors[sec].special;
        match special {
            0 => {}
            5 => { if self.players[p].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 10); } }
            7 => { if self.players[p].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 5); } }
            16 | 4 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                }
            }
            9 => { self.players[p].secretcount += 1; self.level.sectors[sec].special = 0; }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 { self.damage_mobj(mo, None, None, 20); }
                if self.players[p].health <= 10 { self.g_exit_level(); }
            }
            _ => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    // ---------- end of tic (§10, §11) ----------
    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 { self.g_exit_level(); }
        }
        let lt = self.leveltime;
        for a in &self.anims {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + (lt / a.speed + i) % a.numpics;
                if a.istexture {
                    if let Some(t) = self.texturetranslation.get_mut(i as usize) { *t = pic; }
                } else if let Some(t) = self.flattranslation.get_mut(i as usize) { *t = pic; }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let ln = self.linespeciallist[k];
            if self.level.lines[ln].special == 48 {
                let s = self.level.lines[ln].sidenum[0] as usize;
                self.level.sides[s].textureoffset = self.level.sides[s].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    if let Some(ln) = b.line {
                        let s = self.level.lines[ln].sidenum[0] as usize;
                        match b.where_ {
                            0 => self.level.sides[s].toptexture = b.btexture,
                            1 => self.level.sides[s].midtexture = b.btexture,
                            _ => self.level.sides[s].bottomtexture = b.btexture,
                        }
                    }
                    self.start_sound(SoundOrigin::Button(i), SFX_SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    // ---------- start of level (§12) ----------
    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for s in 0..self.level.numsectors {
            match self.level.sectors[s].special {
                0 => {}
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => { self.spawn_strobe_flash(s, 15, false); self.level.sectors[s].special = 4; }
                8 => self.spawn_glowing_light(s),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in_30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in_5_mins(s),
                17 => {
                    if self.gameversion != GameVersion::V1_2 { self.spawn_fire_flicker(s); }
                }
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for (i, l) in self.level.lines.iter().enumerate() {
            if l.special == 48 {
                if self.linespeciallist.len() >= 64 { fatal("Too many scrolling wall linedefs!"); }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        self.buttonlist = [Button::default(); MAXBUTTONS];
    }

    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for &(istex, first, last, speed) in ANIMDEFS.iter() {
            let (basepic, picnum);
            if istex {
                if self.td.check_texture(first.as_bytes()) == -1 { continue; }
                let p = self.td.check_texture(last.as_bytes());
                if p == -1 { fatal(&format!("R_TextureNumForName: {} not found", last)); }
                picnum = p;
                basepic = self.td.check_texture(first.as_bytes());
            } else {
                if self.wad.check_num(first).is_none() { continue; }
                let Some(l) = self.wad.check_num(last) else { fatal(&format!("R_FlatNumForName: {} not found", last)); };
                picnum = l as i32 - self.td.firstflat as i32;
                basepic = self.wad.check_num(first).unwrap() as i32 - self.td.firstflat as i32;
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 { fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last)); }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
        self.texturetranslation = (0..self.td.textures.len() as i32 + 1).collect();
        self.flattranslation = (0..self.td.numflats as i32 + 1).collect();
    }

    pub fn init_switch_list(&mut self) {
        let episode = match self.gamemode { GameMode::Shareware => 1, GameMode::Registered | GameMode::Retail => 2, GameMode::Commercial => 3 };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHLIST.iter() {
            if game <= episode {
                let a = self.td.check_texture(off.as_bytes());
                let b = self.td.check_texture(on.as_bytes());
                if a == -1 { fatal(&format!("R_TextureNumForName: {} not found", off)); }
                if b == -1 { fatal(&format!("R_TextureNumForName: {} not found", on)); }
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    // ---------- switches (§10) ----------
    fn start_button(&mut self, ln: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 && self.buttonlist[i].line == Some(ln) { return; }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer == 0 {
                self.buttonlist[i] = Button { line: Some(ln), where_, btexture: texture, btimer: time, soundorg: self.level.lines[ln].frontsector };
                return;
            }
        }
        fatal("P_StartButton: no button slots left!");
    }

    pub fn change_switch_texture(&mut self, ln: usize, use_again: bool) {
        if !use_again { self.level.lines[ln].special = 0; }
        let s = self.level.lines[ln].sidenum[0];
        if s < 0 { return; }
        let s = s as usize;
        let (top, mid, bot) = (self.level.sides[s].toptexture, self.level.sides[s].midtexture, self.level.sides[s].bottomtexture);
        let origin = if self.buttonlist[0].btimer != 0 {
            match self.buttonlist[0].soundorg { Some(sec) => SoundOrigin::Sector(sec), None => SoundOrigin::None }
        } else { SoundOrigin::None };
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let other = self.switchlist[i ^ 1];
            let where_ = if t == top { 0 } else if t == mid { 1 } else if t == bot { 2 } else { continue };
            self.start_sound(origin, SFX_SWTCHN);
            match where_ {
                0 => self.level.sides[s].toptexture = other,
                1 => self.level.sides[s].midtexture = other,
                _ => self.level.sides[s].bottomtexture = other,
            }
            if use_again { self.start_button(ln, where_, t, BUTTONTIME); }
            return;
        }
    }

    // ---------- teleport (§9) ----------
    pub fn ev_teleport(&mut self, ln: usize, side: i32, thing: usize) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 { return false; }
        if side == 1 { return false; }
        let tag = self.level.lines[ln].tag;
        for i in 0..self.level.numsectors {
            if self.level.sectors[i].tag != tag { continue; }
            for m in self.mobjs_in_order() {
                if self.mobjs[m].type_ != MT_TELEPORTDESTINATION { continue; }
                if self.mo_sector(m) != i { continue; }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my, mangle) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
                if !self.teleport_move(thing, mx, my) { return false; }
                if self.gameversion != GameVersion::Final {
                    self.mobjs[thing].z = self.mobjs[thing].floorz;
                }
                if let Some(p) = self.mobjs[thing].player {
                    self.players[p].viewz = self.mobjs[thing].z.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORTFOG);
                self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
                let an = fineidx(mangle);
                let tz = self.mobjs[thing].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), tz, MT_TELEPORTFOG);
                self.start_sound(SoundOrigin::Mobj(fog), SFX_TELEPT);
                if self.mobjs[thing].player.is_some() { self.mobjs[thing].reactiontime = 18; }
                let t = &mut self.mobjs[thing];
                t.angle = mangle;
                t.momx = 0; t.momy = 0; t.momz = 0;
                return true;
            }
        }
        false
    }

    // ---------- lights (§4) ----------
    fn spawn_light_flash(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight);
        let count = (self.p_random() & 64) + 1;
        self.add_mover(MoverKind::Flash(LightFlash { sector: s, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }

    pub fn spawn_strobe_flash(&mut self, s: usize, darktime: i32, in_sync: bool) {
        let maxlight = self.level.sectors[s].lightlevel;
        let mut minlight = self.find_min_surrounding_light(s, maxlight);
        if minlight == maxlight { minlight = 0; }
        self.level.sectors[s].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_mover(MoverKind::Strobe(Strobe { sector: s, count, minlight, maxlight, darktime, brighttime: 5 }));
    }

    fn spawn_glowing_light(&mut self, s: usize) {
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight);
        self.level.sectors[s].special = 0;
        self.add_mover(MoverKind::Glow(Glow { sector: s, minlight, maxlight, direction: -1 }));
    }

    fn spawn_fire_flicker(&mut self, s: usize) {
        self.level.sectors[s].special = 0;
        let maxlight = self.level.sectors[s].lightlevel;
        let minlight = self.find_min_surrounding_light(s, maxlight) + 16;
        self.add_mover(MoverKind::Fire(FireFlicker { sector: s, count: 4, maxlight, minlight }));
    }

    fn ev_start_light_strobing(&mut self, tag: i32) {
        for s in self.tagged_sectors(tag) {
            if self.level.sectors[s].specialdata.is_some() { continue; }
            self.spawn_strobe_flash(s, 35, false);
        }
    }

    fn ev_turn_tag_lights_off(&mut self, tag: i32) {
        for s in self.tagged_sectors(tag) {
            let mut min = self.level.sectors[s].lightlevel;
            for &ln in self.level.sector_lines(s) {
                if let Some(o) = self.next_sector(ln, s) {
                    if self.level.sectors[o].lightlevel < min { min = self.level.sectors[o].lightlevel; }
                }
            }
            self.level.sectors[s].lightlevel = min;
        }
    }

    fn ev_light_turn_on(&mut self, tag: i32, bright: i32) {
        let mut bright = bright;
        for s in self.tagged_sectors(tag) {
            if bright == 0 {
                for &ln in self.level.sector_lines(s) {
                    if let Some(o) = self.next_sector(ln, s) {
                        if self.level.sectors[o].lightlevel > bright { bright = self.level.sectors[o].lightlevel; }
                    }
                }
            }
            self.level.sectors[s].lightlevel = bright;
        }
    }

    fn set_light(&mut self, s: usize, v: i32) { self.level.sectors[s].lightlevel = v as i16 as i32; }

    // ---------- movers ----------
    pub fn mover_thinker(&mut self, id: usize) {
        if self.movers[id].removed { return; }
        let kind = self.movers[id].kind.clone();
        match kind {
            MoverKind::Flash(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.level.sectors[f.sector].lightlevel == f.maxlight {
                        self.set_light(f.sector, f.minlight);
                        f.count = (self.p_random() & f.mintime) + 1;
                    } else {
                        self.set_light(f.sector, f.maxlight);
                        f.count = (self.p_random() & f.maxtime) + 1;
                    }
                }
                self.movers[id].kind = MoverKind::Flash(f);
            }
            MoverKind::Strobe(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.level.sectors[f.sector].lightlevel == f.minlight {
                        self.set_light(f.sector, f.maxlight);
                        f.count = f.brighttime;
                    } else {
                        self.set_light(f.sector, f.minlight);
                        f.count = f.darktime;
                    }
                }
                self.movers[id].kind = MoverKind::Strobe(f);
            }
            MoverKind::Glow(mut g) => {
                let l = self.level.sectors[g.sector].lightlevel;
                if g.direction == -1 {
                    let mut n = l - 8;
                    if n <= g.minlight { n += 8; g.direction = 1; }
                    self.set_light(g.sector, n);
                } else if g.direction == 1 {
                    let mut n = l + 8;
                    if n >= g.maxlight { n -= 8; g.direction = -1; }
                    self.set_light(g.sector, n);
                }
                self.movers[id].kind = MoverKind::Glow(g);
            }
            MoverKind::Fire(mut f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.p_random() & 3) * 16;
                    let l = self.level.sectors[f.sector].lightlevel;
                    if l - amount < f.minlight { self.set_light(f.sector, f.minlight); } else { self.set_light(f.sector, f.maxlight - amount); }
                    f.count = 4;
                }
                self.movers[id].kind = MoverKind::Fire(f);
            }
            MoverKind::Door(_) => self.t_vertical_door(id),
            MoverKind::Floor(_) => self.t_move_floor(id),
            MoverKind::Ceiling(_) => self.t_move_ceiling(id),
            MoverKind::Plat(_) => self.t_plat_raise(id),
        }
    }
}

