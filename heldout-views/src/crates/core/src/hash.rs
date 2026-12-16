//! Chapter 14: the state check.
use crate::*;
use std::fmt::Write;

/// Receives the values of a section: as a checksum, or with their names as JSON.
trait Out {
    fn v(&mut self, name: &str, v: i32);
    fn open(&mut self, _name: &str) {}
    fn close(&mut self) {}
}
struct Fnv(u32);
impl Out for Fnv {
    #[inline]
    fn v(&mut self, _: &str, v: i32) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(0x0100_0193);
        }
    }
}
struct Json { s: String, first: bool }
impl Json {
    fn sep(&mut self) {
        if !self.first {
            self.s.push(',');
        }
        self.first = false;
    }
}
impl Out for Json {
    fn v(&mut self, name: &str, v: i32) {
        self.sep();
        let _ = write!(self.s, "\"{name}\":{v}");
    }
    fn open(&mut self, name: &str) {
        self.sep();
        let _ = write!(self.s, "\n\"{name}\":{{");
        self.first = true;
    }
    fn close(&mut self) {
        self.s.push('}');
        self.first = false;
    }
}
pub struct Hashes { pub r: u32, pub p: u32, pub m: u32, pub s: u32, pub l: u32, pub t: u32, pub all: u32 }

impl Game {
    /// Numbers of the objects that still exist.
    fn numbering(&self) -> Vec<i32> {
        let mut n = 0;
        self.obj.v.iter().map(|o| if o.removed { -1 } else { n += 1; n - 1 }).collect()
    }
    fn put_players(&self, h: &mut dyn Out, num: &dyn Fn(Id) -> i32) {
        for i in 0..4 {
            h.open(&format!("player {i}"));
            h.v("in game", self.ingame[i] as i32);
            if self.ingame[i] {
                let p = &self.players[i];
                h.v("life", p.life);
                h.v("body", num(p.mo));
                let z = [0i32; 7];
                let b = if self.obj.valid(p.mo) { let o = &self.obj[p.mo]; [o.x, o.y, o.z, o.angle as i32, o.momx, o.momy, o.momz] } else { z };
                for (n, v) in ["x", "y", "z", "angle", "momx", "momy", "momz"].iter().zip(b) {
                    h.v(n, v);
                }
                h.v("viewz", p.viewz);
                h.v("viewheight", p.viewheight);
                h.v("deltaviewheight", p.deltaview);
                h.v("bob", p.bob);
                h.v("health", p.health);
                h.v("armor", p.armor);
                h.v("armor class", p.armortype);
                h.v("weapon", p.weapon);
                h.v("next weapon", p.pending);
                for k in 0..4 { h.v(&format!("ammo {k}"), p.ammo[k]); }
                for k in 0..4 { h.v(&format!("max ammo {k}"), p.maxammo[k]); }
                for k in 0..9 { h.v(&format!("owns weapon {k}"), p.owned[k] as i32); }
                for k in 0..6 { h.v(&format!("key {k}"), p.keys[k] as i32); }
                for k in 0..6 { h.v(&format!("power {k}"), p.powers[k]); }
                h.v("backpack", p.backpack as i32);
                h.v("kills", p.kills);
                h.v("items", p.items);
                h.v("secrets", p.secrets);
                h.v("red flash", p.damagecount);
                h.v("pickup flash", p.bonuscount);
                h.v("extra light", p.extralight);
                h.v("fixed light table", p.fixedcolormap);
                h.v("refire", p.refire);
                h.v("fire held", p.attackdown as i32);
                h.v("use held", p.usedown as i32);
                h.v("cheats", p.cheats);
                h.v("attacker", num(p.attacker));
                for (k, s) in p.psp.iter().enumerate() {
                    h.v(&format!("picture {k} state"), if s.state == 0 { -1 } else { s.state });
                    h.v(&format!("picture {k} tics"), s.tics);
                    h.v(&format!("picture {k} x"), s.x);
                    h.v(&format!("picture {k} y"), s.y);
                }
            }
            h.close();
        }
    }
    fn put_objects(&self, h: &mut dyn Out, num: &dyn Fn(Id) -> i32) {
        h.v("count", self.obj.v.iter().filter(|o| !o.removed).count() as i32);
        let names = ["type", "x", "y", "z", "angle", "momx", "momy", "momz", "floorz", "ceilingz", "radius", "height", "health", "state", "tics", "sprite",
            "frame", "flags", "movedir", "movecount", "reaction", "threshold", "lastlook", "target", "tracer", "player"];
        for o in self.obj.v.iter().filter(|o| !o.removed) {
            let vals = [o.typ, o.x, o.y, o.z, o.angle as i32, o.momx, o.momy, o.momz, o.floorz, o.ceilingz, o.radius, o.height, o.health, o.state, o.tics,
                o.sprite, o.frame, o.flags as i32, o.movedir, o.movecount, o.reaction, o.threshold, o.lastlook, num(o.target), num(o.tracer), o.player];
            h.open("");
            for (n, v) in names.iter().zip(vals) {
                h.v(n, v);
            }
            h.close();
        }
    }
    fn put_sectors(&self, h: &mut dyn Out, num: &dyn Fn(Id) -> i32) {
        for s in &self.sectors {
            h.open("");
            for (n, v) in [("floor", s.floor), ("ceiling", s.ceil), ("light", s.light as i32), ("special", s.special as i32), ("tag", s.tag as i32), ("floor flat", s.floorpic),
                ("ceiling flat", s.ceilpic), ("mover attached", s.mover.is_some() as i32), ("noise", s.noise), ("heard", num(s.heard))] {
                h.v(n, v);
            }
            h.close();
        }
    }
    fn put_lines(&self, h: &mut dyn Out) {
        for l in &self.lines {
            h.open("");
            h.v("special", l.special as i32);
            h.v("flags", (l.flags & !ML_MAPPED) as i32);
            h.close();
        }
        for s in &self.sides {
            h.open("");
            for (n, v) in [("x offset", s.xoff), ("y offset", s.yoff), ("upper", s.top), ("lower", s.bottom), ("middle", s.mid)] {
                h.v(n, v);
            }
            h.close();
        }
    }
    fn put_movers(&self, h: &mut dyn Out) {
        for m in self.movers.iter().filter(|m| !m.removed) {
            h.open("");
            let mut f = |k: i32, v: &[i32]| {
                h.v("kind", k);
                for (i, x) in v.iter().enumerate() {
                    h.v(&format!("value {i}"), *x);
                }
            };
            match m.m {
                Mover::Door(d) => f(1, &[d.typ, d.sector as i32, d.top, d.speed, d.dir, d.wait, d.count]),
                Mover::Floor(d) => f(2, &[d.typ, d.crush, d.sector as i32, d.dir, d.special, d.flat, d.dest, d.speed]),
                Mover::Ceiling(d) => f(3, &[d.typ, d.sector as i32, d.bottom, d.top, d.speed, d.crush, d.dir, d.tag, d.olddir]),
                Mover::Lift(d) => f(4, &[d.sector as i32, d.speed, d.low, d.high, d.wait, d.count, d.status, d.oldstatus, d.crush, d.tag, d.typ]),
                Mover::Broken { sector, count, max, min, maxt, mint } => f(5, &[sector as i32, count, max, min, maxt, mint]),
                Mover::Strobe { sector, count, min, max, dark, bright } => f(6, &[sector as i32, count, min, max, dark, bright]),
                Mover::Glow { sector, min, max, dir } => f(7, &[sector as i32, min, max, dir]),
                Mover::Fire { sector, count, max, min } => f(8, &[sector as i32, count, max, min]),
            }
            h.close();
        }
        h.v("touched lines", self.tm.numspec);
    }
    /// `tic`: the game clock before the tic.
    pub fn hashes(&self, tic: i32) -> Hashes {
        let nums = self.numbering();
        let num = |id: Id| if self.obj.valid(id) { nums[(id - self.obj.base) as usize] } else { -1 };
        let run = |f: &dyn Fn(&mut dyn Out)| {
            let mut h = Fnv(0x811C_9DC5);
            f(&mut h);
            h.0
        };
        let r = run(&|h| h.v("", self.rnd as i32));
        let p = run(&|h| self.put_players(h, &num));
        let m = run(&|h| self.put_objects(h, &num));
        let s = run(&|h| self.put_sectors(h, &num));
        let l = run(&|h| self.put_lines(h));
        let t = run(&|h| self.put_movers(h));
        let all = run(&|h| {
            for v in [self.leveltime, tic, self.episode, self.map, r as i32, p as i32, m as i32, s as i32, l as i32, t as i32] {
                h.v("", v);
            }
        });
        Hashes { r, p, m, s, l, t, all }
    }
    pub fn hash_line(&self, tic: i32) -> String {
        let h = self.hashes(tic);
        format!("{tic} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n", self.episode, self.map, self.leveltime, self.rnd, h.p, h.m, h.s, h.l, h.t, h.all)
    }
    pub fn dump_json(&self, tic: i32) -> String {
        let nums = self.numbering();
        let num = |id: Id| if self.obj.valid(id) { nums[(id - self.obj.base) as usize] } else { -1 };
        let mut j = Json { s: "{".into(), first: true };
        for (n, v) in [("tic", tic), ("episode", self.episode), ("map", self.map), ("level clock", self.leveltime), ("random", self.rnd as i32)] {
            j.v(n, v);
        }
        let mut sec = |name: &str, f: &dyn Fn(&mut dyn Out)| {
            let mut k = Json { s: String::new(), first: true };
            f(&mut k);
            // blocks without a name get their number
            let mut out = String::new();
            let mut n = 0;
            let mut rest = k.s.as_str();
            while let Some(p) = rest.find("\"\":{") {
                out += &rest[..p];
                let _ = write!(out, "\"{n}\":{{");
                n += 1;
                rest = &rest[p + 4..];
            }
            out += rest;
            j.sep();
            let _ = write!(j.s, "\n\"{name}\":{{{out}}}");
        };
        sec("players", &|h| self.put_players(h, &num));
        sec("objects", &|h| self.put_objects(h, &num));
        sec("sectors", &|h| self.put_sectors(h, &num));
        sec("lines", &|h| self.put_lines(h));
        sec("movers", &|h| self.put_movers(h));
        j.s += "}\n";
        j.s
    }
}
