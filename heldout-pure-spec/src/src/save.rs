//! Saved games (spec chapter 12 sections 4 to 6).
use crate::game::*;
use crate::specials::Kind;

struct Out(Vec<u8>);
impl Out {
    fn b(&mut self, v: i32) {
        self.0.push(v as u8);
    }
    fn s(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn w(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn ws(&mut self, v: &[i32]) {
        v.iter().for_each(|&v| self.w(v));
    }
    fn zero(&mut self, n: usize) {
        self.0.resize(self.0.len() + n, 0);
    }
    fn align(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
}
struct In { d: Vec<u8>, p: usize }
impl In {
    fn b(&mut self) -> i32 {
        self.p += 1;
        match self.d.get(self.p - 1) {
            Some(&b) => b as i32,
            None => crate::fatal("saved game ends too early"),
        }
    }
    fn s(&mut self) -> i32 {
        let a = self.b();
        (a | self.b() << 8) as i16 as i32
    }
    fn w(&mut self) -> i32 {
        let a = self.b() | self.b() << 8 | self.b() << 16;
        a | self.b() << 24
    }
    fn flag(&mut self) -> bool {
        self.w() != 0
    }
    fn align(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
}

impl Game {
    fn save_version(&self) -> [u8; 16] {
        let mut v = [0u8; 16];
        let t = format!("version {}", self.version_number());
        v[..t.len()].copy_from_slice(t.as_bytes());
        v
    }

    pub fn do_save_game(&mut self) {
        self.pending = Pending::Nothing;
        let mut o = Out(Vec::new());
        let mut d: Vec<u8> = self.savedesc.chars().map(|c| c as u32 as u8).collect();
        d.resize(24, 0);
        o.0.extend(d);
        o.0.extend(self.save_version());
        o.b(self.skill);
        o.b(self.episode);
        o.b(self.map);
        for i in 0..4 {
            o.b(self.ingame[i] as i32);
        }
        o.b(self.leveltime >> 16);
        o.b(self.leveltime >> 8);
        o.b(self.leveltime);
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            o.align();
            let p = &self.players[i];
            o.w(0);
            o.w(p.life as i32);
            let c = p.cmd;
            o.b(c.forward as i32);
            o.b(c.side as i32);
            o.s(c.turn as i32);
            o.s(c.consistency as i32);
            o.b(c.chat as i32);
            o.b(c.buttons as i32);
            o.ws(&[p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype]);
            o.ws(&p.powers);
            o.ws(&p.cards.map(|b| b as i32));
            o.w(p.backpack as i32);
            o.ws(&p.frags);
            o.ws(&[p.readyweapon as i32, p.pendingweapon as i32]);
            o.ws(&p.weaponowned.map(|b| b as i32));
            o.ws(&p.ammo);
            o.ws(&p.maxammo);
            o.ws(&[p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.killcount, p.itemcount, p.secretcount, 0]);
            o.ws(&[p.damagecount, p.bonuscount, 0, p.extralight, p.fixedcolormap, i as i32]);
            for s in &p.psprites {
                o.ws(&[s.state.unwrap_or(0) as i32, s.tics, s.sx, s.sy]);
            }
            o.w(p.didsecret as i32);
        }
        for s in &self.sectors[..self.nsec] {
            for v in [s.floor >> 16, s.ceil >> 16, s.floorpic, s.ceilpic, s.light as i32, s.special as i32, s.tag as i32] {
                o.s(v);
            }
        }
        for l in &self.lines {
            o.s(l.flags);
            o.s(l.special as i32);
            o.s(l.tag as i32);
            for s in l.side {
                if s >= 0 {
                    let s = &self.sides[s as usize];
                    for v in [s.xoff >> 16, s.yoff >> 16, s.top, s.bottom, s.mid] {
                        o.s(v);
                    }
                }
            }
        }
        for i in self.live_mobjs() {
            o.b(1);
            o.align();
            let m = self.m(i);
            o.zero(12);
            o.ws(&[m.x, m.y, m.z, 0, 0, m.angle as i32, m.sprite, m.frame]);
            o.zero(20);
            o.ws(&[m.radius, m.height, m.momx, m.momy, m.momz, 0, m.typ as i32, 0, m.tics, m.state as i32, m.flags as i32]);
            o.ws(&[m.health, m.movedir, m.movecount, 0, m.reactiontime, m.threshold, m.player.map_or(0, |p| p as i32 + 1), m.lastlook]);
            let t = m.spawnpoint;
            for v in [t.x, t.y, t.angle, t.typ, t.options] {
                o.s(v as i32);
            }
            o.w(0);
        }
        o.b(0);
        for t in &self.order {
            let v = match *t {
                Thinker::Mover(i) if !self.movers[i].removed => &self.movers[i],
                _ => continue,
            };
            let paused = (v.kind == Kind::Ceiling && v.dir == 0) || (v.kind == Kind::Lift && v.dir == 3);
            let kind = match v.kind {
                Kind::Ceiling => 0,
                Kind::Door => 1,
                Kind::Floor => 2,
                Kind::Lift if !paused => 3,
                Kind::Broken => 4,
                Kind::Strobe => 5,
                Kind::Glow => 6,
                _ => continue,
            };
            o.b(kind);
            o.align();
            o.zero(8);
            o.w(!paused as i32);
            let s = v.sector as i32;
            match v.kind {
                Kind::Ceiling => o.ws(&[v.typ, s, v.bottom, v.top, v.speed, v.crush, v.dir, v.tag, v.olddir]),
                Kind::Door => o.ws(&[v.typ, s, v.top, v.speed, v.dir, v.wait, v.count]),
                Kind::Floor => {
                    o.ws(&[v.typ, v.crush, s, v.dir, v.newspecial]);
                    o.s(v.newflat);
                    o.ws(&[v.bottom, v.speed]);
                }
                Kind::Lift => o.ws(&[s, v.speed, v.bottom, v.top, v.wait, v.count, v.dir, v.olddir, v.crush, v.tag, v.typ]),
                Kind::Broken => o.ws(&[s, v.count, v.bright, v.dark, v.brighttime, v.darktime]),
                Kind::Strobe => o.ws(&[s, v.count, v.dark, v.bright, v.darktime, v.brighttime]),
                _ => o.ws(&[s, v.dark, v.bright, v.dir]),
            }
        }
        o.b(7);
        o.b(0x1d);
        if o.0.len() > 0x2c000 {
            crate::fatal("Savegame buffer overrun");
        }
        if let Err(e) = std::fs::write(self.save_path(self.saveslot), &o.0) {
            eprintln!("saving failed: {}", e);
        }
        self.savedesc.clear();
        let c = self.consoleplayer;
        self.msg(c, "game saved");
    }

    pub fn do_load_game(&mut self) {
        self.pending = Pending::Nothing;
        let path = self.save_path(self.saveslot);
        let d = std::fs::read(&path).unwrap_or_else(|_| crate::fatal(&format!("Couldn't read file {}", path)));
        if d.len() < 50 || d[24..40] != self.save_version() {
            return;
        }
        let mut r = In { d, p: 40 };
        self.skill = r.b();
        self.episode = r.b();
        self.map = r.b();
        for i in 0..4 {
            self.ingame[i] = r.b() != 0;
        }
        self.init_new(self.skill, self.episode, self.map);
        let (a, b, c) = (r.b(), r.b(), r.b());
        self.leveltime = (a << 16) | (b << 8) | c;
        for i in 0..4 {
            if !self.ingame[i] {
                continue;
            }
            r.align();
            let mut p = Player::default();
            r.w();
            p.life = match r.w() {
                0 => Life::Alive,
                1 => Life::Dead,
                _ => Life::Reborn,
            };
            p.cmd = Cmd {
                forward: r.b() as i8,
                side: r.b() as i8,
                turn: r.s() as i16,
                consistency: r.s() as u8,
                chat: r.b() as u8,
                buttons: r.b() as u8,
            };
            p.viewz = r.w();
            p.viewheight = r.w();
            p.deltaviewheight = r.w();
            p.bob = r.w();
            p.health = r.w();
            p.armorpoints = r.w();
            p.armortype = r.w();
            p.powers.iter_mut().for_each(|v| *v = r.w());
            p.cards.iter_mut().for_each(|v| *v = r.flag());
            p.backpack = r.flag();
            p.frags.iter_mut().for_each(|v| *v = r.w());
            p.readyweapon = r.w() as usize;
            p.pendingweapon = r.w() as usize;
            p.weaponowned.iter_mut().for_each(|v| *v = r.flag());
            p.ammo.iter_mut().for_each(|v| *v = r.w());
            p.maxammo.iter_mut().for_each(|v| *v = r.w());
            p.attackdown = r.flag();
            p.usedown = r.flag();
            p.cheats = r.w();
            p.refire = r.w();
            p.killcount = r.w();
            p.itemcount = r.w();
            p.secretcount = r.w();
            r.w();
            p.damagecount = r.w();
            p.bonuscount = r.w();
            r.w();
            p.extralight = r.w();
            p.fixedcolormap = r.w();
            r.w();
            for s in p.psprites.iter_mut() {
                let st = r.w();
                *s = Psp { state: (st != 0).then_some(st as usize), tics: r.w(), sx: r.w(), sy: r.w() };
            }
            p.didsecret = r.flag();
            self.players[i] = p;
        }
        for i in 0..self.nsec {
            let s = &mut self.sectors[i];
            s.floor = r.s() << 16;
            s.ceil = r.s() << 16;
            s.floorpic = r.s();
            s.ceilpic = r.s();
            s.light = r.s() as i16;
            s.special = r.s() as i16;
            s.tag = r.s() as i16;
            s.mover = None;
            s.soundtarget = None;
            s.soundtraversed = 0;
        }
        for i in 0..self.lines.len() {
            let l = &mut self.lines[i];
            l.flags = r.s();
            l.special = r.s() as i16;
            l.tag = r.s() as i16;
            for s in l.side {
                if s >= 0 {
                    let s = &mut self.sides[s as usize];
                    s.xoff = r.s() << 16;
                    s.yoff = r.s() << 16;
                    s.top = r.s();
                    s.bottom = r.s();
                    s.mid = r.s();
                }
            }
        }
        for i in self.live_mobjs() {
            self.remove_mobj(i);
        }
        self.order.clear();
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        self.mobj_links_clear();
        loop {
            match r.b() {
                0 => break,
                1 => {}
                n => crate::fatal(&format!("Unknown tclass {} in savegame", n)),
            }
            r.align();
            for _ in 0..3 {
                r.w();
            }
            let (x, y, z) = (r.w(), r.w(), r.w());
            r.w();
            r.w();
            let angle = r.w() as u32;
            let sprite = r.w();
            let frame = r.w();
            for _ in 0..5 {
                r.w();
            }
            let (radius, height) = (r.w(), r.w());
            let (momx, momy, momz) = (r.w(), r.w(), r.w());
            r.w();
            let typ = r.w() as usize;
            r.w();
            let tics = r.w();
            let state = r.w() as usize;
            let flags = r.w() as u32;
            let health = r.w();
            let movedir = r.w();
            let movecount = r.w();
            r.w();
            let reactiontime = r.w();
            let threshold = r.w();
            let pl = r.w();
            let lastlook = r.w();
            let spawnpoint =
                MapThing { x: r.s() as i16, y: r.s() as i16, angle: r.s() as i16, typ: r.s() as i16, options: r.s() as i16 };
            r.w();
            let player = (pl != 0).then(|| (pl - 1) as usize & 3);
            self.mobjs.push(Mobj {
                typ, x, y, z, angle, momx, momy, momz, floorz: 0, ceilingz: 0, radius, height, health, state, tics, sprite, frame,
                flags, movedir, movecount, reactiontime, threshold, lastlook, target: None, tracer: None, player, spawnpoint,
                sector: 0, snext: None, sprev: None, bnext: None, bprev: None, removed: false,
            });
            let id = self.mobjs.len() as Id - 1;
            self.order.push(Thinker::Mobj(id));
            self.set_thing_position(id);
            let s = self.m(id).sector;
            let (f, c) = (self.sectors[s].floor, self.sectors[s].ceil);
            let m = self.mm(id);
            m.floorz = f;
            m.ceilingz = c;
            if let Some(p) = player {
                self.players[p].mo = Some(id);
            }
        }
        let mut attached = Vec::new();
        loop {
            let kind = match r.b() {
                7 => break,
                0 => Kind::Ceiling,
                1 => Kind::Door,
                2 => Kind::Floor,
                3 => Kind::Lift,
                4 => Kind::Broken,
                5 => Kind::Strobe,
                6 => Kind::Glow,
                n => crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", n)),
            };
            r.align();
            r.w();
            r.w();
            let runs = r.flag();
            let i = self.new_mover(kind, 0, 0);
            self.sectors[0].mover = None;
            let mut v = self.movers[i].clone();
            match kind {
                Kind::Ceiling => {
                    v.typ = r.w();
                    v.sector = r.w() as usize;
                    v.bottom = r.w();
                    v.top = r.w();
                    v.speed = r.w();
                    v.crush = r.w();
                    v.dir = r.w();
                    v.tag = r.w();
                    v.olddir = r.w();
                }
                Kind::Door => {
                    v.typ = r.w();
                    v.sector = r.w() as usize;
                    v.top = r.w();
                    v.speed = r.w();
                    v.dir = r.w();
                    v.wait = r.w();
                    v.count = r.w();
                }
                Kind::Floor => {
                    v.typ = r.w();
                    v.crush = r.w();
                    v.sector = r.w() as usize;
                    v.dir = r.w();
                    v.newspecial = r.w();
                    v.newflat = r.s();
                    v.bottom = r.w();
                    v.speed = r.w();
                }
                Kind::Lift => {
                    v.sector = r.w() as usize;
                    v.speed = r.w();
                    v.bottom = r.w();
                    v.top = r.w();
                    v.wait = r.w();
                    v.count = r.w();
                    v.dir = r.w();
                    v.olddir = r.w();
                    v.crush = r.w();
                    v.tag = r.w();
                    v.typ = r.w();
                }
                Kind::Broken => {
                    v.sector = r.w() as usize;
                    v.count = r.w();
                    v.bright = r.w();
                    v.dark = r.w();
                    v.brighttime = r.w();
                    v.darktime = r.w();
                }
                Kind::Strobe => {
                    v.sector = r.w() as usize;
                    v.count = r.w();
                    v.dark = r.w();
                    v.bright = r.w();
                    v.darktime = r.w();
                    v.brighttime = r.w();
                }
                _ => {
                    v.sector = r.w() as usize;
                    v.dark = r.w();
                    v.bright = r.w();
                    v.dir = r.w();
                }
            }
            if v.sector >= self.nsec {
                crate::fatal("saved game names a missing sector");
            }
            if !runs && kind == Kind::Ceiling {
                v.dir = 0;
            }
            let sec = v.sector;
            self.movers[i] = v;
            if matches!(kind, Kind::Ceiling | Kind::Door | Kind::Floor | Kind::Lift) {
                attached.push((sec, i));
            }
            let list = match kind {
                Kind::Ceiling => &mut self.activeceilings,
                Kind::Lift => &mut self.activeplats,
                _ => continue,
            };
            if let Some(p) = list.iter_mut().find(|p| p.is_none()) {
                *p = Some(i);
            }
        }
        for (s, i) in attached {
            self.sectors[s].mover = Some(i);
        }
        if r.b() != 0x1d {
            crate::fatal("Bad savegame");
        }
    }

    /// Empties the lists of things in sectors and blocks.
    fn mobj_links_clear(&mut self) {
        for s in self.sectors.iter_mut() {
            s.things = None;
        }
        for b in self.blocklinks.iter_mut() {
            *b = None;
        }
    }
}
