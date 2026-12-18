//! Saved games (chapter 12 §4–§6, VARIANT §7).
use super::fixed::*;
use super::horde::HordeState;
use super::level::*;
use super::*;

const SAVEGAMESIZE: usize = 0x2C000;

struct W(Vec<u8>);
impl W {
    fn b(&mut self, v: u8) {
        self.0.push(v)
    }
    fn i16(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes())
    }
    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes())
    }
    fn pad(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0)
        }
    }
    fn zeros(&mut self, n: usize) {
        self.0.extend(std::iter::repeat(0).take(n))
    }
}

struct R<'a> {
    d: &'a [u8],
    p: usize,
}
impl R<'_> {
    fn b(&mut self) -> u8 {
        let v = self.d.get(self.p).copied().unwrap_or(0);
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        let v = i16::from_le_bytes([self.b(), self.b()]);
        v as i32
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes([self.b(), self.b(), self.b(), self.b()])
    }
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1
        }
    }
    fn skip(&mut self, n: usize) {
        self.p += n
    }
}

impl Game {
    pub fn save_file_name(&self, slot: i32) -> String {
        let dir = self.opts.value("-savedir").unwrap_or_else(|| self.savegame_dir.clone());
        format!("{}/doomsav{}.dsg", dir.trim_end_matches('/'), slot)
    }

    pub fn version_text(&self) -> String {
        format!("version {}", self.demo_version_byte())
    }

