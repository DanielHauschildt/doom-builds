//! Saved games (chapter 12 §4-6, VARIANT §9).
use super::*;
use super::ceilings::*;
use super::doors::*;
use super::floors::*;
use super::lights::*;
use super::plats::*;

const SAVEGAMESIZE: usize = 0x2c000;

struct W { b: Vec<u8> }
impl W {
    fn u8(&mut self, v: u8) { self.b.push(v); }
    fn i16(&mut self, v: i32) { self.b.extend_from_slice(&(v as i16).to_le_bytes()); }
    fn i32(&mut self, v: i32) { self.b.extend_from_slice(&v.to_le_bytes()); }
    fn pad(&mut self) { while self.b.len() % 4 != 0 { self.b.push(0); } }
    fn zeros(&mut self, n: usize) { for _ in 0..n { self.b.push(0); } }
}

struct R<'a> { b: &'a [u8], p: usize }
impl<'a> R<'a> {
    fn u8(&mut self) -> u8 { let v = *self.b.get(self.p).unwrap_or_else(|| crate::fatal("Bad savegame")); self.p += 1; v }
    fn i16(&mut self) -> i32 { let v = self.u8() as u16 | (self.u8() as u16) << 8; v as i16 as i32 }
    fn i32(&mut self) -> i32 { let mut v = 0u32; for i in 0..4 { v |= (self.u8() as u32) << (8 * i); } v as i32 }
    fn pad(&mut self) { while self.p % 4 != 0 { self.p += 1; } }
    fn skip(&mut self, n: usize) { self.p += n; }
}

pub fn save_path(dir: &str, slot: i32) -> String { format!("{}/doomsav{}.dsg", dir, slot) }

impl Game {
    /// Reads the description of a saved game for the menu.
    pub fn save_description(&self, slot: i32) -> Option<String> {
        let b = std::fs::read(save_path(&self.savedir, slot)).ok()?;
        if b.len() < 24 { return None; }
        let end = b[..24].iter().position(|&c| c == 0).unwrap_or(24);
        Some(String::from_utf8_lossy(&b[..end]).into_owned())
    }

    pub fn load_game(&mut self, slot: i32) {
        self.loadgameslot = slot;
        self.gameaction = GameAction::LoadGame;
    }

    /// The menu or a command asks to save: the next command carries the save button.
    pub fn request_save(&mut self, slot: i32, description: &str) {
        self.savegameslot = slot;
        self.savedescription = description.to_string();
        self.sendsave = true;
    }

