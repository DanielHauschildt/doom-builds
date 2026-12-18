// Saved games (chapter 12 §4-6).
use crate::defs::*;
use crate::math::*;
use crate::game::Game;

const SAVESTRINGSIZE: usize = 24;
const VERSIONSIZE: usize = 16;
const SAVEGAMESIZE: usize = 0x2C000;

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
        self.b.extend(std::iter::repeat(0).take(n));
    }
}

struct R<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> R<'a> {
    fn u8(&mut self) -> u8 {
        let v = if self.p < self.b.len() { self.b[self.p] } else { 0 };
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        let lo = self.u8() as u16;
        let hi = self.u8() as u16;
        (lo | (hi << 8)) as i16 as i32
    }
    fn i32(&mut self) -> i32 {
        let mut v = [0u8; 4];
        for x in v.iter_mut() {
            *x = self.u8();
        }
        i32::from_le_bytes(v)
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
    pub fn save_file_name(&self, slot: i32) -> String {
        let dir = if self.savegamedir.is_empty() { ".".to_string() } else { self.savegamedir.clone() };
        format!("{}/doomsav{}.dsg", dir, slot)
    }

    pub fn save_game(&mut self, slot: i32, description: &str) {
        self.savegameslot = slot;
        self.savedescription = description.to_string();
        self.sendsave = true;
    }

    pub fn load_game(&mut self, name: &str) {
        self.loadgame_name = name.to_string();
        self.gameaction = GameAction::LoadGame;
    }

    pub fn do_save_game(&mut self) {
        let mut w = W { b: Vec::with_capacity(65536) };
        let mut desc = self.savedescription.as_bytes().to_vec();
        desc.resize(SAVESTRINGSIZE, 0);
        w.b.extend_from_slice(&desc);
        let mut ver = format!("version {}", self.version_number()).into_bytes();
        ver.resize(VERSIONSIZE, 0);
        w.b.extend_from_slice(&ver);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.u8(self.playeringame[i] as u8);
        }
        w.u8((self.leveltime >> 16) as u8);
        w.u8((self.leveltime >> 8) as u8);
        w.u8(self.leveltime as u8);
        // players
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
            for k in 0..6 {
                w.i32(p.powers[k]);
            }
            for k in 0..6 {
                w.i32(p.cards[k] as i32);
            }
            w.i32(p.backpack as i32);
            for k in 0..4 {
                w.i32(p.frags[k]);
            }
            w.i32(p.readyweapon);
            w.i32(p.pendingweapon);
            for k in 0..9 {
                w.i32(p.weaponowned[k] as i32);
            }
            for k in 0..4 {
                w.i32(p.ammo[k]);
            }
            for k in 0..4 {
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
                let ps = p.psprites[k];
                w.i32(ps.state);
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in 0..self.level.numsectors {
            let sec = &self.level.sectors[s];
            w.i16(sec.floorheight >> FRACBITS);
            w.i16(sec.ceilingheight >> FRACBITS);
            w.i16(sec.floorpic);
            w.i16(sec.ceilingpic);
            w.i16(sec.lightlevel);
            w.i16(sec.special);
            w.i16(sec.tag);
        }
        for l in 0..self.level.lines.len() {
            let li = self.level.lines[l];
            w.i16(li.flags);
            w.i16(li.special);
            w.i16(li.tag);
            for side in 0..2 {
                if li.sidenum[side] == -1 {
                    continue;
                }
                let si = &self.level.sides[li.sidenum[side] as usize];
                w.i16(si.textureoffset >> FRACBITS);
                w.i16(si.rowoffset >> FRACBITS);
                w.i16(si.toptexture);
                w.i16(si.bottomtexture);
                w.i16(si.midtexture);
            }
        }
        // objects
        for t in self.thinkers.clone() {
            if let Thinker::Mobj(id) = t {
                let m = &self.mobjs[id as usize];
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
                w.i32(match m.player {
                    Some(p) => p as i32 + 1,
                    None => 0,
                });
                w.i32(m.lastlook);
                let sp = m.spawnpoint;
                w.i16(sp.x as i32);
                w.i16(sp.y as i32);
                w.i16(sp.angle as i32);
                w.i16(sp.type_ as i32);
                w.i16(sp.options as i32);
                w.i32(0);
            }
        }
        w.u8(0);
        // movers
        for t in self.thinkers.clone() {
            if let Thinker::Mover(id) = t {
                match &self.movers[id as usize] {
                    Mover::Ceiling(c) => {
                        w.u8(0);
                        w.pad();
                        w.zeros(8);
                        w.i32((c.direction != 0) as i32);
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
                        w.i32(d.type_);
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
                        w.i32(f.type_);
                        w.i32(f.crush);
                        w.i32(f.sector as i32);
                        w.i32(f.direction);
                        w.i32(f.newspecial);
                        w.i16(f.texture);
                        w.i32(f.floordestheight);
                        w.i32(f.speed);
                    }
                    Mover::Plat(p) => {
                        if p.status == PLAT_INSTASIS {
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
                    _ => {}
                }
            }
        }
        w.u8(7);
        w.u8(0x1d);
        if w.b.len() > SAVEGAMESIZE {
            crate::fatal("Savegame buffer overrun");
        }
        let name = self.save_file_name(self.savegameslot);
        if let Err(e) = std::fs::write(&name, &w.b) {
            eprintln!("can't write {}: {}", name, e);
        }
        self.gameaction = GameAction::Nothing;
        self.savedescription.clear();
        self.players[self.consoleplayer].message = Some(self.text("game saved"));
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = match std::fs::read(&self.loadgame_name) {
            Ok(d) => d,
            Err(_) => crate::fatal(&format!("Couldn't read file {}", self.loadgame_name)),
        };
        let mut r = R { b: &data, p: SAVESTRINGSIZE };
        let mut ver = format!("version {}", self.version_number()).into_bytes();
        ver.resize(VERSIONSIZE, 0);
        if data.len() < SAVESTRINGSIZE + VERSIONSIZE || data[SAVESTRINGSIZE..SAVESTRINGSIZE + VERSIONSIZE] != ver[..] {
            return;
        }
        r.skip(VERSIONSIZE);
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.u8() != 0;
        }
        // the skill of the file is already in force for the fast-monster rule
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        let a = r.u8() as i32;
        let b = r.u8() as i32;
        let c = r.u8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        // players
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
            for k in 0..6 {
                p.powers[k] = r.i32();
            }
            for k in 0..6 {
                p.cards[k] = r.i32() != 0;
            }
            p.backpack = r.i32() != 0;
            for k in 0..4 {
                p.frags[k] = r.i32();
            }
            p.readyweapon = r.i32();
            p.pendingweapon = r.i32();
            for k in 0..9 {
                p.weaponowned[k] = r.i32() != 0;
            }
            for k in 0..4 {
                p.ammo[k] = r.i32();
            }
            for k in 0..4 {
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
                p.psprites[k].state = r.i32();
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
        // map
        for s in 0..self.level.numsectors {
            let fh = r.i16();
            let ch = r.i16();
            let fp = r.i16();
            let cp = r.i16();
            let light = r.i16();
            let special = r.i16();
            let tag = r.i16();
            let sec = &mut self.level.sectors[s];
            sec.floorheight = fh << FRACBITS;
            sec.ceilingheight = ch << FRACBITS;
            sec.floorpic = fp;
            sec.ceilingpic = cp;
            sec.lightlevel = light;
            sec.special = special;
            sec.tag = tag;
            sec.specialdata = None;
            sec.soundtarget = None;
            sec.soundtraversed = 0;
        }
        for l in 0..self.level.lines.len() {
            let flags = r.i16();
            let special = r.i16();
            let tag = r.i16();
            {
                let li = &mut self.level.lines[l];
                li.flags = flags;
                li.special = special;
                li.tag = tag;
            }
            let li = self.level.lines[l];
            for side in 0..2 {
                if li.sidenum[side] == -1 {
                    continue;
                }
                let si = &mut self.level.sides[li.sidenum[side] as usize];
                si.textureoffset = r.i16() << FRACBITS;
                si.rowoffset = r.i16() << FRACBITS;
                si.toptexture = r.i16();
                si.bottomtexture = r.i16();
                si.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        for t in self.thinkers.clone() {
            if let Thinker::Mobj(id) = t {
                self.remove_mobj(id);
            }
        }
        self.thinkers.clear();
        self.movers.clear();
        self.mobjs.clear();
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        // objects
        loop {
            let tclass = r.u8();
            if tclass == 0 {
                break;
            }
            if tclass != 1 {
                crate::fatal(&format!("Unknown tclass {} in savegame", tclass));
            }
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
            m.target = None;
            m.tracer = None;
            m.player = if pl > 0 { Some((pl - 1) as usize & 3) } else { None };
            m.snext = -1;
            m.sprev = -1;
            m.bnext = -1;
            m.bprev = -1;
            let id = self.mobjs.len() as MobjId;
            self.mobjs.push(m);
            if let Some(p) = self.mobjs[id as usize].player {
                self.players[p].mo = Some(id);
            }
            self.set_thing_position(id);
            let sec = self.mobjs[id as usize].sector;
            let (f, c) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
            self.mobjs[id as usize].floorz = f;
            self.mobjs[id as usize].ceilingz = c;
            self.thinkers.push(Thinker::Mobj(id));
        }
        // movers
        loop {
            let tclass = r.u8();
            if tclass == 7 {
                break;
            }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            match tclass {
                0 => {
                    let c = Ceiling {
                        type_: r.i32(),
                        sector: r.i32() as usize,
                        bottomheight: r.i32(),
                        topheight: r.i32(),
                        speed: r.i32(),
                        crush: r.i32(),
                        direction: r.i32(),
                        tag: r.i32(),
                        olddirection: r.i32(),
                        listed: true,
                    };
                    let _ = running;
                    let sec = c.sector;
                    let id = self.add_mover(Mover::Ceiling(c));
                    self.level.sectors[sec].specialdata = Some(id);
                    if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) {
                        self.activeceilings[slot] = Some(id);
                    }
                }
                1 => {
                    let d = Door {
                        type_: r.i32(),
                        sector: r.i32() as usize,
                        topheight: r.i32(),
                        speed: r.i32(),
                        direction: r.i32(),
                        topwait: r.i32(),
                        topcountdown: r.i32(),
                    };
                    let sec = d.sector;
                    let id = self.add_mover(Mover::Door(d));
                    self.level.sectors[sec].specialdata = Some(id);
                }
                2 => {
                    let type_ = r.i32();
                    let crush = r.i32();
                    let sector = r.i32() as usize;
                    let direction = r.i32();
                    let newspecial = r.i32();
                    let texture = r.i16();
                    let floordestheight = r.i32();
                    let speed = r.i32();
                    let f = Floor { type_, crush, sector, direction, newspecial, texture, floordestheight, speed };
                    let id = self.add_mover(Mover::Floor(f));
                    self.level.sectors[sector].specialdata = Some(id);
                }
                3 => {
                    let p = Plat {
                        sector: r.i32() as usize,
                        speed: r.i32(),
                        low: r.i32(),
                        high: r.i32(),
                        wait: r.i32(),
                        count: r.i32(),
                        status: r.i32(),
                        oldstatus: r.i32(),
                        crush: r.i32(),
                        tag: r.i32(),
                        type_: r.i32(),
                    };
                    let sec = p.sector;
                    let id = self.add_mover(Mover::Plat(p));
                    self.level.sectors[sec].specialdata = Some(id);
                    if let Some(slot) = self.activeplats.iter().position(|x| x.is_none()) {
                        self.activeplats[slot] = Some(id);
                    } else {
                        crate::fatal("P_AddActivePlat: no more plats!");
                    }
                }
                4 => {
                    let f = LightFlash {
                        sector: r.i32() as usize,
                        count: r.i32(),
                        maxlight: r.i32(),
                        minlight: r.i32(),
                        maxtime: r.i32(),
                        mintime: r.i32(),
                    };
                    self.add_mover(Mover::Flash(f));
                }
                5 => {
                    let s = Strobe {
                        sector: r.i32() as usize,
                        count: r.i32(),
                        minlight: r.i32(),
                        maxlight: r.i32(),
                        darktime: r.i32(),
                        brighttime: r.i32(),
                    };
                    self.add_mover(Mover::Strobe(s));
                }
                6 => {
                    let g = Glow { sector: r.i32() as usize, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() };
                    self.add_mover(Mover::Glow(g));
                }
                _ => crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass)),
            }
        }
        if r.u8() != 0x1d {
            crate::fatal("Bad savegame");
        }
    }
}
