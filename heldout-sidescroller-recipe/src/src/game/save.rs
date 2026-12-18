//! Saved games (chapter 12 §4-§6, VARIANT §8).
use super::*;
use super::movers::PS_STASIS;

pub const SAVE_VERSION: &str = "version 111";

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
    fn u8(&mut self) -> u8 { let v = self.b.get(self.p).copied().unwrap_or(0); self.p += 1; v }
    fn i16(&mut self) -> i32 { let v = i16::from_le_bytes([self.u8(), self.u8()]); v as i32 }
    fn i32(&mut self) -> i32 { i32::from_le_bytes([self.u8(), self.u8(), self.u8(), self.u8()]) }
    fn pad(&mut self) { while self.p % 4 != 0 { self.p += 1; } }
    fn skip(&mut self, n: usize) { self.p += n; }
}

impl Game {
    pub fn save_path(&self, slot: i32) -> std::path::PathBuf {
        let dir = if self.flow.savedir.is_empty() { ".".to_string() } else { self.flow.savedir.clone() };
        std::path::Path::new(&dir).join(format!("doomsav{}.dsg", slot))
    }

    /// The description stored in a slot, if the file exists.
    pub fn save_description(&self, slot: i32) -> Option<String> {
        let d = std::fs::read(self.save_path(slot)).ok()?;
        let n = d.len().min(24);
        let s: Vec<u8> = d[..n].iter().take_while(|&&c| c != 0).copied().collect();
        Some(String::from_utf8_lossy(&s).to_string())
    }

    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W { b: Vec::new() };
        let mut desc = self.flow.savedescription.clone().into_bytes();
        desc.resize(24, 0);
        w.b.extend_from_slice(&desc);
        let mut ver = SAVE_VERSION.as_bytes().to_vec();
        ver.resize(16, 0);
        w.b.extend_from_slice(&ver);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..4 { w.u8(self.playeringame[i] as u8); }
        w.u8(((self.leveltime >> 16) & 255) as u8);
        w.u8(((self.leveltime >> 8) & 255) as u8);
        w.u8((self.leveltime & 255) as u8);
        // players
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            w.pad();
            let p = &self.players[i];
            w.i32(0);
            w.i32(p.playerstate);
            w.u8(p.cmd.forwardmove as u8); w.u8(p.cmd.sidemove as u8);
            w.b.extend_from_slice(&p.cmd.angleturn.to_le_bytes());
            w.b.extend_from_slice(&p.cmd.consistancy.to_le_bytes());
            w.u8(p.cmd.chatchar); w.u8(p.cmd.buttons);
            w.i32(p.viewz); w.i32(p.viewheight); w.i32(p.deltaviewheight); w.i32(p.bob);
            w.i32(p.health); w.i32(p.armorpoints); w.i32(p.armortype);
            for k in 0..6 { w.i32(p.powers[k]); }
            for k in 0..6 { w.i32(p.cards[k] as i32); }
            w.i32(p.backpack as i32);
            for k in 0..4 { w.i32(p.frags[k]); }
            w.i32(p.readyweapon); w.i32(p.pendingweapon);
            for k in 0..9 { w.i32(p.weaponowned[k] as i32); }
            for k in 0..4 { w.i32(p.ammo[k]); }
            for k in 0..4 { w.i32(p.maxammo[k]); }
            w.i32(p.attackdown as i32); w.i32(p.usedown as i32); w.i32(p.cheats); w.i32(p.refire);
            w.i32(p.killcount); w.i32(p.itemcount); w.i32(p.secretcount);
            w.i32(0); w.i32(p.damagecount); w.i32(p.bonuscount); w.i32(0);
            w.i32(p.extralight); w.i32(p.fixedcolormap); w.i32(p.colormap);
            for k in 0..2 {
                let ps = &p.psprites[k];
                w.i32(ps.state.map(|s| s as i32).unwrap_or(0)); w.i32(ps.tics); w.i32(ps.sx); w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in &self.lv.sectors {
            w.i16(s.floorheight >> FRACBITS); w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic); w.i16(s.ceilingpic); w.i16(s.lightlevel); w.i16(s.special); w.i16(s.tag);
        }
        for l in &self.lv.lines {
            w.i16(l.flags); w.i16(l.special); w.i16(l.tag);
            for k in 0..2 {
                if l.sidenum[k] < 0 { continue; }
                let sd = &self.lv.sides[l.sidenum[k] as usize];
                w.i16(sd.textureoffset >> FRACBITS); w.i16(sd.rowoffset >> FRACBITS);
                w.i16(sd.toptexture); w.i16(sd.bottomtexture); w.i16(sd.midtexture);
            }
        }
        // objects
        for th in self.thinkers.clone() {
            let Th::Mobj(id) = th else { continue };
            let m = &self.mobjs[id];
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
            w.i32(m.typ as i32);
            w.i32(0);
            w.i32(m.tics); w.i32(m.state as i32); w.i32(m.flags); w.i32(m.health);
            w.i32(m.movedir); w.i32(m.movecount);
            w.i32(0);
            w.i32(m.reactiontime); w.i32(m.threshold);
            w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(m.lastlook);
            let sp = m.spawnpoint;
            w.i16(sp.x as i32); w.i16(sp.y as i32); w.i16(sp.angle as i32); w.i16(sp.typ as i32); w.i16(sp.options as i32);
            w.i32(0);
        }
        w.u8(0);
        // movers
        for th in self.thinkers.clone() {
            let Th::Mover(id) = th else { continue };
            if self.movers[id].removed { continue; }
            match &self.movers[id].m {
                Mover::Ceiling(c) => {
                    w.u8(0); w.pad(); w.zeros(8); w.i32(if c.direction == 0 { 0 } else { 1 });
                    for v in [c.typ, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] { w.i32(v); }
                }
                Mover::Door(d) => {
                    w.u8(1); w.pad(); w.zeros(8); w.i32(1);
                    for v in [d.typ, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] { w.i32(v); }
                }
                Mover::Floor(f) => {
                    w.u8(2); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.typ, f.crush, f.sector as i32, f.direction, f.newspecial] { w.i32(v); }
                    w.i16(f.texture);
                    w.i32(f.floordestheight); w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if p.status == PS_STASIS { continue; }
                    w.u8(3); w.pad(); w.zeros(8); w.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.typ] { w.i32(v); }
                }
                Mover::Flash(f) => {
                    w.u8(4); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] { w.i32(v); }
                }
                Mover::Strobe(f) => {
                    w.u8(5); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.sector as i32, f.count, f.minlight, f.maxlight, f.darktime, f.brighttime] { w.i32(v); }
                }
                Mover::Glow(g) => {
                    w.u8(6); w.pad(); w.zeros(8); w.i32(1);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] { w.i32(v); }
                }
                Mover::Fire(_) => {}
            }
        }
        w.u8(7);
        // VARIANT §8: the routes
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let p = &self.players[i];
            w.i32(p.rspeed); w.i32(p.rpos);
            w.u8(p.backward as u8); w.u8(p.jumpheld as u8); w.u8(p.route.leads as u8);
            w.i32(p.route.points.len() as i32);
            for &(x, y) in &p.route.points { w.i32(x); w.i32(y); }
        }
        w.u8(0x1d);
        if w.b.len() > 0x2c000 { crate::fatal("Savegame buffer overrun"); }
        let path = self.save_path(self.flow.savegame_slot);
        if let Err(e) = std::fs::write(&path, &w.b) { eprintln!("can't write {}: {}", path.display(), e); }
        self.flow.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("game saved"));
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.save_path(self.flow.loadgame_slot);
        let data = match std::fs::read(&path) { Ok(d) => d, Err(_) => crate::fatal(&format!("Couldn't read file {}", path.display())) };
        let mut r = R { b: &data, p: 24 };
        let ver: Vec<u8> = data.get(24..40).unwrap_or(&[]).iter().take_while(|&&c| c != 0).copied().collect();
        if ver != SAVE_VERSION.as_bytes() { return; }
        r.p = 40;
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..4 { self.playeringame[i] = r.u8() != 0; }
        // the skill of the file is already in force
        self.prev_skill_fast = skill;
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        let a = r.u8() as i32; let b = r.u8() as i32; let c = r.u8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        // players
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            r.pad();
            let route = std::mem::take(&mut self.players[i].route);
            let p = &mut self.players[i];
            r.skip(4);
            p.playerstate = r.i32();
            p.cmd.forwardmove = r.u8() as i8; p.cmd.sidemove = r.u8() as i8;
            p.cmd.angleturn = r.i16() as i16; p.cmd.consistancy = r.i16() as i16;
            p.cmd.chatchar = r.u8(); p.cmd.buttons = r.u8();
            p.viewz = r.i32(); p.viewheight = r.i32(); p.deltaviewheight = r.i32(); p.bob = r.i32();
            p.health = r.i32(); p.armorpoints = r.i32(); p.armortype = r.i32();
            for k in 0..6 { p.powers[k] = r.i32(); }
            for k in 0..6 { p.cards[k] = r.i32() != 0; }
            p.backpack = r.i32() != 0;
            for k in 0..4 { p.frags[k] = r.i32(); }
            p.readyweapon = r.i32(); p.pendingweapon = r.i32();
            for k in 0..9 { p.weaponowned[k] = r.i32() != 0; }
            for k in 0..4 { p.ammo[k] = r.i32(); }
            for k in 0..4 { p.maxammo[k] = r.i32(); }
            p.attackdown = r.i32() != 0; p.usedown = r.i32() != 0; p.cheats = r.i32(); p.refire = r.i32();
            p.killcount = r.i32(); p.itemcount = r.i32(); p.secretcount = r.i32();
            r.skip(4); p.damagecount = r.i32(); p.bonuscount = r.i32(); r.skip(4);
            p.extralight = r.i32(); p.fixedcolormap = r.i32(); p.colormap = r.i32();
            for k in 0..2 {
                let st = r.i32();
                p.psprites[k].state = if st > 0 && (st as usize) < self.states.len() { Some(st as usize) } else { None };
                p.psprites[k].tics = r.i32(); p.psprites[k].sx = r.i32(); p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            p.mo = None; p.attacker = None; p.message = None;
            p.route = route;
        }
        // map
        for s in 0..self.lv.sectors.len() {
            let sec = &mut self.lv.sectors[s];
            sec.floorheight = r.i16() << FRACBITS; sec.ceilingheight = r.i16() << FRACBITS;
            sec.floorpic = r.i16(); sec.ceilingpic = r.i16(); sec.lightlevel = r.i16(); sec.special = r.i16(); sec.tag = r.i16();
            sec.specialdata = None; sec.soundtarget = None;
        }
        for l in 0..self.lv.lines.len() {
            let li = &mut self.lv.lines[l];
            li.flags = r.i16(); li.special = r.i16(); li.tag = r.i16();
            let sn = li.sidenum;
            for k in 0..2 {
                if sn[k] < 0 { continue; }
                let sd = &mut self.lv.sides[sn[k] as usize];
                sd.textureoffset = r.i16() << FRACBITS; sd.rowoffset = r.i16() << FRACBITS;
                sd.toptexture = r.i16(); sd.bottomtexture = r.i16(); sd.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        for th in self.thinkers.clone() {
            match th {
                Th::Mobj(m) => { if !self.mobjs[m].removed { self.remove_mobj(m); } }
                Th::Mover(id) => self.movers[id].removed = true,
            }
        }
        self.thinkers.clear();
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        // objects
        loop {
            let tclass = r.u8();
            if tclass == 0 { break; }
            if tclass != 1 { crate::fatal(&format!("Unknown tclass {} in savegame", tclass)); }
            r.pad();
            let mut m = Mobj::default();
            r.skip(12);
            m.x = r.i32(); m.y = r.i32(); m.z = r.i32();
            r.skip(8);
            m.angle = r.i32() as u32; m.sprite = r.i32(); m.frame = r.i32();
            r.skip(20);
            m.radius = r.i32(); m.height = r.i32(); m.momx = r.i32(); m.momy = r.i32(); m.momz = r.i32();
            r.skip(4);
            m.typ = (r.i32().max(0) as usize).min(self.mobjinfo.len() - 1);
            r.skip(4);
            m.tics = r.i32(); m.state = (r.i32().max(0) as usize).min(self.states.len() - 1); m.flags = r.i32(); m.health = r.i32();
            m.movedir = r.i32(); m.movecount = r.i32();
            r.skip(4);
            m.reactiontime = r.i32(); m.threshold = r.i32();
            let pl = r.i32();
            m.lastlook = r.i32();
            m.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, typ: r.i16() as i16, options: r.i16() as i16 };
            r.skip(4);
            m.player = if pl > 0 && pl <= 4 { Some((pl - 1) as usize) } else { None };
            self.mobjs.push(m);
            let id = self.mobjs.len() - 1;
            self.thinkers.push(Th::Mobj(id));
            self.set_thing_position(id);
            let sec = self.sector_of(id);
            self.mobjs[id].floorz = self.lv.sectors[sec].floorheight;
            self.mobjs[id].ceilingz = self.lv.sectors[sec].ceilingheight;
            if let Some(p) = self.mobjs[id].player { self.players[p].mo = Some(id); }
        }
        // movers
        loop {
            let kind = r.u8();
            if kind == 7 { break; }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            match kind {
                0 => {
                    let c = Ceiling { typ: r.i32(), sector: r.i32() as usize, bottomheight: r.i32(), topheight: r.i32(), speed: r.i32(), crush: r.i32(), direction: r.i32(), tag: r.i32(), olddirection: r.i32() };
                    let _ = running;
                    let s = c.sector;
                    let id = self.add_mover(Mover::Ceiling(c));
                    self.lv.sectors[s].specialdata = Some(id);
                    if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) { self.activeceilings[slot] = Some(id); }
                }
                1 => {
                    let d = Door { typ: r.i32(), sector: r.i32() as usize, topheight: r.i32(), speed: r.i32(), direction: r.i32(), topwait: r.i32(), topcountdown: r.i32() };
                    let s = d.sector;
                    let id = self.add_mover(Mover::Door(d));
                    self.lv.sectors[s].specialdata = Some(id);
                }
                2 => {
                    let typ = r.i32(); let crush = r.i32(); let sector = r.i32() as usize; let direction = r.i32(); let newspecial = r.i32();
                    let texture = r.i16(); let floordestheight = r.i32(); let speed = r.i32();
                    let f = Floor { typ, crush, sector, direction, newspecial, texture, floordestheight, speed };
                    let id = self.add_mover(Mover::Floor(f));
                    self.lv.sectors[sector].specialdata = Some(id);
                }
                3 => {
                    let p = Plat { sector: r.i32() as usize, speed: r.i32(), low: r.i32(), high: r.i32(), wait: r.i32(), count: r.i32(), status: r.i32(), oldstatus: r.i32(), crush: r.i32(), tag: r.i32(), typ: r.i32() };
                    let s = p.sector;
                    let id = self.add_mover(Mover::Plat(p));
                    self.lv.sectors[s].specialdata = Some(id);
                    match self.activeplats.iter().position(|x| x.is_none()) {
                        Some(slot) => self.activeplats[slot] = Some(id),
                        None => crate::fatal("P_AddActivePlat: no more plats!"),
                    }
                }
                4 => { let f = LightFlash { sector: r.i32() as usize, count: r.i32(), maxlight: r.i32(), minlight: r.i32(), maxtime: r.i32(), mintime: r.i32() }; self.add_mover(Mover::Flash(f)); }
                5 => { let f = Strobe { sector: r.i32() as usize, count: r.i32(), minlight: r.i32(), maxlight: r.i32(), darktime: r.i32(), brighttime: r.i32() }; self.add_mover(Mover::Strobe(f)); }
                6 => { let g = Glow { sector: r.i32() as usize, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() }; self.add_mover(Mover::Glow(g)); }
                k => crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", k)),
            }
        }
        // VARIANT §8: the routes
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let speed = r.i32(); let pos = r.i32();
            let facing = r.u8(); let jump = r.u8(); let leads = r.u8() as i32;
            let n = r.i32().max(0) as usize;
            let mut pts = Vec::with_capacity(n.min(1 << 20));
            for _ in 0..n { let x = r.i32(); let y = r.i32(); pts.push((x, y)); }
            let sh = if self.fine_route_map() { 19 } else { 20 };
            let first_special = pts.len() >= 2 && {
                let (x, y) = pts[0];
                ((x >> sh) << sh) + (1 << (sh - 1)) != x || ((y >> sh) << sh) + (1 << (sh - 1)) != y
            };
            let route = Route::build_sized(pts, first_special, leads, sh);
            let p = &mut self.players[i];
            p.route = route;
            p.rspeed = speed; p.rpos = pos;
            p.backward = facing != 0; p.jumpheld = jump != 0;
        }
        if r.u8() != 0x1d { crate::fatal("Bad savegame"); }
        self.ui.camera_snap = true;
        self.flow.demoplayback = false;
        self.flow.play = None;
    }
}
