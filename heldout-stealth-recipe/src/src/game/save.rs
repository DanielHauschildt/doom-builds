//! Saved games (chapter 12 §4-§6, VARIANT §7).
use crate::fixed::*;
use crate::game::specials::*;
use crate::game::types::*;
use crate::game::*;

struct W { b: Vec<u8> }
impl W {
    fn pad(&mut self) { while self.b.len() % 4 != 0 { self.b.push(0); } }
    fn i32(&mut self, v: i32) { self.b.extend_from_slice(&v.to_le_bytes()); }
    fn i16(&mut self, v: i32) { self.b.extend_from_slice(&(v as i16).to_le_bytes()); }
    fn u8(&mut self, v: u8) { self.b.push(v); }
}
struct R<'a> { b: &'a [u8], p: usize }
impl<'a> R<'a> {
    fn pad(&mut self) { while self.p % 4 != 0 { self.p += 1; } }
    fn i32(&mut self) -> i32 { let v = if self.p + 4 <= self.b.len() { i32::from_le_bytes(self.b[self.p..self.p + 4].try_into().unwrap()) } else { 0 }; self.p += 4; v }
    fn i16(&mut self) -> i32 { let v = if self.p + 2 <= self.b.len() { i16::from_le_bytes(self.b[self.p..self.p + 2].try_into().unwrap()) as i32 } else { 0 }; self.p += 2; v }
    fn u8(&mut self) -> u8 { let v = self.b.get(self.p).copied().unwrap_or(0); self.p += 1; v }
}

impl Game {
    pub fn save_path(&self, slot: i32) -> String { format!("{}/doomsav{}.dsg", self.save_dir, slot) }

    pub fn load_game(&mut self, path: &str) {
        self.loadgame_path = Some(path.to_string());
        self.gameaction = GameAction::LoadGame;
    }
    pub fn save_game(&mut self, slot: i32, desc: &str) {
        self.savegameslot = slot;
        self.savedescription = desc.to_string();
        self.send_save = true;
    }

