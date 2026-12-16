//! Per-tic state hash and dump (spec/14).
use crate::game::*;
use crate::spec::*;
use crate::tables::*;

/// Collects either a running FNV-1a hash or (when dumping) the named values too.
pub struct H {
    h: u32,
    dump: Option<String>,
}
impl H {
    fn new(dump: bool) -> H {
        H { h: 0x811C_9DC5, dump: dump.then(String::new) }
    }
    #[inline]
    fn i(&mut self, v: i32) {
        for b in v.to_le_bytes() {
            self.h = (self.h ^ b as u32).wrapping_mul(0x0100_0193);
        }
    }
    fn f(&mut self, name: &str, v: i32) {
        self.i(v);
        if let Some(d) = &mut self.dump {
            d.push_str(&format!("{}\"{name}\":{v}", if d.ends_with('{') { "" } else { "," }));
        }
    }
    fn open(&mut self) {
        if let Some(d) = &mut self.dump {
            d.push_str(if d.is_empty() { "{" } else { ",{" });
        }
    }
    fn close(&mut self) {
        if let Some(d) = &mut self.dump {
            d.push('}');
        }
    }
}

impl Game {
    /// Returns the hash line (without newline) and, if asked, the JSON dump.
    pub fn state_hash(&self, gametic: i32, dump: bool) -> (String, Option<String>) {
        let order: Vec<Mo> = self.live_mobjs().collect();
        let mut pos = vec![-1i32; self.mobjs.len()];
        for (i, &m) in order.iter().enumerate() {
            pos[m] = i as i32;
        }
        let idx = |m: Option<Mo>| m.map_or(-1, |m| pos.get(m).copied().unwrap_or(-1));

        let mut r = H::new(dump);
        r.open();
        r.f("prndindex", self.prndindex as i32);
        r.close();

        let mut p = H::new(dump);
        for i in 0..MAXPLAYERS {
            p.open();
            p.f("playeringame", self.playeringame[i] as i32);
            if self.playeringame[i] {
                let pl = &self.players[i];
                p.f("playerstate", pl.playerstate);
                p.f("mo", idx(pl.mo));
                let def = Mobj::default();
                let m = pl.mo.map_or(&def, |m| &self.mobjs[m]);
                p.f("mo.x", m.x);
                p.f("mo.y", m.y);
                p.f("mo.z", m.z);
                p.f("mo.angle", m.angle as i32);
                p.f("mo.momx", m.momx);
                p.f("mo.momy", m.momy);
                p.f("mo.momz", m.momz);
                p.f("viewz", pl.viewz);
                p.f("viewheight", pl.viewheight);
                p.f("deltaviewheight", pl.deltaviewheight);
                p.f("bob", pl.bob);
                p.f("health", pl.health);
                p.f("armorpoints", pl.armorpoints);
                p.f("armortype", pl.armortype);
                p.f("readyweapon", pl.readyweapon);
                p.f("pendingweapon", pl.pendingweapon);
                let arr = |p: &mut H, n: &str, v: &[i32]| v.iter().enumerate().for_each(|(i, &x)| p.f(&format!("{n}[{i}]"), x));
                let barr = |p: &mut H, n: &str, v: &[bool]| v.iter().enumerate().for_each(|(i, &x)| p.f(&format!("{n}[{i}]"), x as i32));
                if dump {
                    arr(&mut p, "ammo", &pl.ammo);
                    arr(&mut p, "maxammo", &pl.maxammo);
                    barr(&mut p, "weaponowned", &pl.weaponowned);
                    barr(&mut p, "cards", &pl.cards);
                    arr(&mut p, "powers", &pl.powers);
                } else {
                    pl.ammo.iter().chain(&pl.maxammo).for_each(|&v| p.i(v));
                    pl.weaponowned.iter().chain(&pl.cards).for_each(|&v| p.i(v as i32));
                    pl.powers.iter().for_each(|&v| p.i(v));
                }
                p.f("backpack", pl.backpack as i32);
                p.f("killcount", pl.killcount);
                p.f("itemcount", pl.itemcount);
                p.f("secretcount", pl.secretcount);
                p.f("damagecount", pl.damagecount);
                p.f("bonuscount", pl.bonuscount);
                p.f("extralight", pl.extralight);
                p.f("fixedcolormap", pl.fixedcolormap);
                p.f("refire", pl.refire);
                p.f("attackdown", pl.attackdown as i32);
                p.f("usedown", pl.usedown as i32);
                p.f("cheats", pl.cheats);
                p.f("attacker", idx(pl.attacker));
                for (n, s) in [("psprites[0]", &pl.psprites[0]), ("psprites[1]", &pl.psprites[1])] {
                    p.f(if dump { [n, ".state"].concat().leak() } else { n }, s.state.unwrap_or(-1));
                    p.f(if dump { [n, ".tics"].concat().leak() } else { n }, s.tics);
                    p.f(if dump { [n, ".sx"].concat().leak() } else { n }, s.sx);
                    p.f(if dump { [n, ".sy"].concat().leak() } else { n }, s.sy);
                }
            }
            p.close();
        }

        let mut h = H::new(dump);
        h.i(order.len() as i32);
        for &mo in &order {
            let m = &self.mobjs[mo];
            h.open();
            h.f("type", m.typ);
            h.f("x", m.x);
            h.f("y", m.y);
            h.f("z", m.z);
            h.f("angle", m.angle as i32);
            h.f("momx", m.momx);
            h.f("momy", m.momy);
            h.f("momz", m.momz);
            h.f("floorz", m.floorz);
            h.f("ceilingz", m.ceilingz);
            h.f("radius", m.radius);
            h.f("height", m.height);
            h.f("health", m.health);
            h.f("state", m.state);
            h.f("tics", m.tics);
            h.f("sprite", m.sprite);
            h.f("frame", m.frame);
            h.f("flags", m.flags);
            h.f("movedir", m.movedir);
            h.f("movecount", m.movecount);
            h.f("reactiontime", m.reactiontime);
            h.f("threshold", m.threshold);
            h.f("lastlook", m.lastlook);
            h.f("target", idx(m.target));
            h.f("tracer", idx(m.tracer));
            h.f("player", m.player.map_or(-1, |p| p as i32));
            h.close();
        }

        let mut s = H::new(dump);
        for x in &self.sectors {
            s.open();
            s.f("floorheight", x.floorheight);
            s.f("ceilingheight", x.ceilingheight);
            s.f("lightlevel", x.lightlevel);
            s.f("special", x.special);
            s.f("tag", x.tag);
            s.f("floorpic", x.floorpic);
            s.f("ceilingpic", x.ceilingpic);
            s.f("specialdata", x.specialdata.is_some() as i32);
            s.f("soundtraversed", x.soundtraversed);
            s.f("soundtarget", idx(x.soundtarget));
            s.close();
        }

        let mut l = H::new(dump);
        for x in &self.lines {
            l.open();
            l.f("special", x.special);
            l.f("flags", x.flags & !ML_MAPPED);
            l.close();
        }
        for x in &self.sides {
            l.open();
            l.f("textureoffset", x.textureoffset);
            l.f("rowoffset", x.rowoffset);
            l.f("toptexture", x.toptexture);
            l.f("bottomtexture", x.bottomtexture);
            l.f("midtexture", x.midtexture);
            l.close();
        }

        let mut t = H::new(dump);
        for th in &self.thinkers {
            let Thinker::Spec(id) = *th else { continue };
            let sp = &self.specs[id];
            if sp.state == SpecState::Removed {
                continue;
            }
            type F = (&'static str, i32);
            let fields: Vec<F> = match sp.kind {
                Kind::Door(d) => vec![
                    ("kind", 1),
                    ("type", d.typ as i32),
                    ("sector", d.sector as i32),
                    ("topheight", d.topheight),
                    ("speed", d.speed),
                    ("direction", d.direction),
                    ("topwait", d.topwait),
                    ("topcountdown", d.topcountdown),
                ],
                Kind::Floor(f) => vec![
                    ("kind", 2),
                    ("type", f.typ as i32),
                    ("crush", f.crush),
                    ("sector", f.sector as i32),
                    ("direction", f.direction),
                    ("newspecial", f.newspecial),
                    ("texture", f.texture),
                    ("floordestheight", f.floordestheight),
                    ("speed", f.speed),
                ],
                Kind::Ceiling(c) => vec![
                    ("kind", 3),
                    ("type", c.typ as i32),
                    ("sector", c.sector as i32),
                    ("bottomheight", c.bottomheight),
                    ("topheight", c.topheight),
                    ("speed", c.speed),
                    ("crush", c.crush),
                    ("direction", c.direction),
                    ("tag", c.tag),
                    ("olddirection", c.olddirection),
                ],
                Kind::Plat(p) => vec![
                    ("kind", 4),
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
                    ("type", p.typ as i32),
                ],
                Kind::Flash { sector, count, maxlight, minlight, maxtime, mintime } => vec![
                    ("kind", 5),
                    ("sector", sector as i32),
                    ("count", count),
                    ("maxlight", maxlight),
                    ("minlight", minlight),
                    ("maxtime", maxtime),
                    ("mintime", mintime),
                ],
                Kind::Strobe { sector, count, minlight, maxlight, darktime, brighttime } => vec![
                    ("kind", 6),
                    ("sector", sector as i32),
                    ("count", count),
                    ("minlight", minlight),
                    ("maxlight", maxlight),
                    ("darktime", darktime),
                    ("brighttime", brighttime),
                ],
                Kind::Glow { sector, minlight, maxlight, direction } => vec![
                    ("kind", 7),
                    ("sector", sector as i32),
                    ("minlight", minlight),
                    ("maxlight", maxlight),
                    ("direction", direction),
                ],
                Kind::Flicker { sector, count, maxlight, minlight } => vec![
                    ("kind", 8),
                    ("sector", sector as i32),
                    ("count", count),
                    ("maxlight", maxlight),
                    ("minlight", minlight),
                ],
            };
            t.open();
            fields.into_iter().for_each(|(n, v)| t.f(n, v));
            t.close();
        }
        t.open();
        t.f("numspechit", self.tm.numspechit);
        t.close();

        let mut all = H::new(false);
        for v in [self.leveltime, gametic, self.gameepisode, self.gamemap] {
            all.i(v);
        }
        for s in [&r, &p, &h, &s, &l, &t] {
            all.i(s.h as i32);
        }
        let line = format!(
            "{gametic} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}",
            self.gameepisode, self.gamemap, self.leveltime, self.prndindex, p.h, h.h, s.h, l.h, t.h, all.h
        );
        let json = dump.then(|| {
            let secs = [("R", &r), ("P", &p), ("M", &h), ("S", &s), ("L", &l), ("T", &t)];
            let body: Vec<String> = secs.iter().map(|(n, x)| format!("\"{n}\":[{}]", x.dump.as_deref().unwrap_or(""))).collect();
            format!(
                "{{\"gametic\":{gametic},\"leveltime\":{},\"gameepisode\":{},\"gamemap\":{},{}}}\n",
                self.leveltime,
                self.gameepisode,
                self.gamemap,
                body.join(",")
            )
        });
        let _ = MF_SPECIAL;
        (line, json)
    }
}
