//! Saved games (chapter 12 §4-§6), with the paint block (VARIANT §8) before the final 0x1D.
use super::fixed::*;
use super::spec::*;
use super::*;

pub const SAVEGAMESIZE: usize = 0x2C000;

/// File name of a saved game slot (0..5).
pub fn save_path(dir: &str, slot: i32) -> String {
    let d = if dir.is_empty() { "." } else { dir };
    format!("{}/doomsav{}.dsg", d, slot)
}

/// The description stored in a saved game, if the slot has a file.
pub fn read_description(dir: &str, slot: i32) -> Option<String> {
    let d = std::fs::read(save_path(dir, slot)).ok()?;
    if d.len() < 24 {
        return None;
    }
    let s: Vec<u8> = d[..24].iter().copied().take_while(|&c| c != 0).collect();
    Some(String::from_utf8_lossy(&s).to_string())
}

struct W(Vec<u8>);
impl W {
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn i16(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn pad(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
    fn zeros(&mut self, n: usize) {
        self.0.extend(std::iter::repeat(0).take(n));
    }
}

struct R<'a> {
    d: &'a [u8],
    p: usize,
}
impl<'a> R<'a> {
    fn b(&mut self) -> u8 {
        let v = *self.d.get(self.p).unwrap_or_else(|| fatal("Bad savegame"));
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        let v = (self.b() as u16 | (self.b() as u16) << 8) as i16;
        v as i32
    }
    fn i32(&mut self) -> i32 {
        let mut v = 0u32;
        for i in 0..4 {
            v |= (self.b() as u32) << (8 * i);
        }
        v as i32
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
    fn state_num(s: Option<usize>) -> i32 {
        match s {
            Some(s) => s as i32,
            None => 0,
        }
    }

    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W(Vec::new());
        let mut desc = self.savedescription.as_bytes().to_vec();
        desc.resize(24, 0);
        w.0.extend_from_slice(&desc);
        let mut ver = b"version 109".to_vec();
        ver.resize(16, 0);
        w.0.extend_from_slice(&ver);
        w.b(self.gameskill as u8);
        w.b(self.gameepisode as u8);
        w.b(self.gamemap as u8);
        for i in 0..4 {
            w.b(self.playeringame[i] as u8);
        }
        w.b((self.leveltime >> 16) as u8);
        w.b((self.leveltime >> 8) as u8);
        w.b(self.leveltime as u8);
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
            w.b(p.cmd.forwardmove as u8);
            w.b(p.cmd.sidemove as u8);
            w.i16(p.cmd.angleturn as i32);
            w.i16(p.cmd.consistancy as i32);
            w.b(p.cmd.chatchar);
            w.b(p.cmd.buttons);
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
            w.i32(p.readyweapon as i32);
            w.i32(p.pendingweapon as i32);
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
                let ps = &p.psprites[k];
                w.i32(Self::state_num(ps.state));
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in &self.level.sectors[..self.level.numsectors] {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for l in &self.level.lines {
            w.i16(l.flags);
            w.i16(l.special);
            w.i16(l.tag);
            for k in 0..2 {
                if l.sidenum[k] == -1 {
                    continue;
                }
                let s = &self.level.sides[l.sidenum[k] as usize];
                w.i16(s.textureoffset >> FRACBITS);
                w.i16(s.rowoffset >> FRACBITS);
                w.i16(s.toptexture);
                w.i16(s.bottomtexture);
                w.i16(s.midtexture);
            }
        }
        // objects
        for t in &self.thinkers {
            let Thinker::Mobj(id) = *t else { continue };
            let m = &self.mobjs[id as usize];
            if m.removed {
                continue;
            }
            w.b(1);
            w.pad();
            w.zeros(12);
            w.i32(m.x);
            w.i32(m.y);
            w.i32(m.z);
            w.zeros(8);
            w.i32(m.angle as i32);
            w.i32(m.sprite as i32);
            w.i32(m.frame as i32);
            w.zeros(20);
            w.i32(m.radius);
            w.i32(m.height);
            w.i32(m.momx);
            w.i32(m.momy);
            w.i32(m.momz);
            w.i32(0);
            w.i32(m.ty as i32);
            w.i32(0);
            w.i32(m.tics);
            w.i32(m.state as i32);
            w.i32(m.flags as i32);
            w.i32(m.health);
            w.i32(m.movedir);
            w.i32(m.movecount);
            w.i32(0);
            w.i32(m.reactiontime);
            w.i32(m.threshold);
            w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(m.lastlook);
            let sp = &m.spawnpoint;
            w.i16(sp.x as i32);
            w.i16(sp.y as i32);
            w.i16(sp.angle as i32);
            w.i16(sp.ty as i32);
            w.i16(sp.options as i32);
            w.i32(0);
        }
        w.b(0);
        // movers
        for t in &self.thinkers {
            let Thinker::Mover(i) = *t else { continue };
            match &self.movers[i] {
                Mover::Ceiling(c) => {
                    let paused = c.direction == 0 && self.activeceilings.contains(&Some(i));
                    w.b(0);
                    w.pad();
                    w.zeros(8);
                    w.i32(if paused { 0 } else { 1 });
                    for v in [c.ty, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] {
                        w.i32(v);
                    }
                }
                Mover::Door(d) => {
                    w.b(1);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [d.ty, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                        w.i32(v);
                    }
                }
                Mover::Floor(f) => {
                    w.b(2);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [f.ty, f.crush, f.sector as i32, f.direction, f.newspecial] {
                        w.i32(v);
                    }
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if p.status == 3 {
                        continue; // paused lifts are not stored
                    }
                    w.b(3);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.ty] {
                        w.i32(v);
                    }
                }
                Mover::Flash(f) => {
                    w.b(4);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] {
                        w.i32(v);
                    }
                }
                Mover::Strobe(s) => {
                    w.b(5);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [s.sector as i32, s.count, s.minlight, s.maxlight, s.darktime, s.brighttime] {
                        w.i32(v);
                    }
                }
                Mover::Glow(g) => {
                    w.b(6);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] {
                        w.i32(v);
                    }
                }
                Mover::Fire(_) | Mover::Removed => {}
            }
        }
        w.b(7);
        // paint block
        w.0.extend_from_slice(b"PAINT1");
        for i in 0..MAXPLAYERS {
            let p = &self.players[i];
            for v in [p.storm, p.storm_points, p.covered, p.protection, p.giveup, p.diving as i32, p.storm_ready_shown as i32] {
                w.i32(v);
            }
        }
        let pt = &self.paint;
        w.i32(pt.countdown.unwrap_or(-1));
        for i in 0..4 {
            w.i32(pt.use_held[i]);
        }
        w.i32(pt.started_with_monsters as i32);
        w.i32(pt.w);
        w.i32(pt.h);
        w.0.extend_from_slice(&pt.color);
        w.b(0x1d);
        if w.0.len() > SAVEGAMESIZE + pt.color.len() + 256 {
            fatal("Savegame buffer overrun");
        }
        let path = save_path(&self.savedir, self.savegame_slot);
        if std::fs::write(&path, &w.0).is_err() {
            eprintln!("could not write {}", path);
        }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("game saved."));
        self.events.push(GameEvent::SaveDone(path));
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = save_path(&self.savedir, self.loadgame_slot);
        let Ok(data) = std::fs::read(&path) else { fatal(&format!("Couldn't read file {}", path)) };
        let mut r = R { d: &data, p: 24 };
        let mut ver = b"version 109".to_vec();
        ver.resize(16, 0);
        if data.len() < 50 || data[24..40] != ver[..] {
            return;
        }
        r.p = 40;
        let skill = r.b() as i32;
        let episode = r.b() as i32;
        let map = r.b() as i32;
        for i in 0..4 {
            self.playeringame[i] = r.b() != 0;
        }
        // the skill of the file is in force: no change of skill for fast monsters
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        let a = r.b() as i32;
        let b = r.b() as i32;
        let c = r.b() as i32;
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
                1 => PlayerState::Dead,
                2 => PlayerState::Reborn,
                _ => PlayerState::Live,
            };
            p.cmd.forwardmove = r.b() as i8;
            p.cmd.sidemove = r.b() as i8;
            p.cmd.angleturn = r.i16() as i16;
            p.cmd.consistancy = r.i16() as i16;
            p.cmd.chatchar = r.b();
            p.cmd.buttons = r.b();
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
            p.readyweapon = r.i32() as usize;
            p.pendingweapon = r.i32() as usize;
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
                let s = r.i32();
                p.psprites[k].state = if s <= 0 { None } else { Some(s as usize) };
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            self.players[i] = p;
        }
        // map
        for s in 0..self.level.numsectors {
            let sec = &mut self.level.sectors[s];
            sec.floorheight = r.i16() << FRACBITS;
            sec.ceilingheight = r.i16() << FRACBITS;
            sec.floorpic = r.i16();
            sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16();
            sec.special = r.i16();
            sec.tag = r.i16();
            sec.specialdata = None;
            sec.soundtarget = None;
            sec.soundtraversed = 0;
        }
        for l in 0..self.level.lines.len() {
            self.level.lines[l].flags = r.i16();
            self.level.lines[l].special = r.i16();
            self.level.lines[l].tag = r.i16();
            for k in 0..2 {
                let sn = self.level.lines[l].sidenum[k];
                if sn == -1 {
                    continue;
                }
                let s = &mut self.level.sides[sn as usize];
                s.textureoffset = r.i16() << FRACBITS;
                s.rowoffset = r.i16() << FRACBITS;
                s.toptexture = r.i16();
                s.bottomtexture = r.i16();
                s.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        let ths = std::mem::take(&mut self.thinkers);
        for t in &ths {
            if let Thinker::Mobj(id) = *t {
                self.remove_mobj(id);
            }
        }
        self.movers.clear();
        self.activeceilings = vec![None; MAXCEILINGS];
        self.activeplats = vec![None; MAXPLATS];
        // objects
        loop {
            let tclass = r.b();
            if tclass == 0 {
                break;
            }
            if tclass != 1 {
                fatal(&format!("Unknown tclass {} in savegame", tclass));
            }
            r.pad();
            r.skip(12);
            let mut m = Mobj { x: r.i32(), y: r.i32(), z: r.i32(), ..Default::default() };
            r.skip(8);
            m.angle = r.i32() as u32;
            m.sprite = r.i32() as usize;
            m.frame = r.i32() as u32;
            r.skip(20);
            m.radius = r.i32();
            m.height = r.i32();
            m.momx = r.i32();
            m.momy = r.i32();
            m.momz = r.i32();
            r.i32();
            m.ty = r.i32() as usize;
            r.i32();
            m.tics = r.i32();
            m.state = r.i32() as usize;
            m.flags = r.i32() as u32;
            m.health = r.i32();
            m.movedir = r.i32();
            m.movecount = r.i32();
            r.i32();
            m.reactiontime = r.i32();
            m.threshold = r.i32();
            let pl = r.i32();
            m.lastlook = r.i32();
            m.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, ty: r.i16() as i16, options: r.i16() as i16 };
            r.i32();
            self.serial_counter = self.serial_counter.wrapping_add(1);
            m.serial = self.serial_counter;
            if m.ty >= self.mobjinfo.len() || m.state >= self.states.len() {
                fatal("Bad object in savegame");
            }
            let id = self.mobjs.len() as MobjId;
            if pl > 0 {
                m.player = Some((pl - 1) as usize);
            }
            self.mobjs.push(m);
            self.set_thing_position(id);
            let sec = self.mobjs[id as usize].sector(&self.level);
            let (fh, ch) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
            self.mobjs[id as usize].floorz = fh;
            self.mobjs[id as usize].ceilingz = ch;
            self.thinkers.push(Thinker::Mobj(id));
            if pl > 0 {
                self.players[(pl - 1) as usize].mo = Some(id);
            }
        }
        // movers
        loop {
            let tclass = r.b();
            if tclass == 7 {
                break;
            }
            if tclass > 6 {
                fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass));
            }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            match tclass {
                0 => {
                    let v: Vec<i32> = (0..9).map(|_| r.i32()).collect();
                    let c = Ceiling { ty: v[0], sector: v[1] as usize, bottomheight: v[2], topheight: v[3], speed: v[4], crush: v[5], direction: v[6], tag: v[7], olddirection: v[8] };
                    let _ = running;
                    let s = c.sector;
                    let idx = self.add_mover(Mover::Ceiling(c));
                    self.level.sectors[s].specialdata = Some(idx);
                    if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) {
                        self.activeceilings[slot] = Some(idx);
                    }
                }
                1 => {
                    let v: Vec<i32> = (0..7).map(|_| r.i32()).collect();
                    let d = Door { ty: v[0], sector: v[1] as usize, topheight: v[2], speed: v[3], direction: v[4], topwait: v[5], topcountdown: v[6] };
                    let s = d.sector;
                    let idx = self.add_mover(Mover::Door(d));
                    self.level.sectors[s].specialdata = Some(idx);
                }
                2 => {
                    let v: Vec<i32> = (0..5).map(|_| r.i32()).collect();
                    let tex = r.i16();
                    let dest = r.i32();
                    let speed = r.i32();
                    let f = Floor { ty: v[0], crush: v[1], sector: v[2] as usize, direction: v[3], newspecial: v[4], texture: tex, floordestheight: dest, speed };
                    let s = f.sector;
                    let idx = self.add_mover(Mover::Floor(f));
                    self.level.sectors[s].specialdata = Some(idx);
                }
                3 => {
                    let v: Vec<i32> = (0..11).map(|_| r.i32()).collect();
                    let p = Plat { sector: v[0] as usize, speed: v[1], low: v[2], high: v[3], wait: v[4], count: v[5], status: v[6], oldstatus: v[7], crush: v[8], tag: v[9], ty: v[10] };
                    let s = p.sector;
                    let idx = self.add_mover(Mover::Plat(p));
                    self.level.sectors[s].specialdata = Some(idx);
                    match self.activeplats.iter().position(|x| x.is_none()) {
                        Some(slot) => self.activeplats[slot] = Some(idx),
                        None => fatal("P_AddActivePlat: no more plats!"),
                    }
                }
                4 => {
                    let v: Vec<i32> = (0..6).map(|_| r.i32()).collect();
                    self.add_mover(Mover::Flash(LightFlash { sector: v[0] as usize, count: v[1], maxlight: v[2], minlight: v[3], maxtime: v[4], mintime: v[5] }));
                }
                5 => {
                    let v: Vec<i32> = (0..6).map(|_| r.i32()).collect();
                    self.add_mover(Mover::Strobe(Strobe { sector: v[0] as usize, count: v[1], minlight: v[2], maxlight: v[3], darktime: v[4], brighttime: v[5] }));
                }
                _ => {
                    let v: Vec<i32> = (0..4).map(|_| r.i32()).collect();
                    self.add_mover(Mover::Glow(Glow { sector: v[0] as usize, minlight: v[1], maxlight: v[2], direction: v[3] }));
                }
            }
        }
        // paint block
        if data.get(r.p..r.p + 6) == Some(b"PAINT1") {
            r.skip(6);
            for i in 0..MAXPLAYERS {
                let v: Vec<i32> = (0..7).map(|_| r.i32()).collect();
                let p = &mut self.players[i];
                p.storm = v[0];
                p.storm_points = v[1];
                p.covered = v[2];
                p.protection = v[3];
                p.giveup = v[4];
                p.diving = v[5] != 0;
                p.storm_ready_shown = v[6] != 0;
            }
            let cd = r.i32();
            self.paint.countdown = if cd < 0 { None } else { Some(cd) };
            for i in 0..4 {
                self.paint.use_held[i] = r.i32();
            }
            self.paint.started_with_monsters = r.i32() != 0;
            let w = r.i32();
            let h = r.i32();
            if w == self.paint.w && h == self.paint.h {
                let n = (w * h) as usize;
                let cols = data.get(r.p..r.p + n).unwrap_or_else(|| fatal("Bad savegame")).to_vec();
                r.skip(n);
                self.paint.color = cols;
                self.paint.yours_count = self.paint.color.iter().filter(|&&c| c == paint::YOURS).count() as i32;
                self.paint.generation = self.paint.generation.wrapping_add(1);
            } else {
                fatal("Bad paint block in savegame");
            }
            self.paint.monsters_left = self.count_monsters_left();
        }
        if r.b() != 0x1d {
            fatal("Bad savegame");
        }
        self.events.push(GameEvent::LevelLoaded);
    }
}
