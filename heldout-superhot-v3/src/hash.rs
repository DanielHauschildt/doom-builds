//! Per-tic state hash and JSON state dump (spec/14).
use crate::game::Game;
use crate::types::*;
use std::fmt::Write;

/// Receives every hashed value in order; records are only structure for the dump.
trait Sink {
    fn rec(&mut self, _name: &str) {}
    fn v(&mut self, name: &str, v: i32);
}

struct Fnv(u32);
impl Fnv {
    fn new() -> Fnv {
        Fnv(0x811C_9DC5)
    }
}
impl Sink for Fnv {
    #[inline]
    fn v(&mut self, _: &str, v: i32) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(0x0100_0193);
        }
    }
}

/// JSON writer: a section is a list of records.
#[derive(Default)]
struct Json {
    out: String,
    open: bool,
    first: bool,
}
impl Json {
    fn finish(mut self) -> String {
        if self.open {
            self.out.push('}');
        }
        format!("[{}]", self.out)
    }
}
impl Sink for Json {
    fn rec(&mut self, name: &str) {
        self.out.push_str(if self.open { "},\n{" } else { "{" });
        self.open = true;
        self.first = false;
        let _ = write!(self.out, "\"record\":\"{name}\"");
    }
    fn v(&mut self, name: &str, v: i32) {
        if !self.open {
            self.rec("header");
        }
        let _ = write!(self.out, ",\"{name}\":{v}");
    }
}

impl Game {
    fn enumerate(&self) -> Vec<i32> {
        let mut idx = vec![-1; self.mo.len()];
        let mut n = 0;
        for t in &self.thinkers {
            if let Th::M(m) = *t {
                if !self.mo[m].removed {
                    idx[m] = n;
                    n += 1;
                }
            }
        }
        idx
    }

    fn sec_p(&self, idx: &[i32], h: &mut impl Sink) {
        let id = |m: usize| if m == NIL { -1 } else { idx[m] };
        for i in 0..4 {
            h.rec("player");
            h.v("playeringame", self.playeringame[i] as i32);
            if !self.playeringame[i] {
                continue;
            }
            let p = &self.players[i];
            h.v("playerstate", p.playerstate as i32);
            h.v("mo", id(p.mo));
            let z = [0; 7];
            let m = self.mo.get(p.mo).map_or(z, |m| [m.x, m.y, m.z, m.angle as i32, m.momx, m.momy, m.momz]);
            for (n, v) in ["mo.x", "mo.y", "mo.z", "mo.angle", "mo.momx", "mo.momy", "mo.momz"].iter().zip(m) {
                h.v(n, v);
            }
            h.v("viewz", p.viewz);
            h.v("viewheight", p.viewheight);
            h.v("deltaviewheight", p.deltaviewheight);
            h.v("bob", p.bob);
            h.v("health", p.health);
            h.v("armorpoints", p.armorpoints);
            h.v("armortype", p.armortype);
            h.v("readyweapon", p.readyweapon as i32);
            h.v("pendingweapon", p.pendingweapon as i32);
            for k in 0..4 {
                h.v(["ammo[0]", "ammo[1]", "ammo[2]", "ammo[3]"][k], p.ammo[k]);
            }
            for k in 0..4 {
                h.v(["maxammo[0]", "maxammo[1]", "maxammo[2]", "maxammo[3]"][k], p.maxammo[k]);
            }
            for k in 0..9 {
                let n = ["weaponowned[0]", "weaponowned[1]", "weaponowned[2]", "weaponowned[3]", "weaponowned[4]",
                    "weaponowned[5]", "weaponowned[6]", "weaponowned[7]", "weaponowned[8]"];
                h.v(n[k], p.weaponowned[k] as i32);
            }
            for k in 0..6 {
                h.v(["cards[0]", "cards[1]", "cards[2]", "cards[3]", "cards[4]", "cards[5]"][k], p.cards[k] as i32);
            }
            for k in 0..6 {
                h.v(["powers[0]", "powers[1]", "powers[2]", "powers[3]", "powers[4]", "powers[5]"][k], p.powers[k]);
            }
            h.v("backpack", p.backpack as i32);
            h.v("killcount", p.killcount);
            h.v("itemcount", p.itemcount);
            h.v("secretcount", p.secretcount);
            h.v("damagecount", p.damagecount);
            h.v("bonuscount", p.bonuscount);
            h.v("extralight", p.extralight);
            h.v("fixedcolormap", p.fixedcolormap);
            h.v("refire", p.refire);
            h.v("attackdown", p.attackdown as i32);
            h.v("usedown", p.usedown as i32);
            h.v("cheats", p.cheats);
            h.v("attacker", id(p.attacker));
            for k in 0..2 {
                let s = &p.psprites[k];
                let n = [
                    ["psprites[0].state", "psprites[0].tics", "psprites[0].sx", "psprites[0].sy"],
                    ["psprites[1].state", "psprites[1].tics", "psprites[1].sx", "psprites[1].sy"],
                ][k];
                h.v(n[0], if s.state == NIL { -1 } else { s.state as i32 });
                h.v(n[1], s.tics);
                h.v(n[2], s.sx);
                h.v(n[3], s.sy);
            }
        }
    }