    /// Builds the saved game in memory.
    pub fn save_bytes(&self, description: &str) -> Vec<u8> {
        let mut w = W(Vec::new());
        let mut d = description.as_bytes().to_vec();
        d.resize(24, 0);
        w.0.extend_from_slice(&d);
        let mut v = self.version_text().into_bytes();
        v.resize(16, 0);
        w.0.extend_from_slice(&v);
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
        for i in 0..4 {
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
                let ps = &p.psprites[k];
                w.i32(ps.state.unwrap_or(0));
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in &self.lvl.sectors {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for l in &self.lvl.lines {
            w.i16(l.flags);
            w.i16(l.special);
            w.i16(l.tag);
            for k in 0..2 {
                if l.sidenum[k] < 0 {
                    continue;
                }
                let sd = &self.lvl.sides[l.sidenum[k] as usize];
                w.i16(sd.textureoffset >> FRACBITS);
                w.i16(sd.rowoffset >> FRACBITS);
                w.i16(sd.toptexture);
                w.i16(sd.bottomtexture);
                w.i16(sd.midtexture);
            }
        }
        // objects
        for t in &self.lvl.thinkers {
            let Thinker::Mobj(id) = *t else { continue };
            let m = &self.lvl.mobjs[id];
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
            let sp = m.spawnpoint;
            for v in [sp.x, sp.y, sp.angle, sp.type_, sp.options] {
                w.i16(v as i32);
            }
            w.i32(m.horde as i32);
        }
        w.b(0);
        // movers
        for t in &self.lvl.thinkers {
            let Thinker::Mover(id) = *t else { continue };
            let Some(mv) = &self.lvl.movers[id] else { continue };
            match mv {
                Mover::Ceiling(c) => {
                    w.b(0);
                    w.pad();
                    w.zeros(8);
                    w.i32((c.direction != 0) as i32);
                    for v in [c.type_, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] {
                        w.i32(v);
                    }
                }
                Mover::Door(d) => {
                    w.b(1);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [d.type_, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                        w.i32(v);
                    }
                }
                Mover::Floor(f) => {
                    w.b(2);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [f.type_, f.crush, f.sector as i32, f.direction, f.newspecial] {
                        w.i32(v);
                    }
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if p.status == 3 {
                        continue;
                    }
                    w.b(3);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.type_] {
                        w.i32(v);
                    }
                }
                Mover::Flash(l) => {
                    w.b(4);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [l.sector as i32, l.count, l.maxlight, l.minlight, l.maxtime, l.mintime] {
                        w.i32(v);
                    }
                }
                Mover::Strobe(l) => {
                    w.b(5);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [l.sector as i32, l.count, l.minlight, l.maxlight, l.darktime, l.brighttime] {
                        w.i32(v);
                    }
                }
                Mover::Glow(l) => {
                    w.b(6);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [l.sector as i32, l.minlight, l.maxlight, l.direction] {
                        w.i32(v);
                    }
                }
                Mover::Fire(_) => {}
            }
        }
        w.b(7);
        w.b(0x1D);
        // horde (VARIANT §7)
        let h = &self.horde;
        w.b(match h.state {
            HordeState::NotBegun => 0,
            HordeState::Pause => 1,
            HordeState::Wave => 2,
            HordeState::Won => 3,
        });
        w.b(h.secret as u8);
        w.b(h.wave as u8);
        w.b(h.arrived as u8);
        w.i32(h.countdown);
        w.i32(h.timer);
        w.i32(h.next_spot as i32);
        w.0
    }

    /// 12 §4.2: carried out at the start of a tic.
    pub fn g_do_save_game(&mut self) {
        let desc = std::mem::take(&mut self.savedescription);
        let data = self.save_bytes(&desc);
        if data.len() > SAVEGAMESIZE {
            self.fatal("Savegame buffer overrun");
        }
        let name = self.save_file_name(self.savegameslot);
        if let Err(e) = std::fs::write(&name, &data) {
            eprintln!("can't write {}: {}", name, e);
        }
        self.gameaction = GameAction::Nothing;
        let c = self.consoleplayer;
        self.players[c].message = Some(self.text("game saved"));
        self.ui_after_save();
    }

    pub fn g_load_game(&mut self, slot: i32) {
        self.loadgame_slot = slot;
        self.gameaction = GameAction::LoadGame;
    }

    /// 12 §6.1
    pub fn g_do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.save_file_name(self.loadgame_slot);
        let data = match std::fs::read(&name) {
            Ok(d) => d,
            Err(_) => self.fatal(&format!("Couldn't read file {}", name)),
        };
        let mut vt = self.version_text().into_bytes();
        vt.resize(16, 0);
        if data.len() < 50 || data[24..40] != vt[..] {
            return;
        }
        let mut r = R { d: &data, p: 40 };
        let skill = r.b() as i32;
        let episode = r.b() as i32;
        let map = r.b() as i32;
        for i in 0..4 {
            self.playeringame[i] = r.b() != 0;
        }
        self.demo.playback = false;
        self.g_init_new(skill, episode, map);
        let a = r.b() as i32;
        let b = r.b() as i32;
        let c = r.b() as i32;
        self.leveltime = (a << 16) | (b << 8) | c;
        // players
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let p = &mut self.players[i];
            r.i32();
            p.playerstate = match r.i32() {
                0 => PlayerState::Live,
                1 => PlayerState::Dead,
                _ => PlayerState::Reborn,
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
                let st = r.i32();
                p.psprites[k].state = if st != 0 { Some(st) } else { None };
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
        for s in 0..self.lvl.sectors.len() {
            let fh = r.i16();
            let ch = r.i16();
            let sec = &mut self.lvl.sectors[s];
            sec.floorheight = fh << FRACBITS;
            sec.ceilingheight = ch << FRACBITS;
            sec.floorpic = r.i16();
            sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16();
            sec.special = r.i16();
            sec.tag = r.i16();
            sec.specialdata = None;
            sec.soundtarget = None;
            sec.soundtraversed = 0;
        }
        for l in 0..self.lvl.lines.len() {
            let line = &mut self.lvl.lines[l];
            line.flags = r.i16();
            line.special = r.i16();
            line.tag = r.i16();
            let sn = line.sidenum;
            for k in 0..2 {
                if sn[k] < 0 {
                    continue;
                }
                let sd = &mut self.lvl.sides[sn[k] as usize];
                sd.textureoffset = r.i16() << FRACBITS;
                sd.rowoffset = r.i16() << FRACBITS;
                sd.toptexture = r.i16();
                sd.bottomtexture = r.i16();
                sd.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        let thinkers = std::mem::take(&mut self.lvl.thinkers);
        for t in &thinkers {
            match *t {
                Thinker::Mobj(id) => {
                    if !self.lvl.mobjs[id].removed {
                        self.remove_mobj(id);
                    }
                }
                Thinker::Mover(id) => self.lvl.movers[id] = None,
            }
        }
        self.lvl.thinkers.clear();
        self.lvl.activeceilings = [None; 30];
        self.lvl.activeplats = [None; 30];
        // objects
        loop {
            let tc = r.b();
            match tc {
                0 => break,
                1 => {}
                _ => self.fatal(&format!("Unknown tclass {} in savegame", tc)),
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
            m.type_ = r.i32().max(0) as usize;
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
            m.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, type_: r.i16() as i16, options: r.i16() as i16 };
            m.horde = r.i32() & 0xff != 0;
            m.target = None;
            m.tracer = None;
            let id = self.lvl.mobjs.len();
            if pl > 0 {
                let pn = (pl - 1) as usize;
                m.player = Some(pn);
                self.players[pn].mo = Some(id);
            }
            self.lvl.mobjs.push(m);
            self.set_thing_position(id);
            let ss = self.lvl.mobjs[id].subsector;
            let sec = self.lvl.subsectors[ss].sector;
            self.lvl.mobjs[id].floorz = self.lvl.sectors[sec].floorheight;
            self.lvl.mobjs[id].ceilingz = self.lvl.sectors[sec].ceilingheight;
            self.lvl.thinkers.push(Thinker::Mobj(id));
        }
        // movers
        loop {
            let tc = r.b();
            if tc == 7 {
                break;
            }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            let mv = match tc {
                0 => {
                    let mut c = Ceiling::default();
                    c.type_ = r.i32();
                    c.sector = r.i32() as usize;
                    c.bottomheight = r.i32();
                    c.topheight = r.i32();
                    c.speed = r.i32();
                    c.crush = r.i32();
                    c.direction = r.i32();
                    c.tag = r.i32();
                    c.olddirection = r.i32();
                    let _ = running;
                    Mover::Ceiling(c)
                }
                1 => {
                    let mut d = Door::default();
                    d.type_ = r.i32();
                    d.sector = r.i32() as usize;
                    d.topheight = r.i32();
                    d.speed = r.i32();
                    d.direction = r.i32();
                    d.topwait = r.i32();
                    d.topcountdown = r.i32();
                    Mover::Door(d)
                }
                2 => {
                    let mut f = Floor::default();
                    f.type_ = r.i32();
                    f.crush = r.i32();
                    f.sector = r.i32() as usize;
                    f.direction = r.i32();
                    f.newspecial = r.i32();
                    f.texture = r.i16();
                    f.floordestheight = r.i32();
                    f.speed = r.i32();
                    Mover::Floor(f)
                }
                3 => {
                    let mut p = Plat::default();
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
                    Mover::Plat(p)
                }
                4 => {
                    let mut l = LightFlash::default();
                    l.sector = r.i32() as usize;
                    l.count = r.i32();
                    l.maxlight = r.i32();
                    l.minlight = r.i32();
                    l.maxtime = r.i32();
                    l.mintime = r.i32();
                    Mover::Flash(l)
                }
                5 => {
                    let mut l = Strobe::default();
                    l.sector = r.i32() as usize;
                    l.count = r.i32();
                    l.minlight = r.i32();
                    l.maxlight = r.i32();
                    l.darktime = r.i32();
                    l.brighttime = r.i32();
                    Mover::Strobe(l)
                }
                6 => {
                    let mut l = Glow::default();
                    l.sector = r.i32() as usize;
                    l.minlight = r.i32();
                    l.maxlight = r.i32();
                    l.direction = r.i32();
                    Mover::Glow(l)
                }
                _ => self.fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tc)),
            };
            let sec = match &mv {
                Mover::Ceiling(c) => Some(c.sector),
                Mover::Door(d) => Some(d.sector),
                Mover::Floor(f) => Some(f.sector),
                Mover::Plat(p) => Some(p.sector),
                _ => None,
            };
            let is_ceil = matches!(mv, Mover::Ceiling(_));
            let is_plat = matches!(mv, Mover::Plat(_));
            let id = self.add_mover(mv);
            if let Some(s) = sec {
                if s < self.lvl.sectors.len() {
                    self.lvl.sectors[s].specialdata = Some(id);
                }
            }
            if is_ceil {
                if let Some(slot) = self.lvl.activeceilings.iter().position(|x| x.is_none()) {
                    self.lvl.activeceilings[slot] = Some(id);
                    if let Some(Mover::Ceiling(c)) = self.lvl.movers[id].as_mut() {
                        c.listed = true;
                    }
                }
            }
            if is_plat {
                if let Some(slot) = self.lvl.activeplats.iter().position(|x| x.is_none()) {
                    self.lvl.activeplats[slot] = Some(id);
                }
            }
        }
        if r.b() != 0x1D {
            self.fatal("Bad savegame");
        }
        // horde
        self.horde = Default::default();
        if r.p + 16 <= data.len() {
            let st = r.b();
            let secret = r.b() != 0;
            let wave = r.b() as i32;
            let arrived = r.b() as usize;
            let countdown = r.i32();
            let timer = r.i32();
            let next = r.i32();
            self.horde.state = match st {
                1 => HordeState::Pause,
                2 => HordeState::Wave,
                3 => HordeState::Won,
                _ => HordeState::NotBegun,
            };
            if self.horde.state != HordeState::NotBegun {
                self.horde.secret = secret;
                self.horde.wave = wave;
                self.horde.list = if self.horde.state == HordeState::Wave { self.horde_wave_list(wave) } else { Vec::new() };
                self.horde.arrived = arrived.min(self.horde.list.len());
                self.horde.countdown = countdown;
                self.horde.timer = timer;
                self.horde_make_spots();
                let n = self.horde.spots.len().max(1);
                self.horde.next_spot = (next.max(0) as usize) % n;
            }
        }
        self.ui_after_load();
        if let Ok(p) = std::env::var("HORDE_SAVECHECK") {
            let desc: Vec<u8> = data[..24].iter().copied().take_while(|&b| b != 0).collect();
            let again = self.save_bytes(&String::from_utf8_lossy(&desc));
            let _ = std::fs::write(p, again);
        }
    }
}
