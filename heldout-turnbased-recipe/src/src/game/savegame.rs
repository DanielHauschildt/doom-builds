//! Saved games (chapter 12 §4-6).

use super::fixed::*;
use super::level::*;
use super::mobj::*;
use super::movers::*;
use super::wad::{rd16, rd32};
use super::*;

const SAVESTRINGSIZE: usize = 24;
const SAVEGAMESIZE: usize = 0x2c000;

struct W {
    b: Vec<u8>,
}

impl W {
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn i16(&mut self, v: i32) {
        self.b.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn pad(&mut self) {
        while self.b.len() % 4 != 0 {
            self.b.push(0);
        }
    }
    fn zeros(&mut self, n: usize) {
        for _ in 0..n {
            self.b.push(0);
        }
    }
}

struct R<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> R<'a> {
    fn u8(&mut self) -> u8 {
        let v = *self.b.get(self.p).unwrap_or_else(|| fatal("Bad savegame"));
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        if self.p + 2 > self.b.len() {
            fatal("Bad savegame");
        }
        let v = rd16(self.b, self.p);
        self.p += 2;
        v as i32
    }
    fn i32(&mut self) -> i32 {
        if self.p + 4 > self.b.len() {
            fatal("Bad savegame");
        }
        let v = rd32(self.b, self.p);
        self.p += 4;
        v
    }
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
    fn skip(&mut self, n: usize) {
        self.p += n;
    }
}

impl Game {
    pub fn save_game_path(&self, slot: i32) -> String {
        let dir = if self.gl.savedir.is_empty() { ".".to_string() } else { self.gl.savedir.clone() };
        format!("{}/doomsav{}.dsg", dir, slot)
    }

    pub fn version_text(&self) -> String {
        let n = match self.gameversion {
            GameVersion::V1_666 => 106,
            GameVersion::V1_7 => 107,
            GameVersion::V1_8 => 108,
            _ => 109,
        };
        format!("version {}", n)
    }

    /// Menu: request saving with a slot and description.
    pub fn save_game(&mut self, slot: i32, description: &str) {
        self.gl.savegameslot = slot;
        self.gl.savedescription = description.to_string();
        self.input.sendsave = true;
    }

