//! Saved games (12 §4-6).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;

const SAVEGAMESIZE: usize = 0x2C000;

struct W { b: Vec<u8> }
impl W {
    fn pad(&mut self) { while self.b.len() % 4 != 0 { self.b.push(0); } }
    fn i32(&mut self, v: i32) { self.b.extend_from_slice(&v.to_le_bytes()); }
    fn i16(&mut self, v: i32) { self.b.extend_from_slice(&(v as i16).to_le_bytes()); }
    fn u8(&mut self, v: u8) { self.b.push(v); }
    fn zeros(&mut self, n: usize) { for _ in 0..n { self.b.push(0); } }
}

struct R<'a> { b: &'a [u8], p: usize }
impl<'a> R<'a> {
    fn need(&self, n: usize) { if self.p + n > self.b.len() { fatal("Bad savegame"); } }
    fn pad(&mut self) { while self.p % 4 != 0 { self.p += 1; } }
    fn i32(&mut self) -> i32 { self.need(4); let v = i32::from_le_bytes([self.b[self.p], self.b[self.p + 1], self.b[self.p + 2], self.b[self.p + 3]]); self.p += 4; v }
    fn i16(&mut self) -> i32 { self.need(2); let v = i16::from_le_bytes([self.b[self.p], self.b[self.p + 1]]) as i32; self.p += 2; v }
    fn u8(&mut self) -> u8 { self.need(1); let v = self.b[self.p]; self.p += 1; v }
    fn skip(&mut self, n: usize) { self.need(n); self.p += n; }
}

