//! Per-tic state hash and JSON state dump (spec chapter 14).
use crate::defs::*;
use crate::game::Game;
use std::fmt::Write;

/// Receives the hashed values of one section in order.
trait Sink {
    fn v(&mut self, name: &'static str, v: i32);
    /// Starts a new record (one player, mobj, sector, ...). Not hashed.
    fn rec(&mut self) {}
}

struct Fnv(u32);

impl Sink for Fnv {
    #[inline]
    fn v(&mut self, _: &'static str, v: i32) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(0x0100_0193);
        }
    }
}

struct Json(String);

impl Sink for Json {
    fn v(&mut self, name: &'static str, v: i32) {
        if !self.0.ends_with('{') {
            self.0.push(',');
        }
        write!(self.0, "\"{name}\":{v}").unwrap();
    }
    fn rec(&mut self) {
        if !self.0.is_empty() {
            self.0.push_str("},\n");
        }
        self.0.push('{');
    }
}

/// Positions of the live mobjs in the thinker list.
struct Index {
    order: Vec<usize>,
    idx: Vec<i32>,
}

impl Index {
    fn new(g: &Game) -> Index {
        let order = g.live_mobjs();
        let mut idx = vec![-1; g.m.len()];
        for (i, &m) in order.iter().enumerate() {
            idx[m] = i as i32;
        }
        Index { order, idx }
    }
    fn of(&self, m: usize) -> i32 {
        if m == NIL { -1 } else { self.idx[m] }
    }
}

const SECTIONS: [&str; 6] = ["R", "P", "M", "S", "L", "T"];

fn section(g: &Game, ix: &Index, which: usize, s: &mut impl Sink) {
    match which {
        0 => {
            s.rec();
            s.v("prndindex", g.prndindex as i32);
        }
        1 => players(g, ix, s),
        2 => mobjs(g, ix, s),
        3 => sectors(g, ix, s),
        4 => lines(g, s),
        _ => specials(g, s),
    }
}

fn players(g: &Game, ix: &Index, s: &mut impl Sink) {
    for i in 0..4 {
        s.rec();
        s.v("playeringame", g.playeringame[i] as i32);
        if !g.playeringame[i] {
            continue;
        }
        let p = &g.players[i];
        let m = &g.m[p.mo];
        s.v("playerstate", p.playerstate);
        s.v("mo", ix.of(p.mo));
        s.v("mo.x", m.x);
        s.v("mo.y", m.y);
        s.v("mo.z", m.z);
        s.v("mo.angle", m.angle as i32);
        s.v("mo.momx", m.momx);
        s.v("mo.momy", m.momy);
        s.v("mo.momz", m.momz);
        s.v("viewz", p.viewz);
        s.v("viewheight", p.viewheight);
        s.v("deltaviewheight", p.deltaviewheight);
        s.v("bob", p.bob);
        s.v("health", p.health);
        s.v("armorpoints", p.armorpoints);
        s.v("armortype", p.armortype);
        s.v("readyweapon", p.readyweapon);
        s.v("pendingweapon", p.pendingweapon);
        for (n, v) in ["ammo0", "ammo1", "ammo2", "ammo3"].into_iter().zip(p.ammo) {
            s.v(n, v);
        }
        for (n, v) in ["maxammo0", "maxammo1", "maxammo2", "maxammo3"].into_iter().zip(p.maxammo) {
            s.v(n, v);
        }
        let w = ["weapon0", "weapon1", "weapon2", "weapon3", "weapon4", "weapon5", "weapon6", "weapon7", "weapon8"];
        for (n, v) in w.into_iter().zip(p.weaponowned) {
            s.v(n, v as i32);
        }
        for (n, v) in ["card0", "card1", "card2", "card3", "card4", "card5"].into_iter().zip(p.cards) {
            s.v(n, v as i32);
        }
        for (n, v) in ["power0", "power1", "power2", "power3", "power4", "power5"].into_iter().zip(p.powers) {
            s.v(n, v);
        }
        s.v("backpack", p.backpack as i32);
        s.v("killcount", p.killcount);
        s.v("itemcount", p.itemcount);
        s.v("secretcount", p.secretcount);
        s.v("damagecount", p.damagecount);
        s.v("bonuscount", p.bonuscount);
        s.v("extralight", p.extralight);
        s.v("fixedcolormap", p.fixedcolormap);
        s.v("refire", p.refire);
        s.v("attackdown", p.attackdown as i32);
        s.v("usedown", p.usedown as i32);
        s.v("cheats", p.cheats);
        s.v("attacker", ix.of(p.attacker));
        let names = [["psp0.state", "psp0.tics", "psp0.sx", "psp0.sy"], ["psp1.state", "psp1.tics", "psp1.sx", "psp1.sy"]];
        for (n, q) in names.into_iter().zip(&p.psprites) {
            s.v(n[0], if q.state == 0 { -1 } else { q.state });
            s.v(n[1], q.tics);
            s.v(n[2], q.sx);
            s.v(n[3], q.sy);
        }
    }
}