    pub(super) fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W { b: Vec::new() };
        let mut d = self.savedescription.as_bytes().to_vec();
        d.resize(24, 0);
        w.b.extend_from_slice(&d);
        let mut v = b"version 109".to_vec();
        v.resize(16, 0);
        w.b.extend_from_slice(&v);
        w.u8(self.skill as u8);
        w.u8(self.episode as u8);
        w.u8(self.map as u8);
        for i in 0..4 { w.u8(self.playeringame[i] as u8); }
        w.u8((self.leveltime >> 16) as u8);
        w.u8((self.leveltime >> 8) as u8);
        w.u8(self.leveltime as u8);
        // players
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            w.pad();
            let p = &self.players[i];
            w.i32(0);
            w.i32(match p.playerstate { PlayerState::Live => 0, PlayerState::Dead => 1, PlayerState::Reborn => 2 });
            w.u8(p.cmd.forwardmove as u8); w.u8(p.cmd.sidemove as u8); w.i16(p.cmd.angleturn as i32); w.i16(p.cmd.consistancy as i32); w.u8(p.cmd.chatchar); w.u8(p.cmd.buttons);
            w.i32(p.viewz); w.i32(p.viewheight); w.i32(p.deltaviewheight); w.i32(p.bob);
            w.i32(p.health); w.i32(p.armorpoints); w.i32(p.armortype);
            for k in 0..6 { w.i32(p.powers[k]); }
            for k in 0..6 { w.i32(p.cards[k] as i32); }
            w.i32(p.backpack as i32);
            for k in 0..4 { w.i32(p.frags[k]); }
            w.i32(p.readyweapon as i32); w.i32(p.pendingweapon as i32);
            for k in 0..9 { w.i32(p.weaponowned[k] as i32); }
            for k in 0..4 { w.i32(p.ammo[k]); }
            for k in 0..4 { w.i32(p.maxammo[k]); }
            w.i32(p.attackdown as i32); w.i32(p.usedown as i32);
            w.i32(p.cheats); w.i32(p.refire);
            w.i32(p.killcount); w.i32(p.itemcount); w.i32(p.secretcount);
            w.i32(p.possess_time);
            w.i32(p.damagecount); w.i32(p.bonuscount);
            w.i32(p.possessdown as i32);
            w.i32(p.extralight); w.i32(p.fixedcolormap); w.i32(p.colormap);
            for k in 0..2 {
                let ps = p.psprites[k];
                w.i32(ps.state.map(|s| s as i32).unwrap_or(0)); w.i32(ps.tics); w.i32(ps.sx); w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in &self.level.m.sectors[..self.level.m.numsectors] {
            w.i16(s.floorheight >> 16); w.i16(s.ceilingheight >> 16); w.i16(s.floorpic); w.i16(s.ceilingpic);
            w.i16(s.lightlevel); w.i16(s.special); w.i16(s.tag);
        }
        for l in &self.level.m.lines {
            w.i16(l.flags); w.i16(l.special); w.i16(l.tag);
            for k in 0..2 {
                if l.sidenum[k] == -1 { continue; }
                let si = &self.level.m.sides[l.sidenum[k] as usize];
                w.i16(si.textureoffset >> 16); w.i16(si.rowoffset >> 16);
                w.i16(si.toptexture); w.i16(si.bottomtexture); w.i16(si.midtexture);
            }
        }
        // objects
        for t in &self.level.thinkers {
            let Thinker::Mobj(id) = *t else { continue };
            let m = &self.level.mobjs[id];
            if m.removed { continue; }
            w.u8(1);
            w.pad();
            w.zeros(12);
            w.i32(m.x); w.i32(m.y); w.i32(m.z);
            w.zeros(8);
            w.i32(m.angle as i32); w.i32(m.sprite); w.i32(m.frame);
            w.zeros(20);
            w.i32(m.radius); w.i32(m.height); w.i32(m.momx); w.i32(m.momy); w.i32(m.momz);
            w.i32(0);
            w.i32(m.kind as i32);
            w.i32(m.possessor.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(m.tics); w.i32(m.state as i32); w.i32(m.flags as i32); w.i32(m.health);
            w.i32(m.movedir); w.i32(m.movecount);
            w.i32(0);
            w.i32(m.reactiontime); w.i32(m.threshold);
            w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(m.lastlook);
            let sp = m.spawnpoint;
            w.i16(sp.x as i32); w.i16(sp.y as i32); w.i16(sp.angle as i32); w.i16(sp.kind as i32); w.i16(sp.options as i32);
            w.i32(0);
        }
        w.u8(0);
        // movers
        for t in &self.level.thinkers {
            let Thinker::Mover(idx) = *t else { continue };
            let Some(mv) = &self.level.movers[idx] else { continue };
            match mv {
                Mover::Ceiling(c) => {
                    w.u8(0); w.pad(); w.zeros(8);
                    w.i32((c.direction != 0) as i32);
                    w.i32(c.kind as i32); w.i32(c.sector as i32); w.i32(c.bottomheight); w.i32(c.topheight); w.i32(c.speed);
                    w.i32(c.crush); w.i32(c.direction); w.i32(c.tag); w.i32(c.olddirection);
                }
                Mover::Door(d) => {
                    w.u8(1); w.pad(); w.zeros(8); w.i32(1);
                    w.i32(d.kind as i32); w.i32(d.sector as i32); w.i32(d.topheight); w.i32(d.speed); w.i32(d.direction); w.i32(d.topwait); w.i32(d.topcountdown);
                }
                Mover::Floor(f) => {
                    w.u8(2); w.pad(); w.zeros(8); w.i32(1);
                    w.i32(f.kind as i32); w.i32(f.crush); w.i32(f.sector as i32); w.i32(f.direction); w.i32(f.newspecial);
                    w.i16(f.texture); w.i32(f.floordestheight); w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if p.status == 3 { continue; }
                    w.u8(3); w.pad(); w.zeros(8); w.i32(1);
                    w.i32(p.sector as i32); w.i32(p.speed); w.i32(p.low); w.i32(p.high); w.i32(p.wait); w.i32(p.count);
                    w.i32(p.status); w.i32(p.oldstatus); w.i32(p.crush); w.i32(p.tag); w.i32(p.kind as i32);
                }
                Mover::Flash(l) => {
                    w.u8(4); w.pad(); w.zeros(8); w.i32(1);
                    w.i32(l.sector as i32); w.i32(l.count); w.i32(l.maxlight); w.i32(l.minlight); w.i32(l.maxtime); w.i32(l.mintime);
                }
                Mover::Strobe(l) => {
                    w.u8(5); w.pad(); w.zeros(8); w.i32(1);
                    w.i32(l.sector as i32); w.i32(l.count); w.i32(l.minlight); w.i32(l.maxlight); w.i32(l.darktime); w.i32(l.brighttime);
                }
                Mover::Glow(l) => {
                    w.u8(6); w.pad(); w.zeros(8); w.i32(1);
                    w.i32(l.sector as i32); w.i32(l.minlight); w.i32(l.maxlight); w.i32(l.direction);
                }
                Mover::Fire(_) => {}
            }
        }
        w.u8(7);
        w.u8(0x1d);
        if w.b.len() > SAVEGAMESIZE { crate::fatal("Savegame buffer overrun"); }
        let path = save_path(&self.savedir, self.savegameslot);
        crate::evlog!("EV save lt {} time {} host {:?}", self.leveltime, self.players[0].possess_time, self.players[0].host.map(|h| (self.level.mobjs[h].x, self.level.mobjs[h].y, self.level.mobjs[h].health)));
        if let Err(e) = std::fs::write(&path, &w.b) { eprintln!("could not write {}: {}", path, e); }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        let t = self.info.text("game saved").to_string();
        self.set_message(cp, &t);
    }

    pub(super) fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = save_path(&self.savedir, self.loadgameslot);
        let b = match std::fs::read(&path) { Ok(b) => b, Err(_) => crate::fatal(&format!("Couldn't read file {}", path)) };
        if b.len() < 50 { return; }
        let mut v = b"version 109".to_vec();
        v.resize(16, 0);
        if b[24..40] != v[..] { return; }
        let mut r = R { b: &b, p: 40 };
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..4 { self.playeringame[i] = r.u8() != 0; }
        self.init_new(skill, episode, map);
        let a = r.u8() as i32; let bb = r.u8() as i32; let c = r.u8() as i32;
        self.leveltime = (a << 16) + (bb << 8) + c;
        // players
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            r.pad();
            let mut p = Player::default();
            r.i32();
            p.playerstate = match r.i32() { 1 => PlayerState::Dead, 2 => PlayerState::Reborn, _ => PlayerState::Live };
            p.cmd.forwardmove = r.u8() as i8; p.cmd.sidemove = r.u8() as i8; p.cmd.angleturn = r.i16() as i16; p.cmd.consistancy = r.i16() as i16; p.cmd.chatchar = r.u8(); p.cmd.buttons = r.u8();
            p.viewz = r.i32(); p.viewheight = r.i32(); p.deltaviewheight = r.i32(); p.bob = r.i32();
            p.health = r.i32(); p.armorpoints = r.i32(); p.armortype = r.i32();
            for k in 0..6 { p.powers[k] = r.i32(); }
            for k in 0..6 { p.cards[k] = r.i32() != 0; }
            p.backpack = r.i32() != 0;
            for k in 0..4 { p.frags[k] = r.i32(); }
            p.readyweapon = r.i32() as usize; p.pendingweapon = r.i32() as usize;
            for k in 0..9 { p.weaponowned[k] = r.i32() != 0; }
            for k in 0..4 { p.ammo[k] = r.i32(); }
            for k in 0..4 { p.maxammo[k] = r.i32(); }
            p.attackdown = r.i32() != 0; p.usedown = r.i32() != 0;
            p.cheats = r.i32(); p.refire = r.i32();
            p.killcount = r.i32(); p.itemcount = r.i32(); p.secretcount = r.i32();
            p.possess_time = r.i32();
            p.damagecount = r.i32(); p.bonuscount = r.i32();
            p.possessdown = r.i32() != 0;
            p.extralight = r.i32(); p.fixedcolormap = r.i32(); p.colormap = r.i32();
            for k in 0..2 {
                let s = r.i32();
                p.psprites[k].state = if s > 0 && (s as usize) < self.info.states.len() { Some(s as usize) } else { None };
                p.psprites[k].tics = r.i32(); p.psprites[k].sx = r.i32(); p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            p.turbo_mark = self.players[i].turbo_mark;
            self.players[i] = p;
        }
        // map
        let ns = self.level.m.numsectors;
        for s in 0..ns {
            let sec = &mut self.level.m.sectors[s];
            sec.floorheight = r.i16() << 16; sec.ceilingheight = r.i16() << 16;
            sec.floorpic = r.i16(); sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16(); sec.special = r.i16(); sec.tag = r.i16();
            sec.specialdata = None; sec.soundtarget = None; sec.soundtraversed = 0;
        }
        for li in 0..self.level.m.lines.len() {
            let l = &mut self.level.m.lines[li];
            l.flags = r.i16(); l.special = r.i16(); l.tag = r.i16();
            let sn = l.sidenum;
            for k in 0..2 {
                if sn[k] == -1 { continue; }
                let si = &mut self.level.m.sides[sn[k] as usize];
                si.textureoffset = r.i16() << 16; si.rowoffset = r.i16() << 16;
                si.toptexture = r.i16(); si.bottomtexture = r.i16(); si.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        for p in 0..4 { self.players[p].mo = None; self.players[p].host = None; }
        let n = self.level.thinkers.len();
        for t in 0..n {
            match self.level.thinkers[t] {
                Thinker::Mobj(id) => { if !self.level.mobjs[id].removed { self.level.mobjs[id].possessor = None; self.remove_mobj(id); } }
                Thinker::Mover(m) => { self.level.movers[m] = None; self.level.thinkers[t] = Thinker::Removed; }
                Thinker::Removed => {}
            }
        }
        self.level.thinkers.clear();
        self.level.activeceilings = [None; 30];
        self.level.activeplats = [None; 30];
        // objects
        loop {
            let tclass = r.u8();
            match tclass {
                0 => break,
                1 => {
                    r.pad();
                    let base = r.p;
                    let mut m = Mobj::default();
                    r.skip(12);
                    m.x = r.i32(); m.y = r.i32(); m.z = r.i32();
                    r.skip(8);
                    m.angle = r.i32() as u32; m.sprite = r.i32(); m.frame = r.i32();
                    r.skip(20);
                    m.radius = r.i32(); m.height = r.i32(); m.momx = r.i32(); m.momy = r.i32(); m.momz = r.i32();
                    r.skip(4);
                    m.kind = r.i32() as usize;
                    let possessor = r.i32();
                    m.tics = r.i32(); m.state = r.i32() as usize; m.flags = r.i32() as u32; m.health = r.i32();
                    m.movedir = r.i32(); m.movecount = r.i32();
                    r.skip(4);
                    m.reactiontime = r.i32(); m.threshold = r.i32();
                    let pl = r.i32();
                    m.lastlook = r.i32();
                    m.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, kind: r.i16() as i16, options: r.i16() as i16 };
                    r.skip(4);
                    debug_assert_eq!(r.p - base, 154);
                    if m.kind >= self.info.things.len() || m.state >= self.info.states.len() { crate::fatal("Unknown tclass in savegame"); }
                    m.snext = NONE; m.sprev = NONE; m.bnext = NONE; m.bprev = NONE;
                    m.target = None; m.tracer = None;
                    m.player = if pl > 0 && pl <= 4 { Some(pl as usize - 1) } else { None };
                    m.possessor = if possessor > 0 && possessor <= 4 { Some(possessor as usize - 1) } else { None };
                    let id = self.level.mobjs.len();
                    m.thinker = self.level.thinkers.len();
                    self.level.mobjs.push(m);
                    self.level.thinkers.push(Thinker::Mobj(id));
                    self.set_thing_position(id);
                    let ss = self.level.mobjs[id].subsector;
                    let sec = self.level.m.subsectors[ss].sector;
                    let (f, c) = (self.level.m.sectors[sec].floorheight, self.level.m.sectors[sec].ceilingheight);
                    self.level.mobjs[id].floorz = f;
                    self.level.mobjs[id].ceilingz = c;
                    if let Some(p) = self.level.mobjs[id].player { self.players[p].mo = Some(id); }
                    if let Some(p) = self.level.mobjs[id].possessor { self.players[p].host = Some(id); }
                }
                _ => crate::fatal(&format!("Unknown tclass {} in savegame", tclass)),
            }
        }
        // variant fix-ups (VARIANT §9)
        for p in 0..4 {
            if self.players[p].possess_time != 0 && self.players[p].host.is_none() { self.players[p].possess_time = 0; }
            if self.players[p].possess_time == 0 {
                if let Some(h) = self.players[p].host { self.level.mobjs[h].possessor = None; }
                self.players[p].host = None;
            }
        }
        for id in 0..self.level.mobjs.len() {
            if let Some(p) = self.level.mobjs[id].possessor {
                if self.players[p].host != Some(id) { self.level.mobjs[id].possessor = None; }
            }
        }
        // movers
        loop {
            let tclass = r.u8();
            if tclass == 7 { break; }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            let _ = running;
            match tclass {
                0 => {
                    let c = Ceiling { kind: CeilingType::from_i32(r.i32()), sector: r.i32() as usize, bottomheight: r.i32(), topheight: r.i32(), speed: r.i32(), crush: r.i32(), direction: r.i32(), tag: r.i32(), olddirection: r.i32() };
                    let s = c.sector;
                    let idx = self.add_mover(Mover::Ceiling(c));
                    self.level.m.sectors[s].specialdata = Some(idx);
                    if let Some(slot) = self.level.activeceilings.iter().position(|x| x.is_none()) { self.level.activeceilings[slot] = Some(idx); }
                }
                1 => {
                    let d = Door { kind: DoorType::from_i32(r.i32()), sector: r.i32() as usize, topheight: r.i32(), speed: r.i32(), direction: r.i32(), topwait: r.i32(), topcountdown: r.i32() };
                    let s = d.sector;
                    let idx = self.add_mover(Mover::Door(d));
                    self.level.m.sectors[s].specialdata = Some(idx);
                }
                2 => {
                    let kind = FloorType::from_i32(r.i32());
                    let crush = r.i32(); let sector = r.i32() as usize; let direction = r.i32(); let newspecial = r.i32();
                    let texture = r.i16(); let floordestheight = r.i32(); let speed = r.i32();
                    let f = Floor { kind, crush, sector, direction, newspecial, texture, floordestheight, speed };
                    let idx = self.add_mover(Mover::Floor(f));
                    self.level.m.sectors[sector].specialdata = Some(idx);
                }
                3 => {
                    let p = Plat { sector: r.i32() as usize, speed: r.i32(), low: r.i32(), high: r.i32(), wait: r.i32(), count: r.i32(), status: r.i32(), oldstatus: r.i32(), crush: r.i32(), tag: r.i32(), kind: PlatType::from_i32(r.i32()) };
                    let s = p.sector;
                    let idx = self.add_mover(Mover::Plat(p));
                    self.level.m.sectors[s].specialdata = Some(idx);
                    match self.level.activeplats.iter().position(|x| x.is_none()) {
                        Some(slot) => self.level.activeplats[slot] = Some(idx),
                        None => crate::fatal("P_AddActivePlat: no more plats!"),
                    }
                }
                4 => {
                    let l = LightFlash { sector: r.i32() as usize, count: r.i32(), maxlight: r.i32(), minlight: r.i32(), maxtime: r.i32(), mintime: r.i32() };
                    self.add_mover(Mover::Flash(l));
                }
                5 => {
                    let l = Strobe { sector: r.i32() as usize, count: r.i32(), minlight: r.i32(), maxlight: r.i32(), darktime: r.i32(), brighttime: r.i32() };
                    self.add_mover(Mover::Strobe(l));
                }
                6 => {
                    let l = Glow { sector: r.i32() as usize, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() };
                    self.add_mover(Mover::Glow(l));
                }
                _ => crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass)),
            }
        }
        if r.u8() != 0x1d { crate::fatal("Bad savegame"); }
        crate::evlog!("EV load lt {} time {} host {:?}", self.leveltime, self.players[0].possess_time, self.players[0].host.map(|h| (self.level.mobjs[h].x, self.level.mobjs[h].y, self.level.mobjs[h].health)));
    }
}