    fn sec_m(&self, idx: &[i32], h: &mut impl Sink) {
        let id = |m: usize| if m == NIL { -1 } else { idx[m] };
        h.v("count", idx.iter().filter(|&&i| i >= 0).count() as i32);
        for t in &self.thinkers {
            let Th::M(i) = *t else { continue };
            let m = &self.mo[i];
            if m.removed {
                continue;
            }
            h.rec("mobj");
            h.v("type", m.typ as i32);
            h.v("x", m.x);
            h.v("y", m.y);
            h.v("z", m.z);
            h.v("angle", m.angle as i32);
            h.v("momx", m.momx);
            h.v("momy", m.momy);
            h.v("momz", m.momz);
            h.v("floorz", m.floorz);
            h.v("ceilingz", m.ceilingz);
            h.v("radius", m.radius);
            h.v("height", m.height);
            h.v("health", m.health);
            h.v("state", m.state as i32);
            h.v("tics", m.tics);
            h.v("sprite", m.sprite);
            h.v("frame", m.frame);
            h.v("flags", m.flags);
            h.v("movedir", m.movedir);
            h.v("movecount", m.movecount);
            h.v("reactiontime", m.reactiontime);
            h.v("threshold", m.threshold);
            h.v("lastlook", m.lastlook);
            h.v("target", id(m.target));
            h.v("tracer", id(m.tracer));
            h.v("player", if m.player == NIL { -1 } else { m.player as i32 });
        }
    }

    fn sec_s(&self, idx: &[i32], h: &mut impl Sink) {
        for s in &self.sectors {
            h.rec("sector");
            h.v("floorheight", s.floorheight);
            h.v("ceilingheight", s.ceilingheight);
            h.v("lightlevel", s.lightlevel);
            h.v("special", s.special);
            h.v("tag", s.tag);
            h.v("floorpic", s.floorpic);
            h.v("ceilingpic", s.ceilingpic);
            h.v("specialdata", (s.specialdata != NIL) as i32);
            h.v("soundtraversed", s.soundtraversed);
            h.v("soundtarget", if s.soundtarget == NIL { -1 } else { idx[s.soundtarget] });
        }
    }

    fn sec_l(&self, h: &mut impl Sink) {
        for l in &self.lines {
            h.rec("line");
            h.v("special", l.special);
            h.v("flags", l.flags & !ML_MAPPED);
        }
        for s in &self.sides {
            h.rec("side");
            h.v("textureoffset", s.textureoffset);
            h.v("rowoffset", s.rowoffset);
            h.v("toptexture", s.toptexture);
            h.v("bottomtexture", s.bottomtexture);
            h.v("midtexture", s.midtexture);
        }
    }