fn mobjs(g: &Game, ix: &Index, s: &mut impl Sink) {
    s.rec();
    s.v("count", ix.order.len() as i32);
    for &i in &ix.order {
        let m = &g.m[i];
        s.rec();
        s.v("type", m.typ);
        s.v("x", m.x);
        s.v("y", m.y);
        s.v("z", m.z);
        s.v("angle", m.angle as i32);
        s.v("momx", m.momx);
        s.v("momy", m.momy);
        s.v("momz", m.momz);
        s.v("floorz", m.floorz);
        s.v("ceilingz", m.ceilingz);
        s.v("radius", m.radius);
        s.v("height", m.height);
        s.v("health", m.health);
        s.v("state", m.state);
        s.v("tics", m.tics);
        s.v("sprite", m.sprite);
        s.v("frame", m.frame);
        s.v("flags", m.flags);
        s.v("movedir", m.movedir);
        s.v("movecount", m.movecount);
        s.v("reactiontime", m.reactiontime);
        s.v("threshold", m.threshold);
        s.v("lastlook", m.lastlook);
        s.v("target", ix.of(m.target));
        s.v("tracer", ix.of(m.tracer));
        s.v("player", m.player);
    }
}

fn sectors(g: &Game, ix: &Index, s: &mut impl Sink) {
    for x in &g.sectors {
        s.rec();
        s.v("floorheight", x.floorheight);
        s.v("ceilingheight", x.ceilingheight);
        s.v("lightlevel", x.lightlevel);
        s.v("special", x.special);
        s.v("tag", x.tag);
        s.v("floorpic", x.floorpic);
        s.v("ceilingpic", x.ceilingpic);
        s.v("specialdata", (x.specialdata != NIL) as i32);
        s.v("soundtraversed", x.soundtraversed);
        s.v("soundtarget", ix.of(x.soundtarget));
    }
}

fn lines(g: &Game, s: &mut impl Sink) {
    for l in &g.lines {
        s.rec();
        s.v("special", l.special);
        s.v("flags", l.flags & !ML_MAPPED);
    }
    for d in &g.sides {
        s.rec();
        s.v("textureoffset", d.textureoffset);
        s.v("rowoffset", d.rowoffset);
        s.v("toptexture", d.toptexture);
        s.v("bottomtexture", d.bottomtexture);
        s.v("midtexture", d.midtexture);
    }
}

