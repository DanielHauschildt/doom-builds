//! Chapter 14: per-tic state hash and state dump.
use crate::game::*;
use std::fmt::Write;

trait Sink {
    fn obj(&mut self) {}
    fn f(&mut self, name: &str, v: i32);
    fn arr(&mut self, name: &str, v: &[i32]) { for x in v { self.f(name, *x); } }
}
pub struct Fnv(pub u32);
impl Fnv {
    pub fn new() -> Fnv { Fnv(0x811C_9DC5) }
    #[inline] pub fn i(&mut self, v: i32) { for b in v.to_le_bytes() { self.0 = (self.0 ^ b as u32).wrapping_mul(0x0100_0193); } }
}
impl Sink for Fnv { #[inline] fn f(&mut self, _: &str, v: i32) { self.i(v); } }
/// Array of JSON objects, one per `obj()` call.
struct Json(String);
impl Sink for Json {
    fn obj(&mut self) { if self.0.is_empty() { self.0.push('{'); } else { self.0.push_str("},\n{"); } }
    fn f(&mut self, n: &str, v: i32) { self.sep(); let _ = write!(self.0, "\"{n}\":{v}"); }
    fn arr(&mut self, n: &str, v: &[i32]) { self.sep(); let _ = write!(self.0, "\"{n}\":{v:?}"); }
}
impl Json {
    fn sep(&mut self) { if self.0.is_empty() { self.0.push('{'); } else if !self.0.ends_with('{') { self.0.push(','); } }
    fn done(self) -> String { if self.0.is_empty() { "[]".into() } else { format!("[{}}}]", self.0) } }
}

impl Game {
    /// mobj id → position in the enumeration (-1 = removed).
    fn enumeration(&self) -> (Vec<usize>, Vec<i32>) {
        let live = self.live_mobjs();
        let mut idx = vec![-1; self.mobjs.len()];
        for (i, &m) in live.iter().enumerate() { idx[m] = i as i32; }
        (live, idx)
    }
    fn sec_p(&self, h: &mut dyn Sink, ix: &dyn Fn(usize) -> i32) {
        for i in 0..4 {
            h.obj();
            h.f("ingame", self.playeringame[i] as i32);
            if !self.playeringame[i] { continue; }
            let p = &self.players[i];
            let m = self.mobjs.get(p.mo).unwrap_or(&ZERO_MOBJ);
            let b = |v: &[bool]| v.iter().map(|&x| x as i32).collect::<Vec<_>>();
            h.f("playerstate", p.playerstate); h.f("mo", ix(p.mo));
            h.f("mo.x", m.x); h.f("mo.y", m.y); h.f("mo.z", m.z); h.f("mo.angle", m.angle as i32);
            h.f("mo.momx", m.momx); h.f("mo.momy", m.momy); h.f("mo.momz", m.momz);
            h.f("viewz", p.viewz); h.f("viewheight", p.viewheight); h.f("deltaviewheight", p.deltaviewheight); h.f("bob", p.bob);
            h.f("health", p.health); h.f("armorpoints", p.armorpoints); h.f("armortype", p.armortype);
            h.f("readyweapon", p.readyweapon as i32); h.f("pendingweapon", p.pendingweapon as i32);
            h.arr("ammo", &p.ammo); h.arr("maxammo", &p.maxammo); h.arr("weaponowned", &b(&p.weaponowned));
            h.arr("cards", &b(&p.cards)); h.arr("powers", &p.powers);
            h.f("backpack", p.backpack as i32); h.f("killcount", p.killcount); h.f("itemcount", p.itemcount); h.f("secretcount", p.secretcount);
            h.f("damagecount", p.damagecount); h.f("bonuscount", p.bonuscount); h.f("extralight", p.extralight); h.f("fixedcolormap", p.fixedcolormap);
            h.f("refire", p.refire); h.f("attackdown", p.attackdown as i32); h.f("usedown", p.usedown as i32); h.f("cheats", p.cheats);
            h.f("attacker", ix(p.attacker));
            for (n, s) in p.psprites.iter().enumerate() {
                h.f(["psprites[0].state", "psprites[1].state"][n], if s.state == 0 { -1 } else { s.state as i32 });
                h.f(["psprites[0].tics", "psprites[1].tics"][n], s.tics);
                h.f(["psprites[0].sx", "psprites[1].sx"][n], s.sx);
                h.f(["psprites[0].sy", "psprites[1].sy"][n], s.sy);
            }
        }
    }
    fn sec_m(&self, h: &mut dyn Sink, live: &[usize], ix: &dyn Fn(usize) -> i32) {
        for &i in live {
            let m = &self.mobjs[i];
            h.obj();
            h.f("type", m.typ as i32); h.f("x", m.x); h.f("y", m.y); h.f("z", m.z); h.f("angle", m.angle as i32);
            h.f("momx", m.momx); h.f("momy", m.momy); h.f("momz", m.momz); h.f("floorz", m.floorz); h.f("ceilingz", m.ceilingz);
            h.f("radius", m.radius); h.f("height", m.height); h.f("health", m.health); h.f("state", m.state as i32); h.f("tics", m.tics);
            h.f("sprite", m.sprite); h.f("frame", m.frame); h.f("flags", m.flags); h.f("movedir", m.movedir); h.f("movecount", m.movecount);
            h.f("reactiontime", m.reactiontime); h.f("threshold", m.threshold); h.f("lastlook", m.lastlook);
            h.f("target", ix(m.target)); h.f("tracer", ix(m.tracer)); h.f("player", if m.player == NIL { -1 } else { m.player as i32 });
        }
    }
    fn sec_s(&self, h: &mut dyn Sink, ix: &dyn Fn(usize) -> i32) {
        for s in &self.sectors {
            h.obj();
            h.f("floorheight", s.floorheight); h.f("ceilingheight", s.ceilingheight); h.f("lightlevel", s.lightlevel); h.f("special", s.special);
            h.f("tag", s.tag); h.f("floorpic", s.floorpic); h.f("ceilingpic", s.ceilingpic); h.f("specialdata", (s.specialdata != NIL) as i32);
            h.f("soundtraversed", s.soundtraversed); h.f("soundtarget", ix(s.soundtarget));
        }
    }
    fn sec_l(&self, h: &mut dyn Sink) {
        for l in &self.lines { h.obj(); h.f("special", l.special); h.f("flags", l.flags & !0x100); }
        for s in &self.sides {
            h.obj();
            h.f("textureoffset", s.textureoffset); h.f("rowoffset", s.rowoffset);
            h.f("toptexture", s.top); h.f("bottomtexture", s.bottom); h.f("midtexture", s.mid);
        }
    }
    fn sec_t(&self, h: &mut dyn Sink) {
        let mut t = self.thinkers[0].next;
        while t != 0 {
            let th = &self.thinkers[t];
            t = th.next;
            if th.func == Func::Removed || matches!(th.data, ThData::Mobj(_)) { continue; }
            h.obj();
            macro_rules! rec { ($k:expr, $v:expr, $($f:ident => $n:expr),*) => {{ h.f("kind", $k); $( h.f($n, $v.$f as i32); )* }}; }
            match th.data {
                ThData::Door(d) => rec!(1, d, typ => "type", sector => "sector", topheight => "topheight", speed => "speed", direction => "direction", topwait => "topwait", topcountdown => "topcountdown"),
                ThData::Floor(d) => rec!(2, d, typ => "type", crush => "crush", sector => "sector", direction => "direction", newspecial => "newspecial", texture => "texture", dest => "floordestheight", speed => "speed"),
                ThData::Ceiling(d) => rec!(3, d, typ => "type", sector => "sector", bottomheight => "bottomheight", topheight => "topheight", speed => "speed", crush => "crush", direction => "direction", tag => "tag", olddirection => "olddirection"),
                ThData::Plat(d) => rec!(4, d, sector => "sector", speed => "speed", low => "low", high => "high", wait => "wait", count => "count", status => "status", oldstatus => "oldstatus", crush => "crush", tag => "tag", typ => "type"),
                ThData::Flash(d) => rec!(5, d, sector => "sector", count => "count", maxlight => "maxlight", minlight => "minlight", maxtime => "maxtime", mintime => "mintime"),
                ThData::Strobe(d) => rec!(6, d, sector => "sector", count => "count", minlight => "minlight", maxlight => "maxlight", darktime => "darktime", brighttime => "brighttime"),
                ThData::Glow(d) => rec!(7, d, sector => "sector", minlight => "minlight", maxlight => "maxlight", direction => "direction"),
                ThData::Flicker(d) => rec!(8, d, sector => "sector", count => "count", maxlight => "maxlight", minlight => "minlight"),
                ThData::Mobj(_) => {}
            }
        }
        h.f("numspechit", self.numspechit);
    }
    pub fn hash_line(&self) -> String {
        let (live, idx) = self.enumeration();
        let ix = |m: usize| if m == NIL { -1 } else { idx.get(m).copied().unwrap_or(-1) };
        let mut hs = [Fnv::new().0; 6];
        let mut h = Fnv::new(); h.i(self.prndindex as i32); hs[0] = h.0;
        let mut h = Fnv::new(); self.sec_p(&mut h, &ix); hs[1] = h.0;
        let mut h = Fnv::new(); h.i(live.len() as i32); self.sec_m(&mut h, &live, &ix); hs[2] = h.0;
        let mut h = Fnv::new(); self.sec_s(&mut h, &ix); hs[3] = h.0;
        let mut h = Fnv::new(); self.sec_l(&mut h); hs[4] = h.0;
        let mut h = Fnv::new(); self.sec_t(&mut h); hs[5] = h.0;
        let mut a = Fnv::new();
        for v in [self.leveltime, self.gametic, self.gameepisode, self.gamemap] { a.i(v); }
        for v in hs { a.i(v as i32); }
        format!("{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n", self.gametic, self.gameepisode, self.gamemap,
            self.leveltime, self.prndindex, hs[1], hs[2], hs[3], hs[4], hs[5], a.0)
    }
    pub fn state_json(&self) -> String {
        let (live, idx) = self.enumeration();
        let ix = |m: usize| if m == NIL { -1 } else { idx.get(m).copied().unwrap_or(-1) };
        let mut o = format!("{{\"gametic\":{},\"leveltime\":{},\"gameepisode\":{},\"gamemap\":{},\"R\":[{}]", self.gametic, self.leveltime, self.gameepisode, self.gamemap, self.prndindex);
        let mut add = |n: &str, f: &dyn Fn(&mut Json)| { let mut j = Json(String::new()); f(&mut j); let _ = write!(o, ",\n\"{n}\":{}", j.done()); };
        add("P", &|j| self.sec_p(j, &ix));
        add("M", &|j| self.sec_m(j, &live, &ix));
        add("S", &|j| self.sec_s(j, &ix));
        add("L", &|j| self.sec_l(j));
        add("T", &|j| self.sec_t(j));
        o.push_str("}\n");
        o
    }
}