    fn sec_t(&self, h: &mut impl Sink) {
        for t in &self.thinkers {
            let Th::S(i) = *t else { continue };
            if self.sp[i].removed {
                continue;
            }
            let (name, kind, f): (&str, i32, Vec<(&str, i32)>) = match self.sp[i].sp {
                Sp::Door(d) => (
                    "vldoor",
                    1,
                    vec![
                        ("type", d.typ),
                        ("sector", d.sector as i32),
                        ("topheight", d.topheight),
                        ("speed", d.speed),
                        ("direction", d.direction),
                        ("topwait", d.topwait),
                        ("topcountdown", d.topcountdown),
                    ],
                ),
                Sp::Floor(f) => (
                    "floormove",
                    2,
                    vec![
                        ("type", f.typ),
                        ("crush", f.crush),
                        ("sector", f.sector as i32),
                        ("direction", f.direction),
                        ("newspecial", f.newspecial),
                        ("texture", f.texture),
                        ("floordestheight", f.dest),
                        ("speed", f.speed),
                    ],
                ),
                Sp::Ceiling(c) => (
                    "ceiling",
                    3,
                    vec![
                        ("type", c.typ),
                        ("sector", c.sector as i32),
                        ("bottomheight", c.bottomheight),
                        ("topheight", c.topheight),
                        ("speed", c.speed),
                        ("crush", c.crush),
                        ("direction", c.direction),
                        ("tag", c.tag),
                        ("olddirection", c.olddirection),
                    ],
                ),
                Sp::Plat(p) => (
                    "plat",
                    4,
                    vec![
                        ("sector", p.sector as i32),
                        ("speed", p.speed),
                        ("low", p.low),
                        ("high", p.high),
                        ("wait", p.wait),
                        ("count", p.count),
                        ("status", p.status),
                        ("oldstatus", p.oldstatus),
                        ("crush", p.crush),
                        ("tag", p.tag),
                        ("type", p.typ),
                    ],
                ),
                Sp::Flash(l) => (
                    "lightflash",
                    5,
                    vec![
                        ("sector", l.sector as i32),
                        ("count", l.count),
                        ("maxlight", l.maxlight),
                        ("minlight", l.minlight),
                        ("maxtime", l.a),
                        ("mintime", l.b),
                    ],
                ),
                Sp::Strobe(l) => (
                    "strobe",
                    6,
                    vec![
                        ("sector", l.sector as i32),
                        ("count", l.count),
                        ("minlight", l.minlight),
                        ("maxlight", l.maxlight),
                        ("darktime", l.a),
                        ("brighttime", l.b),
                    ],
                ),
                Sp::Glow(l) => (
                    "glow",
                    7,
                    vec![
                        ("sector", l.sector as i32),
                        ("minlight", l.minlight),
                        ("maxlight", l.maxlight),
                        ("direction", l.b),
                    ],
                ),
                Sp::Flicker(l) => (
                    "fireflicker",
                    8,
                    vec![
                        ("sector", l.sector as i32),
                        ("count", l.count),
                        ("maxlight", l.maxlight),
                        ("minlight", l.minlight),
                    ],
                ),
            };
            h.rec(name);
            h.v("kind", kind);
            for (n, v) in f {
                h.v(n, v);
            }
        }
        h.rec("end");
        h.v("numspechit", self.numspechit);
    }

    pub fn hash_line(&self) -> String {
        let idx = self.enumerate();
        let mut h = [Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new()];
        h[0].v("", self.prndindex as i32);
        self.sec_p(&idx, &mut h[1]);
        self.sec_m(&idx, &mut h[2]);
        self.sec_s(&idx, &mut h[3]);
        self.sec_l(&mut h[4]);
        self.sec_t(&mut h[5]);
        let mut all = Fnv::new();
        for v in [self.leveltime, self.gametic, self.gameepisode, self.gamemap] {
            all.v("", v);
        }
        for s in &h {
            all.v("", s.0 as i32);
        }
        format!(
            "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
            self.gametic, self.gameepisode, self.gamemap, self.leveltime, self.prndindex, h[1].0, h[2].0, h[3].0, h[4].0, h[5].0, all.0
        )
    }

    pub fn state_json(&self) -> String {
        let idx = self.enumerate();
        let run = |f: &dyn Fn(&mut Json)| {
            let mut j = Json::default();
            f(&mut j);
            j.finish()
        };
        format!(
            "{{\"gametic\":{},\"leveltime\":{},\"gameepisode\":{},\"gamemap\":{},\n\"R\":{{\"prndindex\":{}}},\n\"P\":{},\n\"M\":{},\n\"S\":{},\n\"L\":{},\n\"T\":{}}}\n",
            self.gametic,
            self.leveltime,
            self.gameepisode,
            self.gamemap,
            self.prndindex,
            run(&|j| self.sec_p(&idx, j)),
            run(&|j| self.sec_m(&idx, j)),
            run(&|j| self.sec_s(&idx, j)),
            run(&|j| self.sec_l(j)),
            run(&|j| self.sec_t(j)),
        )
    }
}
