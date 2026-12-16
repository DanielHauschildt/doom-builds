//! Chapter 12 §4 to §6: saved games.
use crate::wad::{i16le, i32le};
use crate::*;

struct W(Vec<u8>);
impl W {
    fn b(&mut self, v: i32) { self.0.push(v as u8); }
    fn h(&mut self, v: i32) { self.0.extend((v as i16).to_le_bytes()); }
    fn i(&mut self, v: i32) { self.0.extend(v.to_le_bytes()); }
    fn zeros(&mut self, n: usize) { self.0.extend(std::iter::repeat_n(0, n)); }
    fn align(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
}
struct R<'a> { d: &'a [u8], p: usize }
impl R<'_> {
    fn need(&self, n: usize) {
        if self.p + n > self.d.len() {
            fatal("Bad savegame");
        }
    }
    fn b(&mut self) -> i32 { self.need(1); self.p += 1; self.d[self.p - 1] as i32 }
    fn h(&mut self) -> i32 { self.need(2); self.p += 2; i16le(self.d, self.p - 2) as i32 }
    fn i(&mut self) -> i32 { self.need(4); self.p += 4; i32le(self.d, self.p - 4) }
    fn skip(&mut self, n: usize) { self.need(n); self.p += n; }
    fn align(&mut self) { self.p = (self.p + 3) & !3; }
}

