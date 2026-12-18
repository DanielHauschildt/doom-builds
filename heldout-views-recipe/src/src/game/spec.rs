//! Line and sector specials, switches, teleports, animations (chapter 08 §1-§3, §9-§12).
use super::mobj::*;
use super::movers::*;
use super::*;
use crate::data::*;
use crate::sound::*;

impl Game {
    /// P_InitPicAnims (§11.1)
    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for &(istex, first, last, speed) in ANIMS.iter() {
            let (basepic, picnum) = if istex {
                if self.res.check_texture(&crate::wad::name8(first)).is_none() {
                    continue;
                }
                (self.res.texture_num(&crate::wad::name8(first)), self.res.texture_num(&crate::wad::name8(last)))
            } else {
                if self.wad.check_num(first).is_none() {
                    continue;
                }
                (self.res.flat_num(first), self.res.flat_num(last))
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: istex, picnum, basepic, numpics, speed });
        }
        self.texturetranslation = (0..self.res.textures.len() as i32 + 1).collect();
        self.flattranslation = (0..self.res.numflats as i32 + 1).collect();
    }

    /// P_InitSwitchList (§10)
    pub fn init_switch_list(&mut self) {
        let episode = match self.mode {
            Mode::Shareware => 1,
            Mode::Commercial => 3,
            _ => 2,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game <= episode {
                let a = self.res.texture_num(&crate::wad::name8(off));
                let b = self.res.texture_num(&crate::wad::name8(on));
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    // ------------------------------------------------------------ crossing (§1.1)

    pub fn cross_special_line(&mut self, linenum: usize, side: i32, thing: MobjId) {
        let special = self.lines[linenum].special;
        let tplayer = self.mobjs[thing as usize].player.is_some();
        let ttype = self.mobjs[thing as usize].type_;
        if self.version == Version::V12 {
            if special > 98 && special != 104 {
                return;
            }
        } else if !tplayer && matches!(ttype, MT_ROCKET | MT_PLASMA | MT_BFG | MT_TROOPSHOT | MT_HEADSHOT | MT_BRUISERSHOT) {
            return;
        }
        if !tplayer && !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
            return;
        }
        let tag = self.lines[linenum].tag;
        let mut once = true;
        match special {
            2 => {
                self.ev_do_door(tag, DOOR_OPEN);
            }
            3 => {
                self.ev_do_door(tag, DOOR_CLOSE);
            }
            4 => {
                self.ev_do_door(tag, DOOR_NORMAL);
            }
            5 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE);
            }
            6 => {
                self.ev_do_ceiling(tag, CL_FAST_CRUSH);
            }
            8 => {
                self.ev_build_stairs(tag, false);
            }
            10 => {
                self.ev_do_plat(linenum, PL_DWUS, 0);
            }
            12 => self.ev_light_turn_on(tag, 0),
            13 => self.ev_light_turn_on(tag, 255),
            16 => {
                self.ev_do_door(tag, DOOR_CLOSE30_OPEN);
            }
            17 => self.ev_start_light_strobing(tag),
            19 => {
                self.ev_do_floor(Some(linenum), tag, FL_LOWER);
            }
            22 => {
                self.ev_do_plat(linenum, PL_RAISE_NEAREST_CHANGE, 0);
            }
            25 => {
                self.ev_do_ceiling(tag, CL_CRUSH_RAISE);
            }
            30 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE_TEXTURE);
            }
            35 => self.ev_light_turn_on(tag, 35),
            36 => {
                self.ev_do_floor(Some(linenum), tag, FL_TURBO_LOWER);
            }
            37 => {
                self.ev_do_floor(Some(linenum), tag, FL_LOWER_CHANGE);
            }
            38 => {
                self.ev_do_floor(Some(linenum), tag, FL_LOWER_LOWEST);
            }
            39 => {
                self.ev_teleport(linenum, side, thing);
            }
            40 => {
                self.ev_do_ceiling(tag, CL_RAISE_HIGHEST);
                self.ev_do_floor(Some(linenum), tag, FL_LOWER_LOWEST);
            }
            44 => {
                self.ev_do_ceiling(tag, CL_LOWER_CRUSH);
            }
            52 => {
                self.exit_level();
                once = false;
            }
            53 => {
                self.ev_do_plat(linenum, PL_PERPETUAL, 0);
            }
            54 => self.ev_stop_plat(tag),
            56 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE_CRUSH);
            }
            57 => {
                self.ev_ceiling_crush_stop(tag);
            }
            58 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE24);
            }
            59 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE24_CHANGE);
            }
            104 => self.ev_turn_tag_lights_off(tag),
            108 => {
                self.ev_do_door(tag, DOOR_BLAZE_RAISE);
            }
            109 => {
                self.ev_do_door(tag, DOOR_BLAZE_OPEN);
            }
            100 => {
                self.ev_build_stairs(tag, true);
            }
            110 => {
                self.ev_do_door(tag, DOOR_BLAZE_CLOSE);
            }
            119 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE_NEAREST);
            }
            121 => {
                self.ev_do_plat(linenum, PL_BLAZE_DWUS, 0);
            }
            124 => {
                self.secret_exit_level();
                once = false;
            }
            125 => {
                once = false;
                if !tplayer {
                    self.ev_teleport(linenum, side, thing);
                    self.lines[linenum].special = 0;
                }
            }
            130 => {
                self.ev_do_floor(Some(linenum), tag, FL_RAISE_TURBO);
            }
            141 => {
                self.ev_do_ceiling(tag, CL_SILENT_CRUSH);
            }
            _ => {
                once = false;
                match special {
                    72 => {
                        self.ev_do_ceiling(tag, CL_LOWER_CRUSH);
                    }
                    73 => {
                        self.ev_do_ceiling(tag, CL_CRUSH_RAISE);
                    }
                    74 => {
                        self.ev_ceiling_crush_stop(tag);
                    }
                    75 => {
                        self.ev_do_door(tag, DOOR_CLOSE);
                    }
                    76 => {
                        self.ev_do_door(tag, DOOR_CLOSE30_OPEN);
                    }
                    77 => {
                        self.ev_do_ceiling(tag, CL_FAST_CRUSH);
                    }
                    79 => self.ev_light_turn_on(tag, 35),
                    80 => self.ev_light_turn_on(tag, 0),
                    81 => self.ev_light_turn_on(tag, 255),
                    82 => {
                        self.ev_do_floor(Some(linenum), tag, FL_LOWER_LOWEST);
                    }
                    83 => {
                        self.ev_do_floor(Some(linenum), tag, FL_LOWER);
                    }
                    84 => {
                        self.ev_do_floor(Some(linenum), tag, FL_LOWER_CHANGE);
                    }
                    86 => {
                        self.ev_do_door(tag, DOOR_OPEN);
                    }
                    87 => {
                        self.ev_do_plat(linenum, PL_PERPETUAL, 0);
                    }
                    88 => {
                        self.ev_do_plat(linenum, PL_DWUS, 0);
                    }
                    89 => self.ev_stop_plat(tag),
                    90 => {
                        self.ev_do_door(tag, DOOR_NORMAL);
                    }
                    91 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE);
                    }
                    92 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE24);
                    }
                    93 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE24_CHANGE);
                    }
                    94 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE_CRUSH);
                    }
                    95 => {
                        self.ev_do_plat(linenum, PL_RAISE_NEAREST_CHANGE, 0);
                    }
                    96 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE_TEXTURE);
                    }
                    97 => {
                        self.ev_teleport(linenum, side, thing);
                    }
                    98 => {
                        self.ev_do_floor(Some(linenum), tag, FL_TURBO_LOWER);
                    }
                    105 => {
                        self.ev_do_door(tag, DOOR_BLAZE_RAISE);
                    }
                    106 => {
                        self.ev_do_door(tag, DOOR_BLAZE_OPEN);
                    }
                    107 => {
                        self.ev_do_door(tag, DOOR_BLAZE_CLOSE);
                    }
                    120 => {
                        self.ev_do_plat(linenum, PL_BLAZE_DWUS, 0);
                    }
                    126 => {
                        if !tplayer {
                            self.ev_teleport(linenum, side, thing);
                        }
                    }
                    128 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE_NEAREST);
                    }
                    129 => {
                        self.ev_do_floor(Some(linenum), tag, FL_RAISE_TURBO);
                    }
                    _ => {}
                }
            }
        }
        if once {
            self.lines[linenum].special = 0;
        }
    }

    // ------------------------------------------------------------ shooting (§1.3)

    pub fn shoot_special_line(&mut self, thing: MobjId, line: usize) {
        let special = self.lines[line].special;
        if self.mobjs[thing as usize].player.is_none() && special != 46 {
            return;
        }
        let tag = self.lines[line].tag;
        match special {
            24 => {
                self.ev_do_floor(Some(line), tag, FL_RAISE);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door(tag, DOOR_OPEN);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, PL_RAISE_NEAREST_CHANGE, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ using (§1.2)

    pub fn use_special_line(&mut self, thing: MobjId, line: usize, side: i32) -> bool {
        let special = self.lines[line].special;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mobjs[thing as usize].player.is_none() {
            if self.lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        let tag = self.lines[line].tag;
        macro_rules! sw {
            ($e:expr, $again:expr) => {
                if $e {
                    self.change_switch_texture(line, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(tag, false), false),
            9 => sw!(self.ev_do_donut(tag), false),
            11 => {
                self.change_switch_texture(line, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 32), false),
            15 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 24), false),
            18 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE_NEAREST), false),
            20 => sw!(self.ev_do_plat(line, PL_RAISE_NEAREST_CHANGE, 0), false),
            21 => sw!(self.ev_do_plat(line, PL_DWUS, 0), false),
            23 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWER_LOWEST), false),
            29 => sw!(self.ev_do_door(tag, DOOR_NORMAL), false),
            41 => sw!(self.ev_do_ceiling(tag, CL_LOWER_FLOOR), false),
            71 => sw!(self.ev_do_floor(Some(line), tag, FL_TURBO_LOWER), false),
            49 => sw!(self.ev_do_ceiling(tag, CL_CRUSH_RAISE), false),
            50 => sw!(self.ev_do_door(tag, DOOR_CLOSE), false),
            51 => {
                self.change_switch_texture(line, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE_CRUSH), false),
            101 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE), false),
            102 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWER), false),
            103 => sw!(self.ev_do_door(tag, DOOR_OPEN), false),
            111 => sw!(self.ev_do_door(tag, DOOR_BLAZE_RAISE), false),
            112 => sw!(self.ev_do_door(tag, DOOR_BLAZE_OPEN), false),
            113 => sw!(self.ev_do_door(tag, DOOR_BLAZE_CLOSE), false),
            122 => sw!(self.ev_do_plat(line, PL_BLAZE_DWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE_TURBO), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), false),
            140 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE512), false),
            42 => sw!(self.ev_do_door(tag, DOOR_CLOSE), true),
            43 => sw!(self.ev_do_ceiling(tag, CL_LOWER_FLOOR), true),
            45 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWER), true),
            60 => sw!(self.ev_do_floor(Some(line), tag, FL_LOWER_LOWEST), true),
            61 => sw!(self.ev_do_door(tag, DOOR_OPEN), true),
            62 => sw!(self.ev_do_plat(line, PL_DWUS, 1), true),
            63 => sw!(self.ev_do_door(tag, DOOR_NORMAL), true),
            64 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE), true),
            66 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 24), true),
            67 => sw!(self.ev_do_plat(line, PL_RAISE_CHANGE, 32), true),
            65 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE_CRUSH), true),
            68 => sw!(self.ev_do_plat(line, PL_RAISE_NEAREST_CHANGE, 0), true),
            69 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE_NEAREST), true),
            70 => sw!(self.ev_do_floor(Some(line), tag, FL_TURBO_LOWER), true),
            114 => sw!(self.ev_do_door(tag, DOOR_BLAZE_RAISE), true),
            115 => sw!(self.ev_do_door(tag, DOOR_BLAZE_OPEN), true),
            116 => sw!(self.ev_do_door(tag, DOOR_BLAZE_CLOSE), true),
            123 => sw!(self.ev_do_plat(line, PL_BLAZE_DWUS, 0), true),
            132 => sw!(self.ev_do_floor(Some(line), tag, FL_RAISE_TURBO), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, DOOR_BLAZE_OPEN, thing), true),
            138 => {
                self.ev_light_turn_on(tag, 255);
                self.change_switch_texture(line, true);
            }
            139 => {
                self.ev_light_turn_on(tag, 35);
                self.change_switch_texture(line, true);
            }
            _ => {}
        }
        true
    }

    // ------------------------------------------------------------ switches (§10)

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lines[line].special = 0;
        }
        let sd = self.lines[line].sidenum[0] as usize;
        let tex = [self.sides[sd].toptexture, self.sides[sd].midtexture, self.sides[sd].bottomtexture];
        for i in 0..self.numswitches * 2 {
            for w in 0..3 {
                if self.switchlist[i] == tex[w] {
                    let org = match self.buttonlist[0].soundorg_sector {
                        Some(s) if self.buttonlist[0].btimer != 0 || self.buttonlist[0].used => Origin::Sector(s),
                        _ => Origin::None,
                    };
                    self.start_sound_origin(org, SFX_SWTCHN);
                    let newtex = self.switchlist[i ^ 1];
                    match w {
                        0 => self.sides[sd].toptexture = newtex,
                        1 => self.sides[sd].midtexture = newtex,
                        _ => self.sides[sd].bottomtexture = newtex,
                    }
                    if use_again {
                        self.start_button(line, w as i32, self.switchlist[i], 35);
                    }
                    return;
                }
            }
        }
    }

    fn start_button(&mut self, line: usize, w: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        let fs = self.lines[line].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = Button { line, where_: w, btexture: texture, btimer: time, soundorg_sector: Some(fs), used: true };
                return;
            }
        }
        fatal("P_StartButton: no button slots left!");
    }

    // ------------------------------------------------------------ teleport (§9)

    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mobjs[thing as usize].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lines[line].tag;
        for i in 0..self.numsectors {
            if self.sectors[i].tag != tag {
                continue;
            }
            let mut found = None;
            for t in self.thinkers.iter() {
                if t.kind != ThinkerKind::Mobj {
                    continue;
                }
                let m = &self.mobjs[t.idx as usize];
                if m.removed || m.type_ != MT_TELEPORTMAN {
                    continue;
                }
                if self.subsectors[m.subsector].sector != i {
                    continue;
                }
                found = Some(t.idx);
                break;
            }
            let m = match found {
                Some(m) => m,
                None => continue,
            };
            let (oldx, oldy, oldz) = {
                let t = &self.mobjs[thing as usize];
                (t.x, t.y, t.z)
            };
            let (mx, my, ma) = {
                let d = &self.mobjs[m as usize];
                (d.x, d.y, d.angle)
            };
            if !self.teleport_move(thing, mx, my) {
                return false;
            }
            if self.version != Version::Final && self.version != Version::Final2 {
                let t = &mut self.mobjs[thing as usize];
                t.z = t.floorz;
            }
            if let Some(pn) = self.mobjs[thing as usize].player {
                let z = self.mobjs[thing as usize].z;
                self.players[pn].viewz = z.wrapping_add(self.players[pn].viewheight);
            }
            let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TFOG);
            self.start_sound_mobj(fog, SFX_TELEPT);
            let an = (ma >> ANGLETOFINESHIFT) as usize;
            let tz = self.mobjs[thing as usize].z;
            let fog = self.spawn_mobj(mx.wrapping_add(20i32.wrapping_mul(finecosine(an))), my.wrapping_add(20i32.wrapping_mul(finesine(an))), tz, MT_TFOG);
            self.start_sound_mobj(fog, SFX_TELEPT);
            let t = &mut self.mobjs[thing as usize];
            if t.player.is_some() {
                t.reactiontime = 18;
            }
            t.angle = ma;
            t.momx = 0;
            t.momy = 0;
            t.momz = 0;
            return true;
        }
        false
    }

    // ------------------------------------------------------------ sector specials (§3)

    pub fn player_in_special_sector(&mut self, pn: usize) {
        let mo = self.players[pn].mo.unwrap();
        let sec = self.subsectors[self.mobjs[mo as usize].subsector].sector;
        if self.mobjs[mo as usize].z != self.sectors[sec].floorheight {
            return;
        }
        match self.sectors[sec].special {
            5 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[pn].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if (self.players[pn].powers[PW_IRONFEET] == 0 || self.p_random() < 5) && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
            }
            9 => {
                self.players[pn].secretcount += 1;
                self.sectors[sec].special = 0;
            }
            11 => {
                self.players[pn].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[pn].health <= 10 {
                    self.exit_level();
                }
            }
            s => fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    /// P_SpawnSpecials (§12)
    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for i in 0..self.numsectors {
            match self.sectors[i].special {
                1 => self.spawn_light_flash(i),
                2 => self.spawn_strobe_flash(i, 15, false),
                3 => self.spawn_strobe_flash(i, 35, false),
                4 => {
                    self.spawn_strobe_flash(i, 15, false);
                    self.sectors[i].special = 4;
                }
                8 => self.spawn_glowing_light(i),
                9 => self.totalsecret += 1,
                10 => self.spawn_door_close_in30(i),
                12 => self.spawn_strobe_flash(i, 35, true),
                13 => self.spawn_strobe_flash(i, 15, true),
                14 => self.spawn_door_raise_in5(i),
                17 => {
                    if self.version != Version::V12 {
                        self.spawn_fire_flicker(i)
                    }
                }
                _ => {}
            }
        }
        self.scrollers.clear();
        for i in 0..self.lines.len() {
            if self.lines[i].special == 48 {
                if self.scrollers.len() >= 64 {
                    fatal("Too many scrolling wall linedefs! (Vanilla limit is 64)");
                }
                self.scrollers.push(i);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        for b in self.buttonlist.iter_mut() {
            *b = Button::default();
        }
    }

    /// P_UpdateSpecials (§1 step 3)
    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        for a in self.anims.iter() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((self.leveltime / a.speed + i) % a.numpics);
                if a.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.scrollers.len() {
            let l = self.scrollers[k];
            if self.lines[l].special == 48 {
                let sd = self.lines[l].sidenum[0] as usize;
                self.sides[sd].textureoffset = self.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i].clone();
                    let sd = self.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.sides[sd].toptexture = b.btexture,
                        1 => self.sides[sd].midtexture = b.btexture,
                        _ => self.sides[sd].bottomtexture = b.btexture,
                    }
                    self.start_sound_origin(Origin::Button(i), SFX_SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }
}
