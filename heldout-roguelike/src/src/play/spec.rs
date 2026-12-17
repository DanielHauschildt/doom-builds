//! Line specials, sector specials, lights, switches, teleports, animations (chapter 08).
use super::map::sfx;
use super::world::*;
use crate::fixed::*;
use crate::level::*;

impl World {
    pub fn exit_level(&mut self) {
        self.exit = ExitKind::Normal;
    }
    pub fn secret_exit_level(&mut self) {
        self.exit = ExitKind::Secret;
    }

    fn tagged(&self, tag: i32) -> Vec<usize> {
        (0..self.level.numrealsectors).filter(|&s| self.level.sectors[s].tag == tag).collect()
    }

    // ------------------------------------------------------------ init at startup
    pub fn init_picanims(&mut self, wad: &crate::wad::Wad, tex: &crate::textures::Textures) {
        self.anims.clear();
        for &(is_tex, first, last, speed) in crate::data::ANIMATIONS.iter() {
            let (basepic, picnum) = if is_tex {
                let Some(b) = tex.check_texture(&crate::wad::name8(first)) else { continue };
                (b, tex.texture_num(&crate::wad::name8(last)))
            } else {
                if wad.check_num(first).is_none() {
                    continue;
                }
                (tex.flat_num(wad, first), tex.flat_num(wad, last))
            };
            let numpics = picnum - basepic + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: is_tex, picnum, basepic, numpics, speed });
        }
        self.texturetranslation = (0..tex.defs.len() as i32 + 1).collect();
        self.flattranslation = (0..tex.numflats as i32 + 1).collect();
        self.textureheights = tex.defs.iter().map(|d| (d.height as i32) << FRACBITS).collect();
    }

    pub fn init_switch_list(&mut self, tex: &crate::textures::Textures) {
        let episode = match self.gamemode {
            crate::info::GameMode::Shareware => 1,
            crate::info::GameMode::Commercial => 3,
            _ => 2,
        };
        self.switchlist.clear();
        for &(off, on, g) in crate::data::SWITCHES.iter() {
            if g <= episode {
                self.switchlist.push(tex.texture_num(&crate::wad::name8(off)));
                self.switchlist.push(tex.texture_num(&crate::wad::name8(on)));
            }
        }
        self.numswitches = self.switchlist.len() / 2;
    }

    // ------------------------------------------------------------ level start
    pub fn spawn_specials(&mut self, timelimit: i32) {
        self.levelTimer = false;
        if self.deathmatch != 0 && timelimit > 0 {
            self.levelTimer = true;
            self.levelTimeCount = timelimit * 60 * 35;
        }
        for s in 0..self.level.numrealsectors {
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
                10 => self.spawn_door_close_in30(s),
                12 => self.spawn_strobe_flash(s, 35, true),
                13 => self.spawn_strobe_flash(s, 15, true),
                14 => self.spawn_door_raise_in5(s),
                17 => self.spawn_fire_flicker(s),
                _ => {}
            }
        }
        self.linespeciallist.clear();
        for i in 0..self.level.lines.len() {
            if self.level.lines[i].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    crate::fatal("Too many scrolling wall linedefs");
                }
                self.linespeciallist.push(i);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }

    // ------------------------------------------------------------ end of tic
    pub fn update_specials(&mut self) {
        if self.levelTimer {
            self.levelTimeCount -= 1;
            if self.levelTimeCount == 0 {
                self.exit_level();
            }
        }
        let lt = self.leveltime;
        for a in self.anims.clone() {
            for i in a.basepic..a.basepic + a.numpics {
                let pic = a.basepic + ((lt / a.speed + i) % a.numpics);
                if a.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if self.level.lines[li].special == 48 {
                let sd = self.level.lines[li].sidenum[0] as usize;
                self.level.sides[sd].textureoffset = self.level.sides[sd].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sd = self.level.lines[b.line].sidenum[0] as usize;
                    match b.where_ {
                        0 => self.level.sides[sd].toptexture = b.btexture,
                        1 => self.level.sides[sd].midtexture = b.btexture,
                        _ => self.level.sides[sd].bottomtexture = b.btexture,
                    }
                    self.start_sound(SoundOrigin::Button(i), sfx::SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    // ------------------------------------------------------------ switches
    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.lines[line].special = 0;
        }
        let sd = self.level.lines[line].sidenum[0] as usize;
        let side = self.level.sides[sd];
        for i in 0..self.numswitches * 2 {
            let sw = self.switchlist[i];
            let where_ = if sw == side.toptexture {
                0
            } else if sw == side.midtexture {
                1
            } else if sw == side.bottomtexture {
                2
            } else {
                continue;
            };
            let origin = match self.buttonlist[0].soundorg {
                Some(s) => SoundOrigin::Sector(s),
                None => SoundOrigin::None,
            };
            self.start_sound(origin, sfx::SWTCHN);
            let newtex = self.switchlist[i ^ 1];
            match where_ {
                0 => self.level.sides[sd].toptexture = newtex,
                1 => self.level.sides[sd].midtexture = newtex,
                _ => self.level.sides[sd].bottomtexture = newtex,
            }
            if use_again {
                self.start_button(line, where_, sw, 35);
            }
            return;
        }
    }

    fn start_button(&mut self, line: usize, where_: i32, texture: i32, time: i32) {
        for i in 0..16 {
            if self.buttonlist[i].btimer != 0 && self.buttonlist[i].line == line {
                return;
            }
        }
        for i in 0..16 {
            if self.buttonlist[i].btimer == 0 {
                let fs = self.level.lines[line].frontsector;
                self.buttonlist[i] = Button { line, where_, btexture: texture, btimer: time, soundorg: Some(fs), used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    // ------------------------------------------------------------ lights
    pub fn spawn_light_flash(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        let count = (self.p_random() & 64) + 1;
        self.add_thinker_mover(MoverKind::Flash(LightFlash { sector: sec, count, maxlight, minlight, maxtime: 64, mintime: 7 }));
    }
    pub fn spawn_strobe_flash(&mut self, sec: usize, fast_or_slow: i32, in_sync: bool) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let mut minlight = self.find_min_surrounding_light(sec, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        self.level.sectors[sec].special = 0;
        let count = if !in_sync { (self.p_random() & 7) + 1 } else { 1 };
        self.add_thinker_mover(MoverKind::Strobe(Strobe { sector: sec, count, minlight, maxlight, darktime: fast_or_slow, brighttime: 5 }));
    }
    pub fn spawn_fire_flicker(&mut self, sec: usize) {
        self.level.sectors[sec].special = 0;
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight) + 16;
        self.add_thinker_mover(MoverKind::Fire(FireFlicker { sector: sec, count: 4, maxlight, minlight }));
    }
    pub fn spawn_glowing_light(&mut self, sec: usize) {
        let maxlight = self.level.sectors[sec].lightlevel;
        let minlight = self.find_min_surrounding_light(sec, maxlight);
        self.level.sectors[sec].special = 0;
        self.add_thinker_mover(MoverKind::Glow(Glow { sector: sec, minlight, maxlight, direction: -1 }));
    }

    fn set_light(&mut self, sec: usize, v: i32) {
        self.level.sectors[sec].lightlevel = v as i16 as i32;
    }

    pub fn t_light(&mut self, id: MoverId) {
        let mut k = *self.mover(id);
        match &mut k {
            MoverKind::Flash(f) => {
                f.count -= 1;
                if f.count == 0 {
                    if self.level.sectors[f.sector].lightlevel == f.maxlight {
                        self.set_light(f.sector, f.minlight);
                        f.count = (self.rng.p_random() & f.mintime) + 1;
                    } else {
                        self.set_light(f.sector, f.maxlight);
                        f.count = (self.rng.p_random() & f.maxtime) + 1;
                    }
                }
            }
            MoverKind::Strobe(f) => {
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
            }
            MoverKind::Fire(f) => {
                f.count -= 1;
                if f.count == 0 {
                    let amount = (self.rng.p_random() & 3) * 16;
                    let l = self.level.sectors[f.sector].lightlevel;
                    if l - amount < f.minlight {
                        self.set_light(f.sector, f.minlight);
                    } else {
                        self.set_light(f.sector, f.maxlight - amount);
                    }
                    f.count = 4;
                }
            }
            MoverKind::Glow(g) => {
                let l = self.level.sectors[g.sector].lightlevel;
                if g.direction == -1 {
                    let mut n = l - 8;
                    if n <= g.minlight {
                        n += 8;
                        g.direction = 1;
                    }
                    self.set_light(g.sector, n);
                } else if g.direction == 1 {
                    let mut n = l + 8;
                    if n >= g.maxlight {
                        n -= 8;
                        g.direction = -1;
                    }
                    self.set_light(g.sector, n);
                }
            }
            _ => return,
        }
        *self.mover_mut(id) = k;
    }

    fn ev_start_light_strobing(&mut self, line: usize) {
        for s in self.tagged(self.level.lines[line].tag) {
            if self.level.sectors[s].specialdata.is_some() {
                continue;
            }
            self.spawn_strobe_flash(s, 35, false);
        }
    }
    fn ev_turn_tag_lights_off(&mut self, line: usize) {
        for s in self.tagged(self.level.lines[line].tag) {
            let min = self.find_min_surrounding_light(s, self.level.sectors[s].lightlevel);
            self.set_light(s, min);
        }
    }
    fn ev_light_turn_on(&mut self, line: usize, mut bright: i32) {
        for s in self.tagged(self.level.lines[line].tag) {
            if bright == 0 {
                for i in 0..self.level.sectors[s].linecount {
                    let li = self.level.sector_line(s, i);
                    if let Some(o) = self.level.get_next_sector(li, s) {
                        if self.level.sectors[o].lightlevel > bright {
                            bright = self.level.sectors[o].lightlevel;
                        }
                    }
                }
            }
            self.set_light(s, bright);
        }
    }

    // ------------------------------------------------------------ teleport
    fn ev_teleport(&mut self, line: usize, side: i32, thing: MobjId) -> bool {
        if self.mo(thing).flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.level.lines[line].tag;
        for s in self.tagged(tag) {
            for m in self.mobj_order() {
                let mm = self.mo(m);
                if mm.ty != mt::TELEPORTMAN {
                    continue;
                }
                if self.level.subsectors[mm.subsector].sector != s {
                    continue;
                }
                let (mx, my, mangle) = (mm.x, mm.y, mm.angle);
                let (oldx, oldy, oldz) = (self.mo(thing).x, self.mo(thing).y, self.mo(thing).z);
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                let fz = self.mo(thing).floorz;
                self.mom(thing).z = fz;
                if let Some(p) = self.mo(thing).player {
                    self.players[p].viewz = fz + self.players[p].viewheight;
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, mt::TFOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let an = (mangle >> ANGLETOFINESHIFT) as usize;
                let fog = self.spawn_mobj(mx.wrapping_add(20 * finecosine(an)), my.wrapping_add(20 * finesine(an)), fz, mt::TFOG);
                self.start_sound(SoundOrigin::Mobj(fog), sfx::TELEPT);
                let t = self.mom(thing);
                if t.player.is_some() {
                    t.reactiontime = 18;
                }
                t.angle = mangle;
                t.momx = 0;
                t.momy = 0;
                t.momz = 0;
                return true;
            }
        }
        false
    }

    // ------------------------------------------------------------ crossing
    pub fn cross_special_line(&mut self, line: usize, side: i32, thing: MobjId) {
        let special = self.level.lines[line].special;
        let is_player = self.mo(thing).player.is_some();
        if !is_player {
            match self.mo(thing).ty {
                mt::ROCKET | mt::PLASMA | mt::BFG | mt::TROOPSHOT | mt::HEADSHOT | mt::BRUISERSHOT => return,
                _ => {}
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        let once = |w: &mut World| w.level.lines[line].special = 0;
        match special {
            2 => { self.ev_do_door(line, 3); once(self); }
            3 => { self.ev_do_door(line, 2); once(self); }
            4 => { self.ev_do_door(line, 0); once(self); }
            5 => { self.ev_do_floor(line, 3); once(self); }
            6 => { self.ev_do_ceiling(line, 4); once(self); }
            8 => { self.ev_build_stairs(line, false); once(self); }
            10 => { self.ev_do_plat(line, 1, 0); once(self); }
            12 => { self.ev_light_turn_on(line, 0); once(self); }
            13 => { self.ev_light_turn_on(line, 255); once(self); }
            16 => { self.ev_do_door(line, 1); once(self); }
            17 => { self.ev_start_light_strobing(line); once(self); }
            19 => { self.ev_do_floor(line, 0); once(self); }
            22 => { self.ev_do_plat(line, 3, 0); once(self); }
            25 => { self.ev_do_ceiling(line, 3); once(self); }
            30 => { self.ev_do_floor(line, 5); once(self); }
            35 => { self.ev_light_turn_on(line, 35); once(self); }
            36 => { self.ev_do_floor(line, 2); once(self); }
            37 => { self.ev_do_floor(line, 6); once(self); }
            38 => { self.ev_do_floor(line, 1); once(self); }
            39 => { self.ev_teleport(line, side, thing); once(self); }
            40 => { self.ev_do_ceiling(line, 1); self.ev_do_floor(line, 1); once(self); }
            44 => { self.ev_do_ceiling(line, 2); once(self); }
            52 => self.exit_level(),
            53 => { self.ev_do_plat(line, 0, 0); once(self); }
            54 => { self.ev_stop_plat(line); once(self); }
            56 => { self.ev_do_floor(line, 9); once(self); }
            57 => { self.ev_ceiling_crush_stop(line); once(self); }
            58 => { self.ev_do_floor(line, 7); once(self); }
            59 => { self.ev_do_floor(line, 8); once(self); }
            100 => { self.ev_build_stairs(line, true); once(self); }
            104 => { self.ev_turn_tag_lights_off(line); once(self); }
            108 => { self.ev_do_door(line, 5); once(self); }
            109 => { self.ev_do_door(line, 6); once(self); }
            110 => { self.ev_do_door(line, 7); once(self); }
            119 => { self.ev_do_floor(line, 4); once(self); }
            121 => { self.ev_do_plat(line, 4, 0); once(self); }
            124 => self.secret_exit_level(),
            125 => {
                if !is_player {
                    self.ev_teleport(line, side, thing);
                    once(self);
                }
            }
            130 => { self.ev_do_floor(line, 10); once(self); }
            141 => { self.ev_do_ceiling(line, 5); once(self); }
            72 => { self.ev_do_ceiling(line, 2); }
            73 => { self.ev_do_ceiling(line, 3); }
            74 => { self.ev_ceiling_crush_stop(line); }
            75 => { self.ev_do_door(line, 2); }
            76 => { self.ev_do_door(line, 1); }
            77 => { self.ev_do_ceiling(line, 4); }
            79 => self.ev_light_turn_on(line, 35),
            80 => self.ev_light_turn_on(line, 0),
            81 => self.ev_light_turn_on(line, 255),
            82 => { self.ev_do_floor(line, 1); }
            83 => { self.ev_do_floor(line, 0); }
            84 => { self.ev_do_floor(line, 6); }
            86 => { self.ev_do_door(line, 3); }
            87 => { self.ev_do_plat(line, 0, 0); }
            88 => { self.ev_do_plat(line, 1, 0); }
            89 => self.ev_stop_plat(line),
            90 => { self.ev_do_door(line, 0); }
            91 => { self.ev_do_floor(line, 3); }
            92 => { self.ev_do_floor(line, 7); }
            93 => { self.ev_do_floor(line, 8); }
            94 => { self.ev_do_floor(line, 9); }
            95 => { self.ev_do_plat(line, 3, 0); }
            96 => { self.ev_do_floor(line, 5); }
            97 => { self.ev_teleport(line, side, thing); }
            98 => { self.ev_do_floor(line, 2); }
            105 => { self.ev_do_door(line, 5); }
            106 => { self.ev_do_door(line, 6); }
            107 => { self.ev_do_door(line, 7); }
            120 => { self.ev_do_plat(line, 4, 0); }
            126 => {
                if !is_player {
                    self.ev_teleport(line, side, thing);
                }
            }
            128 => { self.ev_do_floor(line, 4); }
            129 => { self.ev_do_floor(line, 10); }
            _ => {}
        }
    }

    // ------------------------------------------------------------ shooting
    pub fn shoot_special_line(&mut self, thing: MobjId, line: usize) {
        let special = self.level.lines[line].special;
        if self.mo(thing).player.is_none() && special != 46 {
            return;
        }
        match special {
            24 => {
                self.ev_do_floor(line, 3);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door(line, 3);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, 3, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ using
    pub fn use_special_line(&mut self, thing: MobjId, line: usize, side: i32) -> bool {
        let special = self.level.lines[line].special;
        if side != 0 {
            return special == 124;
        }
        if self.mo(thing).player.is_none() {
            if self.level.lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        macro_rules! sw {
            ($e:expr, $again:expr) => {
                if $e {
                    self.change_switch_texture(line, $again);
                }
            };
        }
        match special {
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => self.ev_vertical_door(line, thing),
            7 => sw!(self.ev_build_stairs(line, false), false),
            9 => sw!(self.ev_do_donut(line), false),
            11 => {
                self.change_switch_texture(line, false);
                self.exit_level();
            }
            14 => sw!(self.ev_do_plat(line, 2, 32), false),
            15 => sw!(self.ev_do_plat(line, 2, 24), false),
            18 => sw!(self.ev_do_floor(line, 4), false),
            20 => sw!(self.ev_do_plat(line, 3, 0), false),
            21 => sw!(self.ev_do_plat(line, 1, 0), false),
            23 => sw!(self.ev_do_floor(line, 1), false),
            29 => sw!(self.ev_do_door(line, 0), false),
            41 => sw!(self.ev_do_ceiling(line, 0), false),
            71 => sw!(self.ev_do_floor(line, 2), false),
            49 => sw!(self.ev_do_ceiling(line, 3), false),
            50 => sw!(self.ev_do_door(line, 2), false),
            51 => {
                self.change_switch_texture(line, false);
                self.secret_exit_level();
            }
            55 => sw!(self.ev_do_floor(line, 9), false),
            101 => sw!(self.ev_do_floor(line, 3), false),
            102 => sw!(self.ev_do_floor(line, 0), false),
            103 => sw!(self.ev_do_door(line, 3), false),
            111 => sw!(self.ev_do_door(line, 5), false),
            112 => sw!(self.ev_do_door(line, 6), false),
            113 => sw!(self.ev_do_door(line, 7), false),
            122 => sw!(self.ev_do_plat(line, 4, 0), false),
            127 => sw!(self.ev_build_stairs(line, true), false),
            131 => sw!(self.ev_do_floor(line, 10), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, 6, thing), false),
            140 => sw!(self.ev_do_floor(line, 12), false),
            42 => sw!(self.ev_do_door(line, 2), true),
            43 => sw!(self.ev_do_ceiling(line, 0), true),
            45 => sw!(self.ev_do_floor(line, 0), true),
            60 => sw!(self.ev_do_floor(line, 1), true),
            61 => sw!(self.ev_do_door(line, 3), true),
            62 => sw!(self.ev_do_plat(line, 1, 0), true),
            63 => sw!(self.ev_do_door(line, 0), true),
            64 => sw!(self.ev_do_floor(line, 3), true),
            66 => sw!(self.ev_do_plat(line, 2, 24), true),
            67 => sw!(self.ev_do_plat(line, 2, 32), true),
            65 => sw!(self.ev_do_floor(line, 9), true),
            68 => sw!(self.ev_do_plat(line, 3, 0), true),
            69 => sw!(self.ev_do_floor(line, 4), true),
            70 => sw!(self.ev_do_floor(line, 2), true),
            114 => sw!(self.ev_do_door(line, 5), true),
            115 => sw!(self.ev_do_door(line, 6), true),
            116 => sw!(self.ev_do_door(line, 7), true),
            123 => sw!(self.ev_do_plat(line, 4, 0), true),
            132 => sw!(self.ev_do_floor(line, 10), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, 6, thing), true),
            138 => {
                self.ev_light_turn_on(line, 255);
                self.change_switch_texture(line, true);
            }
            139 => {
                self.ev_light_turn_on(line, 35);
                self.change_switch_texture(line, true);
            }
            _ => {}
        }
        true
    }

    // ------------------------------------------------------------ player in special sector
    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.mobj_sector(mo);
        if self.mo(mo).z != self.level.sectors[sec].floorheight {
            return;
        }
        let special = self.level.sectors[sec].special;
        let lt = self.leveltime;
        match special {
            0 => {}
            5 | 7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, if special == 5 { 10 } else { 5 });
                }
            }
            16 | 4 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.p_random() < 5 {
                    if lt & 0x1f == 0 {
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
                if lt & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    self.exit_level();
                }
            }
            _ => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", special)),
        }
    }

    // ------------------------------------------------------------ noise alert
    pub fn noise_alert(&mut self, target: MobjId, emitter: MobjId) {
        self.validcount += 1;
        let sec = self.mobj_sector(emitter);
        self.recursive_sound(sec, 0, target);
    }
    fn recursive_sound(&mut self, sec: usize, soundblocks: i32, target: MobjId) {
        {
            let s = &self.level.sectors[sec];
            if s.validcount == self.validcount && s.soundtraversed <= soundblocks + 1 {
                return;
            }
        }
        let vc = self.validcount;
        let s = &mut self.level.sectors[sec];
        s.validcount = vc;
        s.soundtraversed = soundblocks + 1;
        s.soundtarget = Some(target);
        for i in 0..self.level.sectors[sec].linecount {
            let li = self.level.sector_line(sec, i);
            let l = self.level.lines[li];
            if l.flags & ML_TWOSIDED == 0 {
                continue;
            }
            self.line_opening(li);
            if self.openrange <= 0 {
                continue;
            }
            let other = if l.frontsector == sec { l.backsector.unwrap() } else { l.frontsector };
            if l.flags & ML_SOUNDBLOCK != 0 {
                if soundblocks == 0 {
                    self.recursive_sound(other, 1, target);
                }
            } else {
                self.recursive_sound(other, soundblocks, target);
            }
        }
    }
}