impl Game {
    fn version_text(&self) -> String { format!("version {}", self.version.demo_number()) }
    pub fn save_bytes(&self, desc: &str) -> Vec<u8> {
        let mut w = W(Vec::with_capacity(65536));
        let mut text = |s: &str, n: usize| {
            let mut b: Vec<u8> = s.chars().map(|c| c as u8).take(n).collect();
            b.resize(n, 0);
            w.0.extend(b);
        };
        text(desc, 24);
        text(&self.version_text(), 16);
        for v in [self.skill, self.episode, self.map] {
            w.b(v);
        }
        for g in self.ingame {
            w.b(g as i32);
        }
        for s in [16, 8, 0] {
            w.b(self.leveltime >> s);
        }
        for i in (0..4).filter(|&i| self.ingame[i]) {
            w.align();
            self.put_player(&mut w, i);
        }
        for s in &self.sectors {
            for v in [s.floor >> 16, s.ceil >> 16, s.floorpic, s.ceilpic, s.light as i32, s.special as i32, s.tag as i32] {
                w.h(v);
            }
        }
        for l in &self.lines {
            for v in [l.flags, l.special, l.tag] {
                w.h(v as i32);
            }
            for sd in l.side.into_iter().filter(|&s| s >= 0) {
                let s = &self.sides[sd as usize];
                for v in [s.xoff >> 16, s.yoff >> 16, s.top, s.bottom, s.mid] {
                    w.h(v);
                }
            }
        }
        for o in self.obj.v.iter().filter(|o| !o.removed) {
            w.b(1);
            w.align();
            w.zeros(12);
            for v in [o.x, o.y, o.z] { w.i(v); }
            w.zeros(8);
            for v in [o.angle as i32, o.sprite, o.frame] { w.i(v); }
            w.zeros(20);
            for v in [o.radius, o.height, o.momx, o.momy, o.momz, 0, o.typ, 0, o.tics, o.state, o.flags as i32, o.health, o.movedir, o.movecount, 0, o.reaction, o.threshold, o.player + 1, o.lastlook] {
                w.i(v);
            }
            let t = &o.spawn;
            for v in [t.x, t.y, t.angle, t.typ, t.options] { w.h(v as i32); }
            w.i(0);
        }
        w.b(0);
        for m in self.movers.iter().filter(|m| !m.removed) {
            let mut put = |kind: i32, running: bool, v: &[i32]| {
                w.b(kind);
                w.align();
                w.zeros(8);
                w.i(running as i32);
                for &x in v {
                    w.i(x);
                }
            };
            match m.m {
                Mover::Ceiling(c) => put(0, c.dir != 0, &[c.typ, c.sector as i32, c.bottom, c.top, c.speed, c.crush, c.dir, c.tag, c.olddir]),
                Mover::Door(d) => put(1, true, &[d.typ, d.sector as i32, d.top, d.speed, d.dir, d.wait, d.count]),
                Mover::Floor(f) => {
                    put(2, true, &[f.typ, f.crush, f.sector as i32, f.dir, f.special]);
                    w.h(f.flat);
                    w.i(f.dest);
                    w.i(f.speed);
                }
                Mover::Lift(l) => {
                    if l.status != 3 {
                        put(3, true, &[l.sector as i32, l.speed, l.low, l.high, l.wait, l.count, l.status, l.oldstatus, l.crush, l.tag, l.typ]);
                    }
                }
                Mover::Broken { sector, count, max, min, maxt, mint } => put(4, true, &[sector as i32, count, max, min, maxt, mint]),
                Mover::Strobe { sector, count, min, max, dark, bright } => put(5, true, &[sector as i32, count, min, max, dark, bright]),
                Mover::Glow { sector, min, max, dir } => put(6, true, &[sector as i32, min, max, dir]),
                Mover::Fire { .. } => {}
            }
        }
        w.b(7);
        w.b(0x1d);
        w.0
    }
    fn put_player(&self, w: &mut W, i: usize) {
        let p = &self.players[i];
        w.i(0);
        w.i(p.life);
        w.b(p.cmd.forward as i32);
        w.b(p.cmd.side as i32);
        w.h(p.cmd.turn as i32);
        w.h(p.cmd.check);
        w.b(p.cmd.chat as i32);
        w.b(p.cmd.buttons as i32);
        for v in [p.viewz, p.viewheight, p.deltaview, p.bob, p.health, p.armor, p.armortype] { w.i(v); }
        for v in p.powers { w.i(v); }
        for v in p.keys { w.i(v as i32); }
        w.i(p.backpack as i32);
        for v in p.frags { w.i(v); }
        w.i(p.weapon);
        w.i(p.pending);
        for v in p.owned { w.i(v as i32); }
        for v in p.ammo { w.i(v); }
        for v in p.maxammo { w.i(v); }
        for v in [p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.kills, p.items, p.secrets, 0, p.damagecount, p.bonuscount, 0, p.extralight, p.fixedcolormap, i as i32] { w.i(v); }
        for s in p.psp {
            for v in [s.state, s.tics, s.x, s.y] { w.i(v); }
        }
        w.i(p.didsecret as i32);
    }
    pub(crate) fn do_save(&mut self) {
        self.pending = Pending::None;
        let d = self.save_bytes(&self.save_desc.clone());
        if d.len() > 0x2c000 {
            fatal("Savegame buffer overrun");
        }
        let n = format!("doomsav{}.dsg", self.save_slot);
        self.store.write(&n, &d);
        self.save_desc.clear();
        self.say(self.localplayer, "game saved");
    }
    pub(crate) fn do_load(&mut self, slot: i32) {
        self.pending = Pending::None;
        let name = format!("doomsav{slot}.dsg");
        let Some(d) = self.store.read(&name) else { fatal(format!("Couldn't read file {name}")) };
        if d.len() < 50 {
            fatal("Bad savegame");
        }
        let mut want = self.version_text().into_bytes();
        want.push(0);
        if d[24..24 + want.len()] != want[..] {
            return;
        }
        self.skill = d[40] as i8 as i32;
        let (e, m) = (d[41] as i32, d[42] as i32);
        for i in 0..4 {
            self.ingame[i] = d[43 + i] != 0;
        }
        self.init_new(self.skill, e, m);
        self.leveltime = (d[47] as i32) << 16 | (d[48] as i32) << 8 | d[49] as i32;
        let mut r = R { d: &d, p: 50 };
        for i in 0..4 {
            if self.ingame[i] {
                r.align();
                self.get_player(&mut r, i);
            }
        }
        for s in self.sectors.iter_mut() {
            s.floor = r.h() << 16;
            s.ceil = r.h() << 16;
            s.floorpic = r.h();
            s.ceilpic = r.h();
            s.light = r.h() as i16;
            s.special = r.h() as i16;
            s.tag = r.h() as i16;
            s.mover = None;
            s.heard = NIL;
        }
        for l in self.lines.iter_mut() {
            l.flags = r.h() as i16;
            l.special = r.h() as i16;
            l.tag = r.h() as i16;
            for sd in l.side.into_iter().filter(|&s| s >= 0) {
                let s = &mut self.sides[sd as usize];
                s.xoff = r.h() << 16;
                s.yoff = r.h() << 16;
                s.top = r.h();
                s.bottom = r.h();
                s.mid = r.h();
            }
        }
        // the fresh level's objects and movers go
        let first = self.obj.base;
        for k in 0..self.obj.v.len() as u32 {
            if !self.obj[first.wrapping_add(k)].removed {
                self.remove(first.wrapping_add(k));
            }
        }
        self.obj = Objs { base: first.wrapping_add(self.obj.v.len() as u32), v: Vec::new() };
        self.turns.clear();
        self.movers.clear();
        self.ceilings = [None; 30];
        self.lifts = [None; 30];
        loop {
            match r.b() {
                0 => break,
                1 => self.get_object(&mut r),
                n => fatal(format!("Unknown object class {n} in savegame")),
            }
        }
        self.get_movers(&mut r);
        if r.b() != 0x1d {
            fatal("Bad savegame");
        }
    }
    fn get_player(&mut self, r: &mut R, i: usize) {
        let p = &mut self.players[i];
        r.skip(4);
        p.life = r.i();
        p.cmd.forward = r.b() as i8;
        p.cmd.side = r.b() as i8;
        p.cmd.turn = r.h() as i16;
        p.cmd.check = r.h();
        p.cmd.chat = r.b() as u8;
        p.cmd.buttons = r.b() as u8;
        for v in [&mut p.viewz, &mut p.viewheight, &mut p.deltaview, &mut p.bob, &mut p.health, &mut p.armor, &mut p.armortype] { *v = r.i(); }
        for v in p.powers.iter_mut() { *v = r.i(); }
        for v in p.keys.iter_mut() { *v = r.i() != 0; }
        p.backpack = r.i() != 0;
        for v in p.frags.iter_mut() { *v = r.i(); }
        p.weapon = r.i();
        p.pending = r.i();
        for v in p.owned.iter_mut() { *v = r.i() != 0; }
        for v in p.ammo.iter_mut() { *v = r.i(); }
        for v in p.maxammo.iter_mut() { *v = r.i(); }
        p.attackdown = r.i() != 0;
        p.usedown = r.i() != 0;
        p.cheats = r.i();
        p.refire = r.i();
        p.kills = r.i();
        p.items = r.i();
        p.secrets = r.i();
        r.skip(4);
        p.damagecount = r.i();
        p.bonuscount = r.i();
        r.skip(4);
        p.extralight = r.i();
        p.fixedcolormap = r.i();
        r.skip(4);
        for s in p.psp.iter_mut() {
            s.state = r.i();
            s.tics = r.i();
            s.x = r.i();
            s.y = r.i();
        }
        p.didsecret = r.i() != 0;
        p.mo = NIL;
        p.attacker = NIL;
        p.message = None;
    }
    fn get_object(&mut self, r: &mut R) {
        r.align();
        r.need(154);
        let d = &r.d[r.p..r.p + 154];
        let g = |o: usize| i32le(d, o);
        let id = self.obj.base.wrapping_add(self.obj.v.len() as u32);
        let o = Obj {
            x: g(12), y: g(16), z: g(20), angle: g(32) as u32, sprite: g(36), frame: g(40), radius: g(64), height: g(68), momx: g(72), momy: g(76), momz: g(80),
            typ: g(88), tics: g(96), state: g(100), flags: g(104) as u32, health: g(108), movedir: g(112), movecount: g(116), reaction: g(124), threshold: g(128),
            player: g(132) - 1, lastlook: g(136), spawn: MapThing { x: i16le(d, 140), y: i16le(d, 142), angle: i16le(d, 144), typ: i16le(d, 146), options: i16le(d, 148) },
            floorz: 0, ceilingz: 0, target: NIL, tracer: NIL, sub: 0, sector: 0, snext: NIL, sprev: NIL, bnext: NIL, bprev: NIL, removed: false, id,
        };
        r.p += 154;
        self.obj.v.push(o);
        self.link(id);
        let s = self.sectors[self.obj[id].sector as usize];
        self.obj[id].floorz = s.floor;
        self.obj[id].ceilingz = s.ceil;
        if (0..4).contains(&o.player) {
            self.players[o.player as usize].mo = id;
        }
        self.turns.push(Turn::Obj(id));
    }
    fn get_movers(&mut self, r: &mut R) {
        loop {
            let kind = r.b();
            if kind == 7 {
                return;
            }
            if !(0..7).contains(&kind) {
                fatal(format!("Unknown special {kind} in savegame"));
            }
            r.align();
            r.skip(8);
            let running = r.i() != 0;
            let m = match kind {
                0 => {
                    let mut c = Ceiling { typ: r.i(), sector: r.i() as u32, bottom: r.i(), top: r.i(), speed: r.i(), crush: r.i(), dir: r.i(), tag: r.i(), olddir: r.i() };
                    if !running {
                        c.dir = 0;
                    }
                    Mover::Ceiling(c)
                }
                1 => Mover::Door(Door { typ: r.i(), sector: r.i() as u32, top: r.i(), speed: r.i(), dir: r.i(), wait: r.i(), count: r.i() }),
                2 => Mover::Floor(Floor { typ: r.i(), crush: r.i(), sector: r.i() as u32, dir: r.i(), special: r.i(), flat: r.h(), dest: r.i(), speed: r.i() }),
                3 => Mover::Lift(Lift { sector: r.i() as u32, speed: r.i(), low: r.i(), high: r.i(), wait: r.i(), count: r.i(), status: r.i(), oldstatus: r.i(), crush: r.i(), tag: r.i(), typ: r.i() }),
                4 => Mover::Broken { sector: r.i() as u32, count: r.i(), max: r.i(), min: r.i(), maxt: r.i(), mint: r.i() },
                5 => Mover::Strobe { sector: r.i() as u32, count: r.i(), min: r.i(), max: r.i(), dark: r.i(), bright: r.i() },
                _ => Mover::Glow { sector: r.i() as u32, min: r.i(), max: r.i(), dir: r.i() },
            };
            let id = self.movers.len() as u32;
            let (sector, attach) = match m {
                Mover::Ceiling(c) => (c.sector, true),
                Mover::Door(c) => (c.sector, true),
                Mover::Floor(c) => (c.sector, true),
                Mover::Lift(c) => (c.sector, true),
                Mover::Broken { sector, .. } | Mover::Strobe { sector, .. } | Mover::Glow { sector, .. } | Mover::Fire { sector, .. } => (sector, false),
            };
            if sector as usize >= self.sectors.len() {
                fatal("Bad savegame");
            }
            self.movers.push(MoverSlot { m, removed: false });
            self.turns.push(Turn::Mover(id));
            if attach {
                self.sectors[sector as usize].mover = Some(id);
            }
            match m {
                Mover::Ceiling(_) => self.list_ceiling(id),
                Mover::Lift(_) => match self.lifts.iter().position(|c| c.is_none()) {
                    Some(p) => self.lifts[p] = Some(id),
                    None => fatal("too many lifts"),
                },
                _ => {}
            }
        }
    }
}
