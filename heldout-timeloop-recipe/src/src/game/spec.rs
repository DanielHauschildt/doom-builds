//! Line and sector specials, switches, teleports, moving pictures (chapter 08).
use super::mobj::*;
use super::movers::*;
use super::*;
use crate::tables::*;

#[derive(Clone, Debug)]
pub struct Anim {
    pub istexture: bool,
    pub picnum: i32,
    pub basepic: i32,
    pub numpics: i32,
    pub speed: i32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Button {
    pub line: usize,
    /// 0 top, 1 middle, 2 bottom
    pub where_: i32,
    pub btexture: i32,
    pub btimer: i32,
    pub soundorg: Option<usize>,
}

const BUTTONTIME: i32 = 35;

impl Game {
    /// Program start: animation cycles and switch list (§10, §11.1).
    pub fn init_anims_and_switches(&mut self) {
        self.anims.clear();
        for &(istex, first, last, speed) in ANIMDEFS.iter() {
            let (base, pic);
            if istex {
                let b = self.res.check_texture_num_for_name(first);
                if b < 0 {
                    continue;
                }
                let p = self.res.check_texture_num_for_name(last);
                if p < 0 {
                    crate::fatal(&format!("R_TextureNumForName: {} not found", last));
                }
                base = b;
                pic = p;
            } else {
                if self.wad.check_num(first).is_none() {
                    continue;
                }
                base = self.res.flat_num_for_name(&self.wad, first.as_bytes());
                pic = self.res.flat_num_for_name(&self.wad, last.as_bytes());
            }
            let numpics = pic - base + 1;
            if numpics < 2 {
                crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last));
            }
            self.anims.push(Anim { istexture: istex, picnum: pic, basepic: base, numpics, speed });
        }
        let episode = match self.mode {
            Mode::Shareware => 1,
            Mode::Registered | Mode::Retail => 2,
            Mode::Commercial => 3,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game <= episode {
                let a = self.res.texture_num_for_name(off.as_bytes());
                let b = self.res.texture_num_for_name(on.as_bytes());
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    fn thing_is_ghost(&self, thing: usize) -> bool {
        matches!(self.mobjs[thing].player, Some(p) if self.is_ghost(p))
    }

    pub fn cross_special_line(&mut self, linenum: usize, side: i32, thing: usize) {
        let special = self.lev.lines[linenum].special as i32;
        if self.version == Version::V12 && special > 98 && special != 104 {
            return;
        }
        let tag = self.lev.lines[linenum].tag as i32;
        let isplayer = self.mobjs[thing].player.is_some();
        if !isplayer {
            match self.mobjs[thing].type_ {
                MT_ROCKET | MT_PLASMASHOT | MT_BFGSHOT | MT_IMPSHOT | MT_CACODEMONSHOT | MT_BARONSHOT => return,
                _ => {}
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        macro_rules! once {
            () => {
                self.lev.lines[linenum].special = 0
            };
        }
        use CeilingType as C;
        use DoorType as D;
        use FloorType as F;
        use PlatType as P;
        match special {
            2 => { self.ev_do_door(Some(linenum), tag, D::Open); once!() }
            3 => { self.ev_do_door(Some(linenum), tag, D::Close); once!() }
            4 => { self.ev_do_door(Some(linenum), tag, D::Normal); once!() }
            5 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloor); once!() }
            6 => { self.ev_do_ceiling(tag, C::FastCrushAndRaise); once!() }
            8 => { self.ev_build_stairs(tag, false); once!() }
            10 => { self.ev_do_plat(linenum, P::DownWaitUpStay, 0); once!() }
            12 => { self.ev_light_turn_on(tag, 0); once!() }
            13 => { self.ev_light_turn_on(tag, 255); once!() }
            16 => { self.ev_do_door(Some(linenum), tag, D::Close30ThenOpen); once!() }
            17 => { self.ev_start_light_strobing(tag); once!() }
            19 => { self.ev_do_floor(Some(linenum), tag, F::LowerFloor); once!() }
            22 => { self.ev_do_plat(linenum, P::RaiseToNearestAndChange, 0); once!() }
            25 => { self.ev_do_ceiling(tag, C::CrushAndRaise); once!() }
            30 => { self.ev_do_floor(Some(linenum), tag, F::RaiseToTexture); once!() }
            35 => { self.ev_light_turn_on(tag, 35); once!() }
            36 => { self.ev_do_floor(Some(linenum), tag, F::TurboLower); once!() }
            37 => { self.ev_do_floor(Some(linenum), tag, F::LowerAndChange); once!() }
            38 => { self.ev_do_floor(Some(linenum), tag, F::LowerFloorToLowest); once!() }
            39 => { self.ev_teleport(linenum, side, thing); once!() }
            40 => {
                self.ev_do_ceiling(tag, C::RaiseToHighest);
                self.ev_do_floor(Some(linenum), tag, F::LowerFloorToLowest);
                once!()
            }
            44 => { self.ev_do_ceiling(tag, C::LowerAndCrush); once!() }
            52 => {
                if !self.thing_is_ghost(thing) {
                    self.exit_level()
                }
            }
            53 => { self.ev_do_plat(linenum, P::PerpetualRaise, 0); once!() }
            54 => { self.ev_stop_plat(tag); once!() }
            56 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloorCrush); once!() }
            57 => { self.ev_ceiling_crush_stop(tag); once!() }
            58 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloor24); once!() }
            59 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloor24AndChange); once!() }
            104 => { self.ev_turn_tag_lights_off(tag); once!() }
            108 => { self.ev_do_door(Some(linenum), tag, D::BlazeRaise); once!() }
            109 => { self.ev_do_door(Some(linenum), tag, D::BlazeOpen); once!() }
            100 => { self.ev_build_stairs(tag, true); once!() }
            110 => { self.ev_do_door(Some(linenum), tag, D::BlazeClose); once!() }
            119 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloorToNearest); once!() }
            121 => { self.ev_do_plat(linenum, P::BlazeDWUS, 0); once!() }
            124 => {
                if !self.thing_is_ghost(thing) {
                    self.secret_exit_level()
                }
            }
            125 => {
                if !isplayer {
                    self.ev_teleport(linenum, side, thing);
                    once!()
                }
            }
            130 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloorTurbo); once!() }
            141 => { self.ev_do_ceiling(tag, C::SilentCrushAndRaise); once!() }
            72 => { self.ev_do_ceiling(tag, C::LowerAndCrush); }
            73 => { self.ev_do_ceiling(tag, C::CrushAndRaise); }
            74 => { self.ev_ceiling_crush_stop(tag); }
            75 => { self.ev_do_door(Some(linenum), tag, D::Close); }
            76 => { self.ev_do_door(Some(linenum), tag, D::Close30ThenOpen); }
            77 => { self.ev_do_ceiling(tag, C::FastCrushAndRaise); }
            79 => self.ev_light_turn_on(tag, 35),
            80 => self.ev_light_turn_on(tag, 0),
            81 => self.ev_light_turn_on(tag, 255),
            82 => { self.ev_do_floor(Some(linenum), tag, F::LowerFloorToLowest); }
            83 => { self.ev_do_floor(Some(linenum), tag, F::LowerFloor); }
            84 => { self.ev_do_floor(Some(linenum), tag, F::LowerAndChange); }
            86 => { self.ev_do_door(Some(linenum), tag, D::Open); }
            87 => { self.ev_do_plat(linenum, P::PerpetualRaise, 0); }
            88 => { self.ev_do_plat(linenum, P::DownWaitUpStay, 0); }
            89 => self.ev_stop_plat(tag),
            90 => { self.ev_do_door(Some(linenum), tag, D::Normal); }
            91 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloor); }
            92 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloor24); }
            93 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloor24AndChange); }
            94 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloorCrush); }
            95 => { self.ev_do_plat(linenum, P::RaiseToNearestAndChange, 0); }
            96 => { self.ev_do_floor(Some(linenum), tag, F::RaiseToTexture); }
            97 => { self.ev_teleport(linenum, side, thing); }
            98 => { self.ev_do_floor(Some(linenum), tag, F::TurboLower); }
            105 => { self.ev_do_door(Some(linenum), tag, D::BlazeRaise); }
            106 => { self.ev_do_door(Some(linenum), tag, D::BlazeOpen); }
            107 => { self.ev_do_door(Some(linenum), tag, D::BlazeClose); }
            120 => { self.ev_do_plat(linenum, P::BlazeDWUS, 0); }
            126 => {
                if !isplayer {
                    self.ev_teleport(linenum, side, thing);
                }
            }
            128 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloorToNearest); }
            129 => { self.ev_do_floor(Some(linenum), tag, F::RaiseFloorTurbo); }
            _ => {}
        }
    }

    pub fn shoot_special_line(&mut self, thing: MRef, line: usize) {
        let special = self.lev.lines[line].special;
        let isplayer = thing.map(|t| self.mobjs[t].player.is_some()).unwrap_or(false);
        if !isplayer && special != 46 {
            return;
        }
        let tag = self.lev.lines[line].tag as i32;
        match special {
            24 => {
                self.ev_do_floor(Some(line), tag, FloorType::RaiseFloor);
                self.change_switch_texture(line, false);
            }
            46 => {
                self.ev_do_door(Some(line), tag, DoorType::Open);
                self.change_switch_texture(line, true);
            }
            47 => {
                self.ev_do_plat(line, PlatType::RaiseToNearestAndChange, 0);
                self.change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    pub fn use_special_line(&mut self, thing: usize, line: usize, side: i32) -> bool {
        let special = self.lev.lines[line].special as i32;
        if side != 0 && special != 124 {
            return false;
        }
        if self.mobjs[thing].player.is_none() {
            if self.lev.lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        let tag = self.lev.lines[line].tag as i32;
        use CeilingType as C;
        use DoorType as D;
        use FloorType as F;
        use PlatType as P;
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
                if !self.thing_is_ghost(thing) {
                    self.change_switch_texture(line, false);
                    self.exit_level();
                }
            }
            14 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 32), false),
            15 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 24), false),
            18 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorToNearest), false),
            20 => sw!(self.ev_do_plat(line, P::RaiseToNearestAndChange, 0), false),
            21 => sw!(self.ev_do_plat(line, P::DownWaitUpStay, 0), false),
            23 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest), false),
            29 => sw!(self.ev_do_door(Some(line), tag, D::Normal), false),
            41 => sw!(self.ev_do_ceiling(tag, C::LowerToFloor), false),
            71 => sw!(self.ev_do_floor(Some(line), tag, F::TurboLower), false),
            49 => sw!(self.ev_do_ceiling(tag, C::CrushAndRaise), false),
            50 => sw!(self.ev_do_door(Some(line), tag, D::Close), false),
            51 => {
                if !self.thing_is_ghost(thing) {
                    self.change_switch_texture(line, false);
                    self.secret_exit_level();
                }
            }
            55 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorCrush), false),
            101 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloor), false),
            102 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloor), false),
            103 => sw!(self.ev_do_door(Some(line), tag, D::Open), false),
            111 => sw!(self.ev_do_door(Some(line), tag, D::BlazeRaise), false),
            112 => sw!(self.ev_do_door(Some(line), tag, D::BlazeOpen), false),
            113 => sw!(self.ev_do_door(Some(line), tag, D::BlazeClose), false),
            122 => sw!(self.ev_do_plat(line, P::BlazeDWUS, 0), false),
            127 => sw!(self.ev_build_stairs(tag, true), false),
            131 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorTurbo), false),
            133 | 135 | 137 => sw!(self.ev_do_locked_door(line, D::BlazeOpen, thing), false),
            140 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloor512), false),
            42 => sw!(self.ev_do_door(Some(line), tag, D::Close), true),
            43 => sw!(self.ev_do_ceiling(tag, C::LowerToFloor), true),
            45 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloor), true),
            60 => sw!(self.ev_do_floor(Some(line), tag, F::LowerFloorToLowest), true),
            61 => sw!(self.ev_do_door(Some(line), tag, D::Open), true),
            62 => sw!(self.ev_do_plat(line, P::DownWaitUpStay, 1), true),
            63 => sw!(self.ev_do_door(Some(line), tag, D::Normal), true),
            64 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloor), true),
            66 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 24), true),
            67 => sw!(self.ev_do_plat(line, P::RaiseAndChange, 32), true),
            65 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorCrush), true),
            68 => sw!(self.ev_do_plat(line, P::RaiseToNearestAndChange, 0), true),
            69 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorToNearest), true),
            70 => sw!(self.ev_do_floor(Some(line), tag, F::TurboLower), true),
            114 => sw!(self.ev_do_door(Some(line), tag, D::BlazeRaise), true),
            115 => sw!(self.ev_do_door(Some(line), tag, D::BlazeOpen), true),
            116 => sw!(self.ev_do_door(Some(line), tag, D::BlazeClose), true),
            123 => sw!(self.ev_do_plat(line, P::BlazeDWUS, 0), true),
            132 => sw!(self.ev_do_floor(Some(line), tag, F::RaiseFloorTurbo), true),
            99 | 134 | 136 => sw!(self.ev_do_locked_door(line, D::BlazeOpen, thing), true),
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

    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lev.lines[line].special = 0;
        }
        let sn = self.lev.lines[line].sidenum[0] as usize;
        let side = self.lev.sides[sn];
        let parts = [side.toptexture as i32, side.midtexture as i32, side.bottomtexture as i32];
        for i in 0..self.switchlist.len() {
            for (w, &tex) in parts.iter().enumerate() {
                if self.switchlist[i] == tex {
                    let org = match self.buttonlist[0].btimer {
                        0 => sound::Origin::None,
                        _ => match self.buttonlist[0].soundorg {
                            Some(s) => sound::Origin::Sector(s),
                            None => sound::Origin::None,
                        },
                    };
                    self.start_sound(org, SFX_SWTCHN);
                    let other = self.switchlist[i ^ 1] as i16;
                    let s = &mut self.lev.sides[sn];
                    match w {
                        0 => s.toptexture = other,
                        1 => s.midtexture = other,
                        _ => s.bottomtexture = other,
                    }
                    if use_again {
                        self.start_button(line, w as i32, self.switchlist[i], BUTTONTIME);
                    }
                    return;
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
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer == 0 {
                let fs = self.lev.lines[line].frontsector;
                self.buttonlist[i] = Button { line, where_, btexture: texture, btimer: time, soundorg: Some(fs) };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: usize) -> bool {
        if self.mobjs[thing].flags & MF_MISSILE != 0 {
            return false;
        }
        if side == 1 {
            return false;
        }
        let tag = self.lev.lines[line].tag;
        for i in 0..self.lev.numsectors {
            if self.lev.sectors[i].tag != tag {
                continue;
            }
            for t in 0..self.thinkers.len() {
                let Thinker::Mobj(m) = self.thinkers[t] else { continue };
                if self.mobjs[m].type_ != MT_TELEPORTDESTINATION {
                    continue;
                }
                if self.lev.subsectors[self.mobjs[m].subsector].sector != i {
                    continue;
                }
                let (oldx, oldy, oldz) = (self.mobjs[thing].x, self.mobjs[thing].y, self.mobjs[thing].z);
                let (mx, my, mangle) = (self.mobjs[m].x, self.mobjs[m].y, self.mobjs[m].angle);
                if !self.teleport_move(thing, mx, my) {
                    return false;
                }
                if self.version != Version::Final && self.version != Version::Final2 {
                    self.mobjs[thing].z = self.mobjs[thing].floorz;
                }
                if let Some(p) = self.mobjs[thing].player {
                    self.players[p].viewz = self.mobjs[thing].z.wrapping_add(self.players[p].viewheight);
                }
                let fog = self.spawn_mobj(oldx, oldy, oldz, MT_TELEPORTFOG);
                self.start_sound(sound::Origin::Mobj(fog), SFX_TELEPT);
                let an = (mangle >> ANGLETOFINESHIFT) as usize;
                let z = self.mobjs[thing].z;
                let fog = self.spawn_mobj(mx.wrapping_add(20 * finecosine(an)), my.wrapping_add(20 * finesine(an)), z, MT_TELEPORTFOG);
                self.start_sound(sound::Origin::Mobj(fog), SFX_TELEPT);
                let t = &mut self.mobjs[thing];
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

    pub fn player_in_special_sector(&mut self, p: usize) {
        let mo = self.players[p].mo.unwrap();
        let sec = self.lev.subsectors[self.mobjs[mo].subsector].sector;
        if self.mobjs[mo].z != self.lev.sectors[sec].floorheight {
            return;
        }
        let ghost = self.is_ghost(p);
        match self.lev.sectors[sec].special {
            0 => {}
            5 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 10);
                }
            }
            7 => {
                if self.players[p].powers[PW_IRONFEET] == 0 && self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 5);
                }
            }
            16 | 4 => {
                if self.players[p].powers[PW_IRONFEET] == 0 || self.rng.p_random() < 5 {
                    if self.leveltime & 0x1f == 0 {
                        self.damage_mobj(mo, None, None, 20);
                    }
                }
            }
            9 => {
                if !ghost {
                    self.players[p].secretcount += 1;
                    self.lev.sectors[sec].special = 0;
                }
            }
            11 => {
                self.players[p].cheats &= !CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.damage_mobj(mo, None, None, 20);
                }
                if self.players[p].health <= 10 && !ghost {
                    self.exit_level();
                }
            }
            s => crate::fatal(&format!("P_PlayerInSpecialSector: unknown special {}", s)),
        }
    }

    pub fn update_specials(&mut self) {
        if self.level_timer {
            self.level_time_count -= 1;
            if self.level_time_count == 0 {
                self.exit_level();
            }
        }
        for a in 0..self.anims.len() {
            let an = self.anims[a].clone();
            for i in an.basepic..an.basepic + an.numpics {
                let pic = an.basepic + ((self.leveltime / an.speed + i) % an.numpics);
                if an.istexture {
                    self.texturetranslation[i as usize] = pic;
                } else {
                    self.flattranslation[i as usize] = pic;
                }
            }
        }
        for k in 0..self.linespeciallist.len() {
            let l = self.linespeciallist[k];
            if self.lev.lines[l].special == 48 {
                let sn = self.lev.lines[l].sidenum[0] as usize;
                self.lev.sides[sn].textureoffset = self.lev.sides[sn].textureoffset.wrapping_add(FRACUNIT);
            }
        }
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let b = self.buttonlist[i];
                    let sn = self.lev.lines[b.line].sidenum[0] as usize;
                    let s = &mut self.lev.sides[sn];
                    match b.where_ {
                        0 => s.toptexture = b.btexture as i16,
                        1 => s.midtexture = b.btexture as i16,
                        _ => s.bottomtexture = b.btexture as i16,
                    }
                    self.start_sound(sound::Origin::Button(i), SFX_SWTCHN);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    pub fn spawn_specials(&mut self) {
        self.level_timer = false;
        if self.timelimit > 0 && self.deathmatch != 0 {
            self.level_timer = true;
            self.level_time_count = self.timelimit * 60 * 35;
        }
        for s in 0..self.lev.numsectors {
            match self.lev.sectors[s].special {
                1 => self.spawn_light_flash(s),
                2 => self.spawn_strobe_flash(s, 15, false),
                3 => self.spawn_strobe_flash(s, 35, false),
                4 => {
                    self.spawn_strobe_flash(s, 15, false);
                    self.lev.sectors[s].special = 4;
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
        self.linespeciallist.clear();
        for l in 0..self.lev.lines.len() {
            if self.lev.lines[l].special == 48 {
                if self.linespeciallist.len() >= 64 {
                    crate::fatal("Too many scrolling wall linedefs!");
                }
                self.linespeciallist.push(l);
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.buttonlist = [Button::default(); 16];
    }
}