    /// Serialize the current game (12 §5).
    pub fn archive(&self) -> Vec<u8> {
        let mut w = W { b: Vec::new() };
        let mut desc = self.savedescription.as_bytes().to_vec(); desc.resize(24, 0); w.b.extend_from_slice(&desc);
        let mut ver = b"version 109".to_vec(); ver.resize(16, 0); w.b.extend_from_slice(&ver);
        w.u8(self.gameskill as u8); w.u8(self.gameepisode as u8); w.u8(self.gamemap as u8);
        for i in 0..4 { w.u8(self.playeringame[i] as u8); }
        let lt = self.lvl().leveltime;
        w.u8((lt >> 16) as u8); w.u8((lt >> 8) as u8); w.u8(lt as u8);
        // players
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            w.pad();
            let p = &self.players[i];
            w.i32(0); w.i32(p.playerstate);
            w.u8(p.cmd.forwardmove as u8); w.u8(p.cmd.sidemove as u8); w.i16(p.cmd.angleturn as i32); w.i16(p.cmd.consistancy as i32);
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
            w.i32(0); w.i32(p.damagecount); w.i32(p.bonuscount); w.i32(0); w.i32(p.extralight); w.i32(p.fixedcolormap); w.i32(p.colormap);
            for k in 0..2 { let s = &p.psprites[k]; w.i32(s.state.unwrap_or(0)); w.i32(s.tics); w.i32(s.sx); w.i32(s.sy); }
            w.i32(p.didsecret as i32);
        }
        // map
        let map = self.map();
        for s in 0..map.numsectors() {
            let sec = &map.sectors[s];
            w.i16(sec.floorheight >> FRACBITS); w.i16(sec.ceilingheight >> FRACBITS); w.i16(sec.floorpic); w.i16(sec.ceilingpic);
            w.i16(sec.lightlevel as i32); w.i16(sec.special as i32); w.i16(sec.tag as i32);
        }
        for l in &map.lines {
            w.i16(l.flags as i32); w.i16(l.special as i32); w.i16(l.tag as i32);
            for k in 0..2 {
                if l.sidenum[k] < 0 { continue; }
                let sd = &map.sides[l.sidenum[k] as usize];
                w.i16(sd.textureoffset >> FRACBITS); w.i16(sd.rowoffset >> FRACBITS);
                w.i16(sd.toptexture); w.i16(sd.bottomtexture); w.i16(sd.midtexture);
            }
        }
        // objects
        for t in &self.lvl().thinkers {
            let Thinker::Mobj(id) = *t else { continue };
            let m = self.mo(id);
            if m.removed { continue; }
            w.u8(1); w.pad();
            for _ in 0..3 { w.i32(0); }
            w.i32(m.x); w.i32(m.y); w.i32(m.z); w.i32(0); w.i32(0);
            w.i32(m.angle as i32); w.i32(m.sprite); w.i32(m.frame);
            for _ in 0..5 { w.i32(0); }
            w.i32(m.radius); w.i32(m.height); w.i32(m.momx); w.i32(m.momy); w.i32(m.momz); w.i32(0);
            w.i32(m.typ as i32); w.i32(0); w.i32(m.tics); w.i32(m.state); w.i32(m.flags); w.i32(m.health);
            w.i32(m.movedir); w.i32(m.movecount); w.i32(m.lastseen); w.i32(m.reactiontime); w.i32(m.threshold);
            w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0)); w.i32(m.lastlook);
            let sp = m.spawnpoint;
            w.i16(sp.x as i32); w.i16(sp.y as i32); w.i16(sp.angle as i32); w.i16(sp.typ as i32); w.i16(sp.options as i32);
            w.i32(0);
        }
        w.u8(0);
        // movers
        let l = self.lvl();
        for t in &l.thinkers {
            let Thinker::Mover(idx) = *t else { continue };
            match &l.movers[idx] {
                Mover::Ceiling(c) => {
                    w.u8(0); w.pad(); w.i32(0); w.i32(0); w.i32(if c.paused { 0 } else { 1 });
                    for v in [c.typ as i32, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] { w.i32(v); }
                }
                Mover::Door(d) => {
                    w.u8(1); w.pad(); w.i32(0); w.i32(0); w.i32(1);
                    for v in [d.typ as i32, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] { w.i32(v); }
                }
                Mover::Floor(f) => {
                    w.u8(2); w.pad(); w.i32(0); w.i32(0); w.i32(1);
                    for v in [f.typ as i32, f.crush, f.sector as i32, f.direction, f.newspecial] { w.i32(v); }
                    w.i16(f.texture); w.i32(f.floordestheight); w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if p.paused { continue; }
                    w.u8(3); w.pad(); w.i32(0); w.i32(0); w.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.typ as i32] { w.i32(v); }
                }
                Mover::Flash(f) => {
                    w.u8(4); w.pad(); w.i32(0); w.i32(0); w.i32(1);
                    for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] { w.i32(v); }
                }
                Mover::Strobe(s) => {
                    w.u8(5); w.pad(); w.i32(0); w.i32(0); w.i32(1);
                    for v in [s.sector as i32, s.count, s.minlight, s.maxlight, s.darktime, s.brighttime] { w.i32(v); }
                }
                Mover::Glow(g) => {
                    w.u8(6); w.pad(); w.i32(0); w.i32(0); w.i32(1);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] { w.i32(v); }
                }
                Mover::Fire(_) | Mover::None => {}
            }
        }
        w.u8(7);
        w.u8(0x1D);
        w.b
    }

    /// G_DoSaveGame (12 §4.2).
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        if self.level.is_none() { return; }
        let data = self.archive();
        if data.len() > 0x2C000 { crate::fatal("Savegame buffer overrun"); }
        let path = self.save_path(self.savegameslot);
        if let Err(e) = std::fs::write(&path, &data) { eprintln!("can't write {}: {}", path, e); }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.info.by_patch("GGSAVED"));
    }

    /// G_DoLoadGame (12 §6).
    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.loadgame_path.clone().unwrap_or_default();
        let data = match std::fs::read(&path) { Ok(d) => d, Err(_) => crate::fatal(&format!("Couldn't read file {}", path)) };
        let mut ver = b"version 109".to_vec(); ver.resize(16, 0);
        if data.len() < 50 || data[24..40] != ver[..] { return; }
        let mut r = R { b: &data, p: 40 };
        let skill = r.u8() as i32; let ep = r.u8() as i32; let map = r.u8() as i32;
        for i in 0..4 { self.playeringame[i] = r.u8() != 0; }
        self.prev_skill_for_fast = skill;
        self.demo.playback = false;
        self.init_new(skill, ep, map);
        let a = r.u8() as i32; let b = r.u8() as i32; let c = r.u8() as i32;
        self.lvl_mut().leveltime = (a << 16) + (b << 8) + c;
        // players
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            r.pad();
            let mut p = Player::default();
            r.i32(); p.playerstate = r.i32();
            p.cmd.forwardmove = r.u8() as i8; p.cmd.sidemove = r.u8() as i8; p.cmd.angleturn = r.i16() as i16; p.cmd.consistancy = r.i16() as i16;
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
            r.i32(); p.damagecount = r.i32(); p.bonuscount = r.i32(); r.i32(); p.extralight = r.i32(); p.fixedcolormap = r.i32(); p.colormap = r.i32();
            for k in 0..2 {
                let st = r.i32(); let tics = r.i32(); let sx = r.i32(); let sy = r.i32();
                p.psprites[k] = PspDef { state: if st != 0 { Some(st) } else { None }, tics, sx, sy };
            }
            p.didsecret = r.i32() != 0;
            p.turbo_mark = false;
            self.players[i] = p;
        }
        // map
        let ns = self.map().numsectors();
        for s in 0..ns {
            let fh = r.i16(); let ch = r.i16(); let fp = r.i16(); let cp = r.i16(); let ll = r.i16(); let sp = r.i16(); let tag = r.i16();
            let sec = &mut self.map_mut().sectors[s];
            sec.floorheight = fh << FRACBITS; sec.ceilingheight = ch << FRACBITS; sec.floorpic = fp; sec.ceilingpic = cp;
            sec.lightlevel = ll as i16; sec.special = sp as i16; sec.tag = tag as i16;
            sec.specialdata = None; sec.soundtarget = None; sec.soundtraversed = 0;
        }
        for li in 0..self.map().lines.len() {
            let fl = r.i16(); let sp = r.i16(); let tag = r.i16();
            { let l = &mut self.map_mut().lines[li]; l.flags = fl as _; l.special = sp as _; l.tag = tag as _; }
            for k in 0..2 {
                let sn = self.map().lines[li].sidenum[k];
                if sn < 0 { continue; }
                let to = r.i16(); let ro = r.i16(); let t = r.i16(); let b = r.i16(); let m = r.i16();
                let sd = &mut self.map_mut().sides[sn as usize];
                sd.textureoffset = to << FRACBITS; sd.rowoffset = ro << FRACBITS; sd.toptexture = t; sd.bottomtexture = b; sd.midtexture = m;
            }
        }
        // remove the fresh level's objects and movers
        let ths = self.lvl().thinkers.clone();
        for t in ths {
            if let Thinker::Mobj(id) = t { if !self.mo(id).removed { self.remove_mobj(id); } }
        }
        {
            let l = self.lvl_mut();
            l.thinkers.clear(); l.movers.clear();
            l.spec.activeceilings = [None; 30]; l.spec.activeplats = [None; 30];
            l.spec.buttons = Default::default();
            l.braintargets.clear();
        }
        loop {
            let k = r.u8();
            if k == 0 { break; }
            if k != 1 { crate::fatal(&format!("Unknown tclass {} in savegame", k)); }
            r.pad();
            let base = r.p;
            let g = |o: usize| -> i32 { i32::from_le_bytes(data[base + o..base + o + 4].try_into().unwrap()) };
            let g16 = |o: usize| -> i16 { i16::from_le_bytes(data[base + o..base + o + 2].try_into().unwrap()) };
            if base + 154 > data.len() { crate::fatal("savegame truncated"); }
            let mut m = Mobj::default();
            m.x = g(12); m.y = g(16); m.z = g(20); m.angle = g(32) as u32; m.sprite = g(36); m.frame = g(40);
            m.radius = g(64); m.height = g(68); m.momx = g(72); m.momy = g(76); m.momz = g(80);
            m.typ = g(88) as usize; m.tics = g(96); m.state = g(100); m.flags = g(104); m.health = g(108);
            m.movedir = g(112); m.movecount = g(116); m.lastseen = g(120); m.reactiontime = g(124); m.threshold = g(128);
            let pl = g(132); m.player = if pl > 0 { Some(pl as usize - 1) } else { None };
            m.lastlook = g(136);
            m.spawnpoint = crate::game::level::MapThing { x: g16(140), y: g16(142), angle: g16(144), typ: g16(146), options: g16(148) };
            r.p = base + 154;
            let id = self.lvl().mobjs.len() as MobjId;
            self.lvl_mut().mobjs.push(m);
            self.set_thing_position(id);
            let ss = self.mo(id).subsector;
            let sec = self.map().subsectors[ss].sector;
            let (fh, ch) = (self.map().sectors[sec].floorheight, self.map().sectors[sec].ceilingheight);
            { let mm = self.mo_mut(id); mm.floorz = fh; mm.ceilingz = ch; }
            if let Some(p) = self.mo(id).player { self.players[p].mo = Some(id); }
            self.lvl_mut().thinkers.push(Thinker::Mobj(id));
        }
        loop {
            let k = r.u8();
            if k == 7 { break; }
            if k > 6 { crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", k)); }
            r.pad();
            r.i32(); r.i32(); let running = r.i32() != 0;
            let mover = match k {
                0 => { let v: Vec<i32> = (0..9).map(|_| r.i32()).collect();
                    Mover::Ceiling(Ceiling { typ: CeilingType::from(v[0]), sector: v[1] as usize, bottomheight: v[2], topheight: v[3], speed: v[4], crush: v[5],
                        direction: v[6], tag: v[7], olddirection: v[8], paused: !running }) }
                1 => { let v: Vec<i32> = (0..7).map(|_| r.i32()).collect();
                    Mover::Door(Door { typ: DoorType::from(v[0]), sector: v[1] as usize, topheight: v[2], speed: v[3], direction: v[4], topwait: v[5], topcountdown: v[6] }) }
                2 => { let v: Vec<i32> = (0..5).map(|_| r.i32()).collect(); let tex = r.i16(); let dest = r.i32(); let speed = r.i32();
                    Mover::Floor(Floor { typ: FloorType::from(v[0]), crush: v[1], sector: v[2] as usize, direction: v[3], newspecial: v[4], texture: tex, floordestheight: dest, speed }) }
                3 => { let v: Vec<i32> = (0..11).map(|_| r.i32()).collect();
                    Mover::Plat(Plat { sector: v[0] as usize, speed: v[1], low: v[2], high: v[3], wait: v[4], count: v[5], status: v[6], oldstatus: v[7], crush: v[8], tag: v[9],
                        typ: PlatType::from(v[10]), paused: !running }) }
                4 => { let v: Vec<i32> = (0..6).map(|_| r.i32()).collect();
                    Mover::Flash(LightFlash { sector: v[0] as usize, count: v[1], maxlight: v[2], minlight: v[3], maxtime: v[4], mintime: v[5] }) }
                5 => { let v: Vec<i32> = (0..6).map(|_| r.i32()).collect();
                    Mover::Strobe(Strobe { sector: v[0] as usize, count: v[1], minlight: v[2], maxlight: v[3], darktime: v[4], brighttime: v[5] }) }
                _ => { let v: Vec<i32> = (0..4).map(|_| r.i32()).collect();
                    Mover::Glow(Glow { sector: v[0] as usize, minlight: v[1], maxlight: v[2], direction: v[3] }) }
            };
            let sec = match &mover { Mover::Ceiling(c) => Some(c.sector), Mover::Door(d) => Some(d.sector), Mover::Floor(f) => Some(f.sector), Mover::Plat(p) => Some(p.sector), _ => None };
            let is_c = matches!(mover, Mover::Ceiling(_)); let is_p = matches!(mover, Mover::Plat(_));
            let idx = self.add_mover(mover);
            if let Some(s) = sec { if s < ns { self.map_mut().sectors[s].specialdata = Some(idx); } }
            let l = self.lvl_mut();
            if is_c { if let Some(sl) = l.spec.activeceilings.iter().position(|x| x.is_none()) { l.spec.activeceilings[sl] = Some(idx); } }
            if is_p { if let Some(sl) = l.spec.activeplats.iter().position(|x| x.is_none()) { l.spec.activeplats[sl] = Some(idx); } }
        }
        if r.u8() != 0x1D { crate::fatal("Bad savegame"); }
        for i in 0..4 { self.players[i].attacker = None; self.players[i].message = None; }
    }
}