impl Game {
    pub fn save_path(&self, slot: i32) -> String {
        format!("{}/doomsav{}.dsg", self.savedir, slot)
    }

    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W { b: Vec::new() };
        let mut desc = self.savedescription.clone().into_bytes();
        if desc.is_empty() { desc = b"NET GAME".to_vec(); }
        desc.resize(24, 0);
        w.b.extend_from_slice(&desc);
        let mut ver = b"version 109".to_vec();
        ver.resize(16, 0);
        w.b.extend_from_slice(&ver);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS { w.u8(self.playeringame[i] as u8); }
        w.u8((self.leveltime >> 16) as u8);
        w.u8((self.leveltime >> 8) as u8);
        w.u8(self.leveltime as u8);
        // players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            w.pad();
            let p = self.players[i].clone();
            w.i32(0);
            w.i32(p.playerstate);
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
            for v in p.powers { w.i32(v); }
            for v in p.cards { w.i32(v as i32); }
            w.i32(p.backpack as i32);
            for v in p.frags { w.i32(v); }
            w.i32(p.readyweapon);
            w.i32(p.pendingweapon);
            for v in p.weaponowned { w.i32(v as i32); }
            for v in p.ammo { w.i32(v); }
            for v in p.maxammo { w.i32(v); }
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
            for ps in p.psprites { w.i32(ps.state.max(0)); w.i32(ps.tics); w.i32(ps.sx); w.i32(ps.sy); }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in &self.sectors {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for (li, l) in self.lines.iter().enumerate() {
            let mapped = self.r.mapped_lines.get(li).copied().unwrap_or(false);
            w.i16(l.flags | if mapped { 256 } else { 0 });
            w.i16(l.special);
            w.i16(l.tag);
            for j in 0..2 {
                if l.sidenum[j] == -1 { continue; }
                let si = &self.sides[l.sidenum[j] as usize];
                w.i16(si.textureoffset >> FRACBITS);
                w.i16(si.rowoffset >> FRACBITS);
                w.i16(si.toptexture);
                w.i16(si.bottomtexture);
                w.i16(si.midtexture);
            }
        }
        // objects
        let thinkers = self.thinkers.clone();
        for t in &thinkers {
            if let Thinker::Mobj(id) = *t {
                let m = self.mobjs[id].clone();
                w.u8(1);
                w.pad();
                w.zeros(12);
                w.i32(m.x); w.i32(m.y); w.i32(m.z);
                w.zeros(8);
                w.i32(m.angle as i32);
                w.i32(m.sprite);
                w.i32(m.frame);
                w.zeros(20);
                w.i32(m.radius); w.i32(m.height);
                w.i32(m.momx); w.i32(m.momy); w.i32(m.momz);
                w.i32(0);
                w.i32(m.type_);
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
                w.i32(m.player.map_or(0, |p| p as i32 + 1));
                w.i32(m.lastlook);
                let sp = m.spawnpoint;
                for v in [sp.x, sp.y, sp.angle, sp.type_, sp.options] { w.i16(v as i32); }
                w.i32(0);
            }
        }
        w.u8(0);
        // movers
        for t in &thinkers {
            let idx = match *t { Thinker::Mover(i) => i, _ => continue };
            let running = |stasis: bool| (!stasis) as i32;
            match self.movers[idx].clone() {
                Mover::Ceiling(c) => {
                    let paused = c.direction == 0 && self.activeceilings.contains(&Some(idx));
                    w.u8(0); w.pad(); w.zeros(8); w.i32(running(paused));
                    for v in [c.type_, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] { w.i32(v); }
                }
                Mover::Door(d) => {
                    w.u8(1); w.pad(); w.zeros(8); w.i32(1);
                    for v in [d.type_, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] { w.i32(v); }
                }
                Mover::Floor(f) => {
                    w.u8(2); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.type_, f.crush, f.sector as i32, f.direction, f.newspecial] { w.i32(v); }
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if self.mover_stasis[idx] { continue; }
                    w.u8(3); w.pad(); w.zeros(8); w.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.type_] { w.i32(v); }
                }
                Mover::Flash(f) => {
                    w.u8(4); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] { w.i32(v); }
                }
                Mover::Strobe(s) => {
                    w.u8(5); w.pad(); w.zeros(8); w.i32(1);
                    for v in [s.sector as i32, s.count, s.minlight, s.maxlight, s.darktime, s.brighttime] { w.i32(v); }
                }
                Mover::Glow(g) => {
                    w.u8(6); w.pad(); w.zeros(8); w.i32(1);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] { w.i32(v); }
                }
                Mover::Fire(_) => {}
            }
        }
        w.u8(7);
        w.u8(0x1d);
        if w.b.len() > SAVEGAMESIZE { fatal("Savegame buffer overrun"); }
        let path = self.save_path(self.savegameslot);
        if let Err(e) = std::fs::write(&path, &w.b) { eprintln!("could not write {}: {}", path, e); }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.txt(T_GAME_SAVED));
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.save_path(self.loadgame_slot);
        let data = match std::fs::read(&path) { Ok(d) => d, Err(_) => fatal(&format!("Couldn't read file {}", path)) };
        if data.len() < 50 { fatal("Bad savegame"); }
        let mut ver = b"version 109".to_vec();
        ver.resize(16, 0);
        if data[24..40] != ver[..] { return; }
        let mut r = R { b: &data, p: 40 };
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..MAXPLAYERS { self.playeringame[i] = r.u8() != 0; }
        // the skill of the file is in force before the new game starts (12 §6.2)
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        let a = r.u8() as i32;
        let b = r.u8() as i32;
        let c = r.u8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        // players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            r.pad();
            let p = &mut self.players[i];
            r.skip(4);
            p.playerstate = r.i32();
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
            for k in 0..NUMPOWERS { p.powers[k] = r.i32(); }
            for k in 0..6 { p.cards[k] = r.i32() != 0; }
            p.backpack = r.i32() != 0;
            for k in 0..MAXPLAYERS { p.frags[k] = r.i32(); }
            p.readyweapon = r.i32();
            p.pendingweapon = r.i32();
            for k in 0..NUMWEAPONS { p.weaponowned[k] = r.i32() != 0; }
            for k in 0..NUMAMMO { p.ammo[k] = r.i32(); }
            for k in 0..NUMAMMO { p.maxammo[k] = r.i32(); }
            p.attackdown = r.i32() != 0;
            p.usedown = r.i32() != 0;
            p.cheats = r.i32();
            p.refire = r.i32();
            p.killcount = r.i32();
            p.itemcount = r.i32();
            p.secretcount = r.i32();
            r.skip(4);
            p.damagecount = r.i32();
            p.bonuscount = r.i32();
            r.skip(4);
            p.extralight = r.i32();
            p.fixedcolormap = r.i32();
            p.colormap = r.i32();
            for k in 0..2 {
                let st = r.i32();
                p.psprites[k].state = st;
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            p.mo = None;
            p.attacker = None;
            p.message = None;
        }
        // map
        for s in 0..self.sectors.len() {
            let fh = r.i16();
            let ch = r.i16();
            let sec = &mut self.sectors[s];
            sec.floorheight = fh << FRACBITS;
            sec.ceilingheight = ch << FRACBITS;
            sec.floorpic = r.i16();
            sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16();
            sec.special = r.i16();
            sec.tag = r.i16();
            sec.specialdata = None;
            sec.soundtarget = None;
        }
        for l in 0..self.lines.len() {
            self.lines[l].flags = r.i16();
            self.lines[l].special = r.i16();
            self.lines[l].tag = r.i16();
            for j in 0..2 {
                let sn = self.lines[l].sidenum[j];
                if sn == -1 { continue; }
                let si = &mut self.sides[sn as usize];
                si.textureoffset = r.i16() << FRACBITS;
                si.rowoffset = r.i16() << FRACBITS;
                si.toptexture = r.i16();
                si.bottomtexture = r.i16();
                si.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        let thinkers = std::mem::take(&mut self.thinkers);
        self.thinkers = thinkers.clone();
        for t in &thinkers {
            if let Thinker::Mobj(id) = *t { if !self.mobjs[id].removed { self.remove_mobj(id); } }
        }
        self.thinkers.clear();
        for i in 0..self.mover_thinker.len() { self.mover_thinker[i] = NIL; }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        for s in self.sectors.iter_mut() { s.soundtraversed = 0; }
        // objects
        loop {
            let tclass = r.u8();
            if tclass == 0 { break; }
            if tclass != 1 { fatal(&format!("Unknown tclass {} in savegame", tclass)); }
            r.pad();
            r.skip(12);
            let x = r.i32();
            let y = r.i32();
            let z = r.i32();
            r.skip(8);
            let angle = r.i32() as u32;
            let sprite = r.i32();
            let frame = r.i32();
            r.skip(20);
            let radius = r.i32();
            let height = r.i32();
            let momx = r.i32();
            let momy = r.i32();
            let momz = r.i32();
            r.skip(4);
            let type_ = r.i32();
            r.skip(4);
            let tics = r.i32();
            let state = r.i32();
            let flags = r.i32();
            let health = r.i32();
            let movedir = r.i32();
            let movecount = r.i32();
            r.skip(4);
            let reactiontime = r.i32();
            let threshold = r.i32();
            let player = r.i32();
            let lastlook = r.i32();
            let sp = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, type_: r.i16() as i16, options: r.i16() as i16 };
            r.skip(4);
            let m = Mobj {
                x, y, z, snext: NIL, sprev: NIL, angle, sprite, frame, bnext: NIL, bprev: NIL, subsector: 0,
                floorz: 0, ceilingz: 0, radius, height, momx, momy, momz, type_, tics, state, flags, health,
                movedir, movecount, target: None, reactiontime, threshold,
                player: if player > 0 { Some(player as usize - 1) } else { None },
                lastlook, spawnpoint: sp, tracer: None, removed: false, validcount: 0,
            };
            let id = self.new_mobj_id(m);
            self.set_thing_position(id);
            let sec = self.sector_of(id);
            self.mobjs[id].floorz = self.sectors[sec].floorheight;
            self.mobjs[id].ceilingz = self.sectors[sec].ceilingheight;
            self.add_thinker(Thinker::Mobj(id));
            if player > 0 {
                let pn = (player - 1) as usize;
                if pn < MAXPLAYERS { self.players[pn].mo = Some(id); }
            }
        }
        // movers
        loop {
            let tclass = r.u8();
            if tclass == 7 { break; }
            if tclass > 6 { fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass)); }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            match tclass {
                0 => {
                    let mut c = Ceiling::default();
                    c.type_ = r.i32(); c.sector = r.i32() as usize; c.bottomheight = r.i32(); c.topheight = r.i32(); c.speed = r.i32();
                    c.crush = r.i32(); c.direction = r.i32(); c.tag = r.i32(); c.olddirection = r.i32();
                    let sec = c.sector;
                    let idx = self.add_mover(Mover::Ceiling(c));
                    self.sectors[sec].specialdata = Some(idx);
                    let _ = running;
                    if let Some(slot) = self.activeceilings.iter().position(|a| a.is_none()) { self.activeceilings[slot] = Some(idx); }
                }
                1 => {
                    let mut d = Door::default();
                    d.type_ = r.i32(); d.sector = r.i32() as usize; d.topheight = r.i32(); d.speed = r.i32(); d.direction = r.i32();
                    d.topwait = r.i32(); d.topcountdown = r.i32();
                    let sec = d.sector;
                    let idx = self.add_mover(Mover::Door(d));
                    self.sectors[sec].specialdata = Some(idx);
                }
                2 => {
                    let mut f = Floor::default();
                    f.type_ = r.i32(); f.crush = r.i32(); f.sector = r.i32() as usize; f.direction = r.i32(); f.newspecial = r.i32();
                    f.texture = r.i16(); f.floordestheight = r.i32(); f.speed = r.i32();
                    let sec = f.sector;
                    let idx = self.add_mover(Mover::Floor(f));
                    self.sectors[sec].specialdata = Some(idx);
                }
                3 => {
                    let mut p = Plat::default();
                    p.sector = r.i32() as usize; p.speed = r.i32(); p.low = r.i32(); p.high = r.i32(); p.wait = r.i32(); p.count = r.i32();
                    p.status = r.i32(); p.oldstatus = r.i32(); p.crush = r.i32(); p.tag = r.i32(); p.type_ = r.i32();
                    let sec = p.sector;
                    let idx = self.add_mover(Mover::Plat(p));
                    self.sectors[sec].specialdata = Some(idx);
                    if !running { self.mover_stasis[idx] = true; }
                    match self.activeplats.iter().position(|a| a.is_none()) {
                        Some(slot) => self.activeplats[slot] = Some(idx),
                        None => fatal("P_AddActivePlat: no more plats!"),
                    }
                }
                4 => {
                    let f = LightFlash { sector: r.i32() as usize, count: r.i32(), maxlight: r.i32(), minlight: r.i32(), maxtime: r.i32(), mintime: r.i32() };
                    self.add_mover(Mover::Flash(f));
                }
                5 => {
                    let s = Strobe { sector: r.i32() as usize, count: r.i32(), minlight: r.i32(), maxlight: r.i32(), darktime: r.i32(), brighttime: r.i32() };
                    self.add_mover(Mover::Strobe(s));
                }
                _ => {
                    let g = Glow { sector: r.i32() as usize, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() };
                    self.add_mover(Mover::Glow(g));
                }
            }
        }
        if r.u8() != 0x1d { fatal("Bad savegame"); }
        if self.automapactive { self.am_stop(); }
    }
}