    pub fn load_game(&mut self, path: &str) {
        self.gl.loadname = path.to_string();
        self.gameaction = GameAction::LoadGame;
    }

    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W { b: Vec::new() };
        let mut desc = self.gl.savedescription.as_bytes().to_vec();
        desc.resize(SAVESTRINGSIZE, 0);
        w.b.extend_from_slice(&desc);
        let mut vt = self.version_text().into_bytes();
        vt.resize(16, 0);
        w.b.extend_from_slice(&vt);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.u8(self.playeringame[i] as u8);
        }
        w.u8((self.leveltime >> 16) as u8);
        w.u8((self.leveltime >> 8) as u8);
        w.u8(self.leveltime as u8);
        self.archive_players(&mut w);
        self.archive_world(&mut w);
        self.archive_thinkers(&mut w);
        self.archive_specials(&mut w);
        w.u8(0x1d);
        if w.b.len() > SAVEGAMESIZE {
            fatal("Savegame buffer overrun");
        }
        let path = self.save_game_path(self.gl.savegameslot);
        if let Some(d) = std::path::Path::new(&path).parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(&path, &w.b);
        self.gl.savedescription.clear();
        let t = self.text("game saved");
        let c = self.consoleplayer;
        self.player_message(c, &t);
    }

    fn archive_players(&self, w: &mut W) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i32(0);
            w.i32(match p.playerstate {
                PlayerState::Live => 0,
                PlayerState::Dead => 1,
                PlayerState::Reborn => 2,
            });
            w.u8(p.cmd.forwardmove as u8);
            w.u8(p.cmd.sidemove as u8);
            w.i16(p.cmd.angleturn as i32);
            w.i16(p.cmd.consistancy as i32);
            w.u8(p.cmd.chatchar);
            w.u8(p.cmd.buttons);
            w.i32(p.viewz);
            w.i32(p.viewheight);
            w.i32(p.deltaviewheight);
            w.i32(p.bob);
            w.i32(p.health);
            w.i32(p.armorpoints);
            w.i32(p.armortype);
            for k in 0..NUMPOWERS {
                w.i32(p.powers[k]);
            }
            for k in 0..NUMCARDS {
                w.i32(p.cards[k] as i32);
            }
            w.i32(p.backpack as i32);
            for k in 0..MAXPLAYERS {
                w.i32(p.frags[k]);
            }
            w.i32(p.readyweapon);
            w.i32(p.pendingweapon);
            for k in 0..NUMWEAPONS {
                w.i32(p.weaponowned[k] as i32);
            }
            for k in 0..NUMAMMO {
                w.i32(p.ammo[k]);
            }
            for k in 0..NUMAMMO {
                w.i32(p.maxammo[k]);
            }
            w.i32(p.attackdown as i32);
            w.i32(p.usedown as i32);
            w.i32(p.cheats);
            w.i32(p.refire);
            w.i32(p.killcount);
            w.i32(p.itemcount);
            w.i32(p.secretcount);
            w.i32(0);
            w.i32(p.damagecount);
            w.i32(p.bonuscount);
            w.i32(0);
            w.i32(p.extralight);
            w.i32(p.fixedcolormap);
            w.i32(p.colormap);
            for k in 0..2 {
                let ps = &p.psprites[k];
                w.i32(ps.state);
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
    }

    fn archive_world(&self, w: &mut W) {
        let lv = &self.level;
        for s in &lv.sectors[..lv.numsectors] {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for l in &lv.lines {
            w.i16(l.flags);
            w.i16(l.special);
            w.i16(l.tag);
            for j in 0..2 {
                if l.sidenum[j] == -1 {
                    continue;
                }
                let si = &lv.sides[l.sidenum[j] as u16 as usize];
                w.i16(si.textureoffset >> FRACBITS);
                w.i16(si.rowoffset >> FRACBITS);
                w.i16(si.toptexture);
                w.i16(si.bottomtexture);
                w.i16(si.midtexture);
            }
        }
    }

    fn archive_thinkers(&self, w: &mut W) {
        for t in &self.thinkers {
            if let Thinker::Mobj(id) = *t {
                let m = &self.mobjs[id];
                if m.removed {
                    continue;
                }
                w.u8(1);
                w.pad();
                w.zeros(12);
                w.i32(m.x);
                w.i32(m.y);
                w.i32(m.z);
                w.zeros(8);
                w.i32(m.angle as i32);
                w.i32(m.sprite);
                w.i32(m.frame);
                w.zeros(20);
                w.i32(m.radius);
                w.i32(m.height);
                w.i32(m.momx);
                w.i32(m.momy);
                w.i32(m.momz);
                w.i32(0);
                w.i32(m.type_ as i32);
                w.i32(0);
                w.i32(m.tics);
                w.i32(m.state);
                w.i32(m.flags);
                w.i32(m.health);
                w.i32(m.movedir);
                w.i32(m.movecount);
                w.i32(0);
                w.i32(m.reactiontime);
                w.i32(m.threshold);
                w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
                w.i32(m.lastlook);
                w.i16(m.spawnpoint.x as i32);
                w.i16(m.spawnpoint.y as i32);
                w.i16(m.spawnpoint.angle as i32);
                w.i16(m.spawnpoint.type_ as i32);
                w.i16(m.spawnpoint.options as i32);
                w.i32(0);
            }
        }
        w.u8(0);
    }

    fn archive_specials(&self, w: &mut W) {
        for t in &self.thinkers {
            let id = match *t {
                Thinker::Mover(id) => id,
                _ => continue,
            };
            let m = match self.movers[id] {
                Some(m) => m,
                None => continue,
            };
            match m {
                Mover::Ceiling(c) => {
                    w.u8(0);
                    w.pad();
                    w.zeros(8);
                    w.i32(c.active as i32);
                    w.i32(c.type_);
                    w.i32(c.sector as i32);
                    w.i32(c.bottomheight);
                    w.i32(c.topheight);
                    w.i32(c.speed);
                    w.i32(c.crush);
                    w.i32(c.direction);
                    w.i32(c.tag);
                    w.i32(c.olddirection);
                }
                Mover::Door(d) => {
                    w.u8(1);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(d.type_ as i32);
                    w.i32(d.sector as i32);
                    w.i32(d.topheight);
                    w.i32(d.speed);
                    w.i32(d.direction);
                    w.i32(d.topwait);
                    w.i32(d.topcountdown);
                }
                Mover::Floor(f) => {
                    w.u8(2);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(f.type_ as i32);
                    w.i32(f.crush);
                    w.i32(f.sector as i32);
                    w.i32(f.direction);
                    w.i32(f.newspecial);
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if !p.active {
                        continue;
                    }
                    w.u8(3);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(p.sector as i32);
                    w.i32(p.speed);
                    w.i32(p.low);
                    w.i32(p.high);
                    w.i32(p.wait);
                    w.i32(p.count);
                    w.i32(p.status);
                    w.i32(p.oldstatus);
                    w.i32(p.crush);
                    w.i32(p.tag);
                    w.i32(p.type_);
                }
                Mover::Flash(f) => {
                    w.u8(4);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(f.sector as i32);
                    w.i32(f.count);
                    w.i32(f.maxlight);
                    w.i32(f.minlight);
                    w.i32(f.maxtime);
                    w.i32(f.mintime);
                }
                Mover::Strobe(s) => {
                    w.u8(5);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(s.sector as i32);
                    w.i32(s.count);
                    w.i32(s.minlight);
                    w.i32(s.maxlight);
                    w.i32(s.darktime);
                    w.i32(s.brighttime);
                }
                Mover::Glow(g) => {
                    w.u8(6);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(g.sector as i32);
                    w.i32(g.minlight);
                    w.i32(g.maxlight);
                    w.i32(g.direction);
                }
                Mover::Flicker(_) => {}
            }
        }
        w.u8(7);
    }

    // ---------------- loading (§6) ----------------

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = match std::fs::read(&self.gl.loadname) {
            Ok(d) => d,
            Err(_) => fatal(&format!("Couldn't read file {}", self.gl.loadname)),
        };
        if data.len() < 50 {
            fatal("Bad savegame");
        }
        let mut vt = self.version_text().into_bytes();
        vt.resize(16, 0);
        if data[24..40] != vt[..] {
            return;
        }
        let mut r = R { b: &data, p: 40 };
        self.gameskill = r.u8() as i32;
        self.gameepisode = r.u8() as i32;
        self.gamemap = r.u8() as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.u8() != 0;
        }
        let (sk, ep, mp) = (self.gameskill, self.gameepisode, self.gamemap);
        self.init_new(sk, ep, mp);
        let a = r.u8() as i32;
        let b = r.u8() as i32;
        let c = r.u8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        self.unarchive_players(&mut r);
        self.unarchive_world(&mut r);
        self.unarchive_thinkers(&mut r);
        self.unarchive_specials(&mut r);
        if r.u8() != 0x1d {
            fatal("Bad savegame");
        }
        self.gl.demoplayback = false;
        self.turnbased_level_start();
    }

    fn unarchive_players(&mut self, r: &mut R) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let mut p = Player::default();
            r.i32();
            p.playerstate = match r.i32() {
                0 => PlayerState::Live,
                1 => PlayerState::Dead,
                _ => PlayerState::Reborn,
            };
            p.cmd.forwardmove = r.u8() as i8;
            p.cmd.sidemove = r.u8() as i8;
            p.cmd.angleturn = r.i16() as i16;
            p.cmd.consistancy = r.i16() as i16;
            p.cmd.chatchar = r.u8();
            p.cmd.buttons = r.u8();
            p.viewz = r.i32();
            p.viewheight = r.i32();
            p.deltaviewheight = r.i32();
            p.bob = r.i32();
            p.health = r.i32();
            p.armorpoints = r.i32();
            p.armortype = r.i32();
            for k in 0..NUMPOWERS {
                p.powers[k] = r.i32();
            }
            for k in 0..NUMCARDS {
                p.cards[k] = r.i32() != 0;
            }
            p.backpack = r.i32() != 0;
            for k in 0..MAXPLAYERS {
                p.frags[k] = r.i32();
            }
            p.readyweapon = r.i32();
            p.pendingweapon = r.i32();
            for k in 0..NUMWEAPONS {
                p.weaponowned[k] = r.i32() != 0;
            }
            for k in 0..NUMAMMO {
                p.ammo[k] = r.i32();
            }
            for k in 0..NUMAMMO {
                p.maxammo[k] = r.i32();
            }
            p.attackdown = r.i32() != 0;
            p.usedown = r.i32() != 0;
            p.cheats = r.i32();
            p.refire = r.i32();
            p.killcount = r.i32();
            p.itemcount = r.i32();
            p.secretcount = r.i32();
            r.i32();
            p.damagecount = r.i32();
            p.bonuscount = r.i32();
            r.i32();
            p.extralight = r.i32();
            p.fixedcolormap = r.i32();
            p.colormap = r.i32();
            for k in 0..2 {
                let st = r.i32();
                p.psprites[k].state = if st < 0 { 0 } else { st };
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            p.mo = None;
            p.attacker = None;
            p.message = None;
            self.players[i] = p;
        }
    }

    fn unarchive_world(&mut self, r: &mut R) {
        let n = self.level.numsectors;
        for i in 0..n {
            let s = &mut self.level.sectors[i];
            s.floorheight = r.i16() << FRACBITS;
            s.ceilingheight = r.i16() << FRACBITS;
            s.floorpic = r.i16();
            s.ceilingpic = r.i16();
            s.lightlevel = r.i16();
            s.special = r.i16();
            s.tag = r.i16();
            s.specialdata = None;
            s.soundtarget = None;
        }
        for li in 0..self.level.lines.len() {
            let flags = r.i16();
            let special = r.i16();
            let tag = r.i16();
            let l = &mut self.level.lines[li];
            l.flags = flags;
            l.special = special;
            l.tag = tag;
            let sn = l.sidenum;
            for j in 0..2 {
                if sn[j] == -1 {
                    continue;
                }
                let si = &mut self.level.sides[sn[j] as u16 as usize];
                si.textureoffset = r.i16() << FRACBITS;
                si.rowoffset = r.i16() << FRACBITS;
                si.toptexture = r.i16();
                si.bottomtexture = r.i16();
                si.midtexture = r.i16();
            }
        }
    }

    fn unarchive_thinkers(&mut self, r: &mut R) {
        // remove everything of the fresh level
        let ts = self.thinkers.clone();
        for t in ts {
            match t {
                Thinker::Mobj(m) => self.remove_mobj(m),
                Thinker::Mover(id) => self.remove_mover(id),
                Thinker::Removed => {}
            }
        }
        self.compact_thinkers();
        for s in 0..self.level.sectors.len() {
            self.level.sectors[s].specialdata = None;
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        loop {
            let kind = r.u8();
            match kind {
                0 => break,
                1 => {
                    r.pad();
                    let mut m = Mobj::default();
                    r.skip(12);
                    m.x = r.i32();
                    m.y = r.i32();
                    m.z = r.i32();
                    r.skip(8);
                    m.angle = r.i32() as u32;
                    m.sprite = r.i32();
                    m.frame = r.i32();
                    r.skip(20);
                    m.radius = r.i32();
                    m.height = r.i32();
                    m.momx = r.i32();
                    m.momy = r.i32();
                    m.momz = r.i32();
                    r.i32();
                    m.type_ = r.i32() as usize;
                    r.i32();
                    m.tics = r.i32();
                    m.state = r.i32();
                    m.flags = r.i32();
                    m.health = r.i32();
                    m.movedir = r.i32();
                    m.movecount = r.i32();
                    r.i32();
                    m.reactiontime = r.i32();
                    m.threshold = r.i32();
                    let pl = r.i32();
                    m.lastlook = r.i32();
                    m.spawnpoint.x = r.i16() as i16;
                    m.spawnpoint.y = r.i16() as i16;
                    m.spawnpoint.angle = r.i16() as i16;
                    m.spawnpoint.type_ = r.i16() as i16;
                    m.spawnpoint.options = r.i16() as i16;
                    r.i32();
                    if m.type_ >= self.info.mobjinfo.len() {
                        fatal("Bad savegame: unknown type");
                    }
                    m.player = if pl > 0 { Some((pl - 1) as usize) } else { None };
                    m.target = None;
                    m.tracer = None;
                    let id = self.alloc_mobj();
                    self.mobjs[id] = m;
                    self.set_thing_position(id);
                    let sec = self.mo_sector(id);
                    self.mobjs[id].floorz = self.level.sectors[sec].floorheight;
                    self.mobjs[id].ceilingz = self.level.sectors[sec].ceilingheight;
                    self.mobjs[id].thinker = self.thinkers.len();
                    self.thinkers.push(Thinker::Mobj(id));
                    if let Some(p) = self.mobjs[id].player {
                        if p < MAXPLAYERS {
                            self.players[p].mo = Some(id);
                        }
                    }
                }
                _ => fatal(&format!("Unknown tclass {} in savegame", kind)),
            }
        }
    }

    fn unarchive_specials(&mut self, r: &mut R) {
        loop {
            let kind = r.u8();
            match kind {
                7 => break,
                0 => {
                    r.pad();
                    r.skip(8);
                    let active = r.i32() != 0;
                    let mut c = Ceiling { active, ..Default::default() };
                    c.type_ = r.i32();
                    c.sector = r.i32() as usize;
                    c.bottomheight = r.i32();
                    c.topheight = r.i32();
                    c.speed = r.i32();
                    c.crush = r.i32();
                    c.direction = r.i32();
                    c.tag = r.i32();
                    c.olddirection = r.i32();
                    let id = self.alloc_mover(Mover::Ceiling(c));
                    self.level.sectors[c.sector].specialdata = Some(id);
                    self.add_active_ceiling(id);
                }
                1 => {
                    r.pad();
                    r.skip(8);
                    r.i32();
                    let type_ = DoorType::from_i32(r.i32());
                    let sector = r.i32() as usize;
                    let topheight = r.i32();
                    let speed = r.i32();
                    let direction = r.i32();
                    let topwait = r.i32();
                    let topcountdown = r.i32();
                    let d = Door { type_, sector, topheight, speed, direction, topwait, topcountdown };
                    let id = self.alloc_mover(Mover::Door(d));
                    self.level.sectors[sector].specialdata = Some(id);
                }
                2 => {
                    r.pad();
                    r.skip(8);
                    r.i32();
                    let t = r.i32();
                    let type_ = floor_type_from(t);
                    let crush = r.i32();
                    let sector = r.i32() as usize;
                    let direction = r.i32();
                    let newspecial = r.i32();
                    let texture = r.i16();
                    let floordestheight = r.i32();
                    let speed = r.i32();
                    let f = Floor { type_, crush, sector, direction, newspecial, texture, floordestheight, speed };
                    let id = self.alloc_mover(Mover::Floor(f));
                    self.level.sectors[sector].specialdata = Some(id);
                }
                3 => {
                    r.pad();
                    r.skip(8);
                    r.i32();
                    let mut p = Plat { active: true, ..Default::default() };
                    p.sector = r.i32() as usize;
                    p.speed = r.i32();
                    p.low = r.i32();
                    p.high = r.i32();
                    p.wait = r.i32();
                    p.count = r.i32();
                    p.status = r.i32();
                    p.oldstatus = r.i32();
                    p.crush = r.i32();
                    p.tag = r.i32();
                    p.type_ = r.i32();
                    let id = self.alloc_mover(Mover::Plat(p));
                    self.level.sectors[p.sector].specialdata = Some(id);
                    self.add_active_plat(id);
                }
                4 => {
                    r.pad();
                    r.skip(8);
                    r.i32();
                    let mut f = LightFlash::default();
                    f.sector = r.i32() as usize;
                    f.count = r.i32();
                    f.maxlight = r.i32();
                    f.minlight = r.i32();
                    f.maxtime = r.i32();
                    f.mintime = r.i32();
                    self.alloc_mover(Mover::Flash(f));
                }
                5 => {
                    r.pad();
                    r.skip(8);
                    r.i32();
                    let mut s = Strobe::default();
                    s.sector = r.i32() as usize;
                    s.count = r.i32();
                    s.minlight = r.i32();
                    s.maxlight = r.i32();
                    s.darktime = r.i32();
                    s.brighttime = r.i32();
                    self.alloc_mover(Mover::Strobe(s));
                }
                6 => {
                    r.pad();
                    r.skip(8);
                    r.i32();
                    let mut g = Glow::default();
                    g.sector = r.i32() as usize;
                    g.minlight = r.i32();
                    g.maxlight = r.i32();
                    g.direction = r.i32();
                    self.alloc_mover(Mover::Glow(g));
                }
                _ => fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", kind)),
            }
        }
    }

    /// Reads the description of a save slot for the menu.
    pub fn read_save_description(&self, slot: i32) -> Option<String> {
        let d = std::fs::read(self.save_game_path(slot)).ok()?;
        if d.len() < 24 {
            return None;
        }
        let end = d[..24].iter().position(|&c| c == 0).unwrap_or(24);
        Some(String::from_utf8_lossy(&d[..end]).to_string())
    }
}

fn floor_type_from(t: i32) -> FloorType {
    use FloorType::*;
    match t {
        0 => LowerFloor,
        1 => LowerFloorToLowest,
        2 => TurboLower,
        3 => RaiseFloor,
        4 => RaiseFloorToNearest,
        5 => RaiseToTexture,
        6 => LowerAndChange,
        7 => RaiseFloor24,
        8 => RaiseFloor24AndChange,
        9 => RaiseFloorCrush,
        10 => RaiseFloorTurbo,
        11 => DonutRaise,
        _ => RaiseFloor512,
    }
}

#[allow(dead_code)]
fn _u(_: Level) {}
