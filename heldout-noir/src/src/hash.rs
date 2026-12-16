//! Per-tic state hash and JSON state dump (spec 14). One field walker serves both.
use crate::game::*;
use crate::spec::Kind;
use std::fmt::Write;

pub trait Sink {
    fn v(&mut self, name: &str, v: i32);
    fn open(&mut self, _name: &str, _arr: bool) {}
    fn close(&mut self, _arr: bool) {}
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

#[derive(Default)]
struct Json {
    s: String,
    comma: bool,
}
impl Json {
    fn name(&mut self, n: &str) {
        if self.comma {
            self.s.push(',');
        }
        if !n.is_empty() {
            let _ = write!(self.s, "\"{}\":", n);
        }
        self.comma = true;
    }
}
impl Sink for Json {
    fn v(&mut self, n: &str, v: i32) {
        self.name(n);
        let _ = write!(self.s, "{}", v);
    }
    fn open(&mut self, n: &str, arr: bool) {
        self.name(n);
        self.s.push(if arr { '[' } else { '{' });
        self.comma = false;
    }
    fn close(&mut self, arr: bool) {
        self.s.push(if arr { ']' } else { '}' });
        self.comma = true;
    }
}

fn arr<S: Sink>(s: &mut S, n: &str, v: impl Iterator<Item = i32>) {
    s.open(n, true);
    for x in v {
        s.v("", x);
    }
    s.close(true);
}

impl Game {
    fn mobj_index(&self) -> (Vec<usize>, Vec<i32>) {
        let mut idx = vec![-1; self.mo.len()];
        let mut list = vec![];
        for t in &self.thinkers {
            if let Th::Mobj(m) = *t {
                if !self.mo[m].removed {
                    idx[m] = list.len() as i32;
                    list.push(m);
                }
            }
        }
        (list, idx)
    }

    fn walk_p<S: Sink>(&self, s: &mut S, ix: &dyn Fn(usize) -> i32) {
        for i in 0..4 {
            s.open("", false);
            s.v("playeringame", self.playeringame[i] as i32);
            if self.playeringame[i] {
                let p = &self.players[i];
                s.v("playerstate", p.playerstate);
                s.v("mo", ix(p.mo));
                let o = &self.mo[p.mo];
                for (n, v) in [
                    ("mo.x", o.x), ("mo.y", o.y), ("mo.z", o.z), ("mo.angle", o.angle as i32), ("mo.momx", o.momx),
                    ("mo.momy", o.momy), ("mo.momz", o.momz), ("viewz", p.viewz), ("viewheight", p.viewheight),
                    ("deltaviewheight", p.deltaviewheight), ("bob", p.bob), ("health", p.health),
                    ("armorpoints", p.armorpoints), ("armortype", p.armortype), ("readyweapon", p.readyweapon),
                    ("pendingweapon", p.pendingweapon),
                ] {
                    s.v(n, v);
                }
                arr(s, "ammo", p.ammo.iter().copied());
                arr(s, "maxammo", p.maxammo.iter().copied());
                arr(s, "weaponowned", p.weaponowned.iter().map(|&b| b as i32));
                arr(s, "cards", p.cards.iter().map(|&b| b as i32));
                arr(s, "powers", p.powers.iter().copied());
                for (n, v) in [
                    ("backpack", p.backpack as i32), ("killcount", p.killcount), ("itemcount", p.itemcount),
                    ("secretcount", p.secretcount), ("damagecount", p.damagecount), ("bonuscount", p.bonuscount),
                    ("extralight", p.extralight), ("fixedcolormap", p.fixedcolormap), ("refire", p.refire),
                    ("attackdown", p.attackdown as i32), ("usedown", p.usedown as i32), ("cheats", p.cheats),
                    ("attacker", ix(p.attacker)),
                ] {
                    s.v(n, v);
                }
                s.open("psprites", true);
                for ps in &p.psprites {
                    s.open("", false);
                    s.v("state", if ps.state == 0 { -1 } else { ps.state as i32 });
                    s.v("tics", ps.tics);
                    s.v("sx", ps.sx);
                    s.v("sy", ps.sy);
                    s.close(false);
                }
                s.close(true);
            }
            s.close(false);
        }
    }

    fn walk_m<S: Sink>(&self, s: &mut S, list: &[usize], ix: &dyn Fn(usize) -> i32) {
        for &m in list {
            let o = &self.mo[m];
            s.open("", false);
            for (n, v) in [
                ("type", o.typ as i32), ("x", o.x), ("y", o.y), ("z", o.z), ("angle", o.angle as i32), ("momx", o.momx),
                ("momy", o.momy), ("momz", o.momz), ("floorz", o.floorz), ("ceilingz", o.ceilingz), ("radius", o.radius),
                ("height", o.height), ("health", o.health), ("state", o.state as i32), ("tics", o.tics),
                ("sprite", o.sprite), ("frame", o.frame), ("flags", o.flags), ("movedir", o.movedir),
                ("movecount", o.movecount), ("reactiontime", o.reactiontime), ("threshold", o.threshold),
                ("lastlook", o.lastlook), ("target", ix(o.target)), ("tracer", ix(o.tracer)),
                ("player", if o.player == NIL { -1 } else { o.player as i32 }),
            ] {
                s.v(n, v);
            }
            s.close(false);
        }
    }

