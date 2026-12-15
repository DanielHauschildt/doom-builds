// Per-tic state hash (spec ch14)
use crate::game::*;
use crate::defs::*;

pub struct Hasher { pub h: u32, pub vals: Option<Vec<(String, i64)>> }

impl Hasher {
    pub fn new(record: bool) -> Self { Hasher { h: 0x811C9DC5, vals: if record { Some(Vec::new()) } else { None } } }
    #[inline]
    pub fn i32(&mut self, name: &str, v: i32) {
        for b in v.to_le_bytes() {
            self.h = (self.h ^ b as u32).wrapping_mul(0x01000193);
        }
        if let Some(vs) = &mut self.vals { vs.push((name.to_string(), v as i64)); }
    }
    pub fn b(&mut self, name: &str, v: bool) { self.i32(name, v as i32); }
}

pub struct HashResult {
    pub line: String,
    pub json: Option<String>,
}

impl Game {
    fn idx_map(&self) -> (Vec<usize>, Vec<i32>) {
        let list = self.mobj_list();
        let mut idx = vec![-1i32; self.mobjs.len()];
        for (i, &m) in list.iter().enumerate() { idx[m] = i as i32; }
        (list, idx)
    }

    pub fn state_hash(&self, dump: bool) -> HashResult {
        let (list, idx) = self.idx_map();
        let id = |p: Option<usize>| -> i32 { match p { Some(m) if m < idx.len() && !self.mobjs[m].removed => idx[m], _ => -1 } };

        let mut r = Hasher::new(dump);
        r.i32("prndindex", self.prndindex);

        let mut p = Hasher::new(dump);
        for i in 0..MAXPLAYERS {
            p.b("playeringame", self.playeringame[i]);
            if !self.playeringame[i] { continue; }
            let pl = &self.players[i];
            let mo = pl.mo.map(|m| &self.mobjs[m]);
            p.i32("playerstate", pl.playerstate);
            p.i32("mo", id(pl.mo));
            p.i32("mo.x", mo.map_or(0, |m| m.x));
            p.i32("mo.y", mo.map_or(0, |m| m.y));
            p.i32("mo.z", mo.map_or(0, |m| m.z));
            p.i32("mo.angle", mo.map_or(0, |m| m.angle as i32));
            p.i32("mo.momx", mo.map_or(0, |m| m.momx));
            p.i32("mo.momy", mo.map_or(0, |m| m.momy));
            p.i32("mo.momz", mo.map_or(0, |m| m.momz));
            p.i32("viewz", pl.viewz);
            p.i32("viewheight", pl.viewheight);
            p.i32("deltaviewheight", pl.deltaviewheight);
            p.i32("bob", pl.bob);
            p.i32("health", pl.health);
            p.i32("armorpoints", pl.armorpoints);
            p.i32("armortype", pl.armortype);
            p.i32("readyweapon", pl.readyweapon);
            p.i32("pendingweapon", pl.pendingweapon);
            for a in 0..4 { p.i32("ammo", pl.ammo[a]); }
            for a in 0..4 { p.i32("maxammo", pl.maxammo[a]); }
            for w in 0..9 { p.b("weaponowned", pl.weaponowned[w]); }
            for c in 0..6 { p.b("cards", pl.cards[c]); }
            for w in 0..6 { p.i32("powers", pl.powers[w]); }
            p.b("backpack", pl.backpack);
            p.i32("killcount", pl.killcount);
            p.i32("itemcount", pl.itemcount);
            p.i32("secretcount", pl.secretcount);
            p.i32("damagecount", pl.damagecount);
            p.i32("bonuscount", pl.bonuscount);
            p.i32("extralight", pl.extralight);
            p.i32("fixedcolormap", pl.fixedcolormap);
            p.i32("refire", pl.refire);
            p.b("attackdown", pl.attackdown);
            p.b("usedown", pl.usedown);
            p.i32("cheats", pl.cheats);
            p.i32("attacker", id(pl.attacker));
            for k in 0..2 {
                let ps = &pl.psprites[k];
                p.i32("psp.state", ps.state.map_or(-1, |s| s as i32));
                p.i32("psp.tics", ps.tics);
                p.i32("psp.sx", ps.sx);
                p.i32("psp.sy", ps.sy);
            }
        }

        let mut m = Hasher::new(dump);
        m.i32("count", list.len() as i32);
        for &mi in &list {
            let o = &self.mobjs[mi];
            m.i32("type", o.type_);
            m.i32("x", o.x); m.i32("y", o.y); m.i32("z", o.z);
            m.i32("angle", o.angle as i32);
            m.i32("momx", o.momx); m.i32("momy", o.momy); m.i32("momz", o.momz);
            m.i32("floorz", o.floorz); m.i32("ceilingz", o.ceilingz);
            m.i32("radius", o.radius); m.i32("height", o.height);
            m.i32("health", o.health);
            m.i32("state", o.state);
            m.i32("tics", o.tics);
            m.i32("sprite", o.sprite);
            m.i32("frame", o.frame);
            m.i32("flags", o.flags);
            m.i32("movedir", o.movedir);
            m.i32("movecount", o.movecount);
            m.i32("reactiontime", o.reactiontime);
            m.i32("threshold", o.threshold);
            m.i32("lastlook", o.lastlook);
            m.i32("target", id(o.target));
            m.i32("tracer", id(o.tracer));
            m.i32("player", o.player.map_or(-1, |p| p as i32));
        }

        let mut s = Hasher::new(dump);
        for sec in &self.sectors {
            s.i32("floorheight", sec.floorheight);
            s.i32("ceilingheight", sec.ceilingheight);
            s.i32("lightlevel", sec.lightlevel);
            s.i32("special", sec.special);
            s.i32("tag", sec.tag);
            s.i32("floorpic", sec.floorpic);
            s.i32("ceilingpic", sec.ceilingpic);
            s.b("specialdata", sec.specialdata.is_some());
            s.i32("soundtraversed", sec.soundtraversed);
            s.i32("soundtarget", id(sec.soundtarget));
        }

        let mut l = Hasher::new(dump);
        for li in &self.lines {
            l.i32("special", li.special);
            l.i32("flags", li.flags & !0x100);
        }
        for sd in &self.sides {
            l.i32("textureoffset", sd.textureoffset);
            l.i32("rowoffset", sd.rowoffset);
            l.i32("toptexture", sd.toptexture);
            l.i32("bottomtexture", sd.bottomtexture);
            l.i32("midtexture", sd.midtexture);
        }

        let mut t = Hasher::new(dump);
        for &tid in &self.thinker_order {
            let th = &self.thinkers[tid];
            if th.func == ThinkFunc::Removed { continue; }
            match &th.kind {
                ThinkerKind::Mobj(_) => {}
                ThinkerKind::Door(d) => {
                    t.i32("kind", 1); t.i32("type", d.type_); t.i32("sector", d.sector as i32); t.i32("topheight", d.topheight);
                    t.i32("speed", d.speed); t.i32("direction", d.direction); t.i32("topwait", d.topwait); t.i32("topcountdown", d.topcountdown);
                }
                ThinkerKind::Floor(f) => {
                    t.i32("kind", 2); t.i32("type", f.type_); t.i32("crush", f.crush); t.i32("sector", f.sector as i32);
                    t.i32("direction", f.direction); t.i32("newspecial", f.newspecial); t.i32("texture", f.texture as i32);
                    t.i32("floordestheight", f.floordestheight); t.i32("speed", f.speed);
                }
                ThinkerKind::Ceiling(c) => {
                    t.i32("kind", 3); t.i32("type", c.type_); t.i32("sector", c.sector as i32); t.i32("bottomheight", c.bottomheight);
                    t.i32("topheight", c.topheight); t.i32("speed", c.speed); t.i32("crush", c.crush); t.i32("direction", c.direction);
                    t.i32("tag", c.tag); t.i32("olddirection", c.olddirection);
                }
                ThinkerKind::Plat(pl) => {
                    t.i32("kind", 4); t.i32("sector", pl.sector as i32); t.i32("speed", pl.speed); t.i32("low", pl.low); t.i32("high", pl.high);
                    t.i32("wait", pl.wait); t.i32("count", pl.count); t.i32("status", pl.status); t.i32("oldstatus", pl.oldstatus);
                    t.i32("crush", pl.crush); t.i32("tag", pl.tag); t.i32("type", pl.type_);
                }
                ThinkerKind::Flash(f) => {
                    t.i32("kind", 5); t.i32("sector", f.sector as i32); t.i32("count", f.count); t.i32("maxlight", f.maxlight);
                    t.i32("minlight", f.minlight); t.i32("maxtime", f.maxtime); t.i32("mintime", f.mintime);
                }
                ThinkerKind::Strobe(f) => {
                    t.i32("kind", 6); t.i32("sector", f.sector as i32); t.i32("count", f.count); t.i32("minlight", f.minlight);
                    t.i32("maxlight", f.maxlight); t.i32("darktime", f.darktime); t.i32("brighttime", f.brighttime);
                }
                ThinkerKind::Glow(g) => {
                    t.i32("kind", 7); t.i32("sector", g.sector as i32); t.i32("minlight", g.minlight); t.i32("maxlight", g.maxlight); t.i32("direction", g.direction);
                }
                ThinkerKind::Fire(f) => {
                    t.i32("kind", 8); t.i32("sector", f.sector as i32); t.i32("count", f.count); t.i32("maxlight", f.maxlight); t.i32("minlight", f.minlight);
                }
            }
        }
        t.i32("numspechit", self.numspechit);

        let mut all = Hasher::new(false);
        all.i32("", self.leveltime);
        all.i32("", self.gametic);
        all.i32("", self.gameepisode);
        all.i32("", self.gamemap);
        for x in [r.h, p.h, m.h, s.h, l.h, t.h] { all.i32("", x as i32); }

        let line = format!("{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}",
            self.gametic, self.gameepisode, self.gamemap, self.leveltime, self.prndindex, p.h, m.h, s.h, l.h, t.h, all.h);
        let json = if dump {
            let sec = |name: &str, h: &Hasher| -> String {
                let items: Vec<String> = h.vals.as_ref().unwrap().iter().map(|(k, v)| format!("[\"{}\",{}]", k, v)).collect();
                format!("\"{}\":[{}]", name, items.join(","))
            };
            Some(format!("{{\"gametic\":{},\"leveltime\":{},{},{},{},{},{},{}}}\n", self.gametic, self.leveltime,
                sec("R", &r), sec("P", &p), sec("M", &m), sec("S", &s), sec("L", &l), sec("T", &t)))
        } else { None };
        HashResult { line, json }
    }
}