fn specials(g: &Game, s: &mut impl Sink) {
    let mut t = g.th[0].next;
    while t != 0 {
        let th = &g.th[t];
        t = th.next;
        if th.func == Func::Removed {
            continue;
        }
        match th.obj {
            Obj::Cap | Obj::Mobj(_) => {}
            Obj::Door(i) => {
                let d = &g.doors[i];
                s.rec();
                s.v("kind", 1);
                s.v("type", d.typ);
                s.v("sector", d.sector as i32);
                s.v("topheight", d.topheight);
                s.v("speed", d.speed);
                s.v("direction", d.direction);
                s.v("topwait", d.topwait);
                s.v("topcountdown", d.topcountdown);
            }
            Obj::Floor(i) => {
                let f = &g.floors[i];
                s.rec();
                s.v("kind", 2);
                s.v("type", f.typ);
                s.v("crush", f.crush);
                s.v("sector", f.sector as i32);
                s.v("direction", f.direction);
                s.v("newspecial", f.newspecial);
                s.v("texture", f.texture);
                s.v("floordestheight", f.floordestheight);
                s.v("speed", f.speed);
            }
            Obj::Ceiling(i) => {
                let c = &g.ceilings[i];
                s.rec();
                s.v("kind", 3);
                s.v("type", c.typ);
                s.v("sector", c.sector as i32);
                s.v("bottomheight", c.bottomheight);
                s.v("topheight", c.topheight);
                s.v("speed", c.speed);
                s.v("crush", c.crush);
                s.v("direction", c.direction);
                s.v("tag", c.tag);
                s.v("olddirection", c.olddirection);
            }
            Obj::Plat(i) => {
                let p = &g.plats[i];
                s.rec();
                s.v("kind", 4);
                s.v("sector", p.sector as i32);
                s.v("speed", p.speed);
                s.v("low", p.low);
                s.v("high", p.high);
                s.v("wait", p.wait);
                s.v("count", p.count);
                s.v("status", p.status);
                s.v("oldstatus", p.oldstatus);
                s.v("crush", p.crush);
                s.v("tag", p.tag);
                s.v("type", p.typ);
            }
            Obj::Flash(i) => {
                let f = &g.flashes[i];
                s.rec();
                s.v("kind", 5);
                s.v("sector", f.sector as i32);
                s.v("count", f.count);
                s.v("maxlight", f.maxlight);
                s.v("minlight", f.minlight);
                s.v("maxtime", f.maxtime);
                s.v("mintime", f.mintime);
            }
            Obj::Strobe(i) => {
                let f = &g.strobes[i];
                s.rec();
                s.v("kind", 6);
                s.v("sector", f.sector as i32);
                s.v("count", f.count);
                s.v("minlight", f.minlight);
                s.v("maxlight", f.maxlight);
                s.v("darktime", f.darktime);
                s.v("brighttime", f.brighttime);
            }
            Obj::Glow(i) => {
                let f = &g.glows[i];
                s.rec();
                s.v("kind", 7);
                s.v("sector", f.sector as i32);
                s.v("minlight", f.minlight);
                s.v("maxlight", f.maxlight);
                s.v("direction", f.direction);
            }
            Obj::Flicker(i) => {
                let f = &g.flickers[i];
                s.rec();
                s.v("kind", 8);
                s.v("sector", f.sector as i32);
                s.v("count", f.count);
                s.v("maxlight", f.maxlight);
                s.v("minlight", f.minlight);
            }
        }
    }
    s.rec();
    s.v("numspechit", g.numspechit);
}

/// The hash line (without newline) for the tic that has just been run.
pub fn hash_line(g: &Game) -> String {
    let ix = Index::new(g);
    let mut out = format!("{} E{}M{} {} R={:02x}", g.gametic, g.gameepisode, g.gamemap, g.leveltime, g.prndindex);
    let mut all = Fnv(0x811C_9DC5);
    for v in [g.leveltime, g.gametic, g.gameepisode, g.gamemap] {
        all.v("", v);
    }
    for (i, name) in SECTIONS.iter().enumerate() {
        let mut h = Fnv(0x811C_9DC5);
        section(g, &ix, i, &mut h);
        all.v("", h.0 as i32);
        if i > 0 {
            write!(out, " {name}={:08x}", h.0).unwrap();
        }
    }
    write!(out, " ALL={:08x}", all.0).unwrap();
    out
}

/// All hashed fields as JSON, one array of records per section.
pub fn state_json(g: &Game) -> String {
    let ix = Index::new(g);
    let mut out = format!(
        "{{\"gametic\":{},\"leveltime\":{},\"gameepisode\":{},\"gamemap\":{}",
        g.gametic, g.leveltime, g.gameepisode, g.gamemap
    );
    for (i, name) in SECTIONS.iter().enumerate() {
        let mut j = Json(String::new());
        section(g, &ix, i, &mut j);
        write!(out, ",\n\"{name}\":[{}}}]", j.0).unwrap();
    }
    out.push_str("}\n");
    out
}