    fn walk_s<S: Sink>(&self, s: &mut S, ix: &dyn Fn(usize) -> i32) {
        for c in &self.sectors {
            s.open("", false);
            for (n, v) in [
                ("floorheight", c.floorheight), ("ceilingheight", c.ceilingheight), ("lightlevel", c.lightlevel),
                ("special", c.special), ("tag", c.tag), ("floorpic", c.floorpic), ("ceilingpic", c.ceilingpic),
                ("specialdata", (c.specialdata != NIL) as i32), ("soundtraversed", c.soundtraversed),
                ("soundtarget", ix(c.soundtarget)),
            ] {
                s.v(n, v);
            }
            s.close(false);
        }
    }

    fn walk_l<S: Sink>(&self, s: &mut S, part: u32) {
        if part & 1 != 0 {
            for l in &self.lines {
                s.open("", false);
                s.v("special", l.special);
                s.v("flags", l.flags & !ML_MAPPED);
                s.close(false);
            }
        }
        if part & 2 != 0 {
            for d in &self.sides {
                s.open("", false);
                s.v("textureoffset", d.textureoffset);
                s.v("rowoffset", d.rowoffset);
                s.v("toptexture", d.top);
                s.v("bottomtexture", d.bottom);
                s.v("midtexture", d.mid);
                s.close(false);
            }
        }
    }

    fn walk_t<S: Sink>(&self, s: &mut S) {
        for t in &self.thinkers {
            let Th::Spec(i) = *t else { continue };
            let q = &self.specials[i];
            if q.removed {
                continue;
            }
            let sec = ("sector", q.sector as i32);
            s.open("", false);
            s.v("kind", q.kind as i32);
            let f: &[(&str, i32)] = match q.kind {
                Kind::Door => &[
                    ("type", q.typ), sec, ("topheight", q.topheight), ("speed", q.speed), ("direction", q.direction),
                    ("topwait", q.topwait), ("topcountdown", q.topcountdown),
                ],
                Kind::Floor => &[
                    ("type", q.typ), ("crush", q.crush), sec, ("direction", q.direction), ("newspecial", q.newspecial),
                    ("texture", q.texture), ("floordestheight", q.floordestheight), ("speed", q.speed),
                ],
                Kind::Ceiling => &[
                    ("type", q.typ), sec, ("bottomheight", q.bottomheight), ("topheight", q.topheight), ("speed", q.speed),
                    ("crush", q.crush), ("direction", q.direction), ("tag", q.tag), ("olddirection", q.olddirection),
                ],
                Kind::Plat => &[
                    sec, ("speed", q.speed), ("low", q.low), ("high", q.high), ("wait", q.wait), ("count", q.count),
                    ("status", q.status), ("oldstatus", q.oldstatus), ("crush", q.crush), ("tag", q.tag), ("type", q.typ),
                ],
                Kind::Flash => &[
                    sec, ("count", q.count), ("maxlight", q.maxlight), ("minlight", q.minlight), ("maxtime", q.maxtime),
                    ("mintime", q.mintime),
                ],
                Kind::Strobe => &[
                    sec, ("count", q.count), ("minlight", q.minlight), ("maxlight", q.maxlight), ("darktime", q.darktime),
                    ("brighttime", q.brighttime),
                ],
                Kind::Glow => {
                    &[sec, ("minlight", q.minlight), ("maxlight", q.maxlight), ("direction", q.direction)]
                }
                Kind::Flicker => &[sec, ("count", q.count), ("maxlight", q.maxlight), ("minlight", q.minlight)],
            };
            for (n, v) in f {
                s.v(n, *v);
            }
            s.close(false);
        }
    }

    pub fn hash_line(&self) -> String {
        let (list, idx) = self.mobj_index();
        let ix = |m: usize| if m == NIL { -1 } else { idx[m] };
        let mut h: [Fnv; 6] = std::array::from_fn(|_| Fnv::new());
        h[0].v("", self.prndindex as i32);
        self.walk_p(&mut h[1], &ix);
        h[2].v("", list.len() as i32);
        self.walk_m(&mut h[2], &list, &ix);
        self.walk_s(&mut h[3], &ix);
        self.walk_l(&mut h[4], 3);
        self.walk_t(&mut h[5]);
        h[5].v("", self.m.numspechit);
        let mut all = Fnv::new();
        for v in [self.leveltime, self.gametic, self.gameepisode, self.gamemap] {
            all.v("", v);
        }
        for x in &h {
            all.v("", x.0 as i32);
        }
        format!(
            "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
            self.gametic, self.gameepisode, self.gamemap, self.leveltime, self.prndindex, h[1].0, h[2].0, h[3].0, h[4].0,
            h[5].0, all.0
        )
    }

    pub fn state_json(&self) -> String {
        let (list, idx) = self.mobj_index();
        let ix = |m: usize| if m == NIL { -1 } else { idx[m] };
        let mut s = Json::default();
        s.open("", false);
        for (n, v) in [
            ("gametic", self.gametic), ("leveltime", self.leveltime), ("gameepisode", self.gameepisode),
            ("gamemap", self.gamemap), ("R", self.prndindex as i32),
        ] {
            s.v(n, v);
        }
        s.open("P", true);
        self.walk_p(&mut s, &ix);
        s.close(true);
        s.open("M", true);
        self.walk_m(&mut s, &list, &ix);
        s.close(true);
        s.open("S", true);
        self.walk_s(&mut s, &ix);
        s.close(true);
        s.open("L", false);
        s.open("lines", true);
        self.walk_l(&mut s, 1);
        s.close(true);
        s.open("sides", true);
        self.walk_l(&mut s, 2);
        s.close(true);
        s.close(false);
        s.open("T", true);
        self.walk_t(&mut s);
        s.close(true);
        s.v("numspechit", self.m.numspechit);
        s.close(false);
        s.s
    }
}
