//! Per-tic state hash and state dump (spec chapter 14).
use crate::game::*;
use std::collections::HashMap;
use std::fmt::Write;

struct H {
    h: u32,
    rec: Option<Vec<(&'static str, i32)>>,
}
impl H {
    fn new(rec: bool) -> H {
        H { h: 0x811C9DC5, rec: if rec { Some(Vec::new()) } else { None } }
    }
    #[inline]
    fn i(&mut self, name: &'static str, v: i32) {
        for b in v.to_le_bytes() {
            self.h = (self.h ^ b as u32).wrapping_mul(0x01000193);
        }
        if let Some(r) = &mut self.rec {
            r.push((name, v));
        }
    }
    fn b(&mut self, name: &'static str, v: bool) {
        self.i(name, v as i32)
    }
}

fn obj(fields: &[(&'static str, i32)]) -> String {
    let mut s = String::from("{");
    for (k, (n, v)) in fields.iter().enumerate() {
        if k > 0 {
            s.push(',');
        }
        let _ = write!(s, "\"{}\":{}", n, v);
    }
    s.push('}');
    s
}

impl Game {
    pub fn state_hash(&self, dump: bool) -> (String, Option<String>) {
        // mobj enumeration
        let mut idxmap: HashMap<usize, i32> = HashMap::new();
        let mut order: Vec<usize> = Vec::new();
        let mut t = self.thinkers[0].next;
        while t != 0 {
            let th = &self.thinkers[t];
            if th.func == ThinkFn::Active {
                if let TData::Mobj(m) = th.data {
                    idxmap.insert(m, order.len() as i32);
                    order.push(m);
                }
            }
            t = th.next;
        }
        let idx = |m: Option<usize>| -> i32 {
            match m {
                None => -1,
                Some(m) => {
                    if self.mobjs[m].removed {
                        -1
                    } else {
                        *idxmap.get(&m).unwrap_or(&-1)
                    }
                }
            }
        };
        let mut json = String::new();
        // R
        let mut r = H::new(false);
        r.i("prndindex", self.prndindex as i32);
        // P
        let mut p = H::new(false);
        let mut pjson = Vec::new();
        for i in 0..MAXPLAYERS {
            let mut ph = H::new(dump);
            ph.b("ingame", self.playeringame[i]);
            if self.playeringame[i] {
                let pl = &self.players[i];
                let mo = pl.mo.map(|m| &self.mobjs[m]);
                ph.i("playerstate", pl.playerstate);
                ph.i("mo", idx(pl.mo));
                ph.i("x", mo.map_or(0, |m| m.x));
                ph.i("y", mo.map_or(0, |m| m.y));
                ph.i("z", mo.map_or(0, |m| m.z));
                ph.i("angle", mo.map_or(0, |m| m.angle as i32));
                ph.i("momx", mo.map_or(0, |m| m.momx));
                ph.i("momy", mo.map_or(0, |m| m.momy));
                ph.i("momz", mo.map_or(0, |m| m.momz));
                ph.i("viewz", pl.viewz);
                ph.i("viewheight", pl.viewheight);
                ph.i("deltaviewheight", pl.deltaviewheight);
                ph.i("bob", pl.bob);
                ph.i("health", pl.health);
                ph.i("armorpoints", pl.armorpoints);
                ph.i("armortype", pl.armortype);
                ph.i("readyweapon", pl.readyweapon);
                ph.i("pendingweapon", pl.pendingweapon);
                const AN: [&str; 4] = ["ammo0", "ammo1", "ammo2", "ammo3"];
                const MN: [&str; 4] = ["maxammo0", "maxammo1", "maxammo2", "maxammo3"];
                const WN: [&str; 9] = ["owned0", "owned1", "owned2", "owned3", "owned4", "owned5", "owned6", "owned7", "owned8"];
                const CN: [&str; 6] = ["cards0", "cards1", "cards2", "cards3", "cards4", "cards5"];
                const PN: [&str; 6] = ["powers0", "powers1", "powers2", "powers3", "powers4", "powers5"];
                for k in 0..4 {
                    ph.i(AN[k], pl.ammo[k]);
                }
                for k in 0..4 {
                    ph.i(MN[k], pl.maxammo[k]);
                }
                for k in 0..9 {
                    ph.b(WN[k], pl.weaponowned[k]);
                }
                for k in 0..6 {
                    ph.b(CN[k], pl.cards[k]);
                }
                for k in 0..6 {
                    ph.i(PN[k], pl.powers[k]);
                }
                ph.b("backpack", pl.backpack);
                ph.i("killcount", pl.killcount);
                ph.i("itemcount", pl.itemcount);
                ph.i("secretcount", pl.secretcount);
                ph.i("damagecount", pl.damagecount);
                ph.i("bonuscount", pl.bonuscount);
                ph.i("extralight", pl.extralight);
                ph.i("fixedcolormap", pl.fixedcolormap);
                ph.i("refire", pl.refire);
                ph.b("attackdown", pl.attackdown);
                ph.b("usedown", pl.usedown);
                ph.i("cheats", pl.cheats);
                ph.i("attacker", idx(pl.attacker));
                for k in 0..2 {
                    let ps = &pl.psprites[k];
                    let n: [&str; 4] = if k == 0 { ["psp0.state", "psp0.tics", "psp0.sx", "psp0.sy"] } else { ["psp1.state", "psp1.tics", "psp1.sx", "psp1.sy"] };
                    ph.i(n[0], ps.state.map_or(-1, |s| s as i32));
                    ph.i(n[1], ps.tics);
                    ph.i(n[2], ps.sx);
                    ph.i(n[3], ps.sy);
                }
            }
            if let Some(rec) = &ph.rec {
                pjson.push(obj(rec));
            }
            p.h = Self::refold(p.h, &self.player_values(i, &idx));
        }
        // M
        let mut m = H::new(false);
        m.i("count", order.len() as i32);
        let mut mjson = Vec::new();
        for &id in &order {
            let o = &self.mobjs[id];
            let mut mh = H { h: m.h, rec: if dump { Some(Vec::new()) } else { None } };
            mh.i("type", o.type_ as i32);
            mh.i("x", o.x);
            mh.i("y", o.y);
            mh.i("z", o.z);
            mh.i("angle", o.angle as i32);
            mh.i("momx", o.momx);
            mh.i("momy", o.momy);
            mh.i("momz", o.momz);
            mh.i("floorz", o.floorz);
            mh.i("ceilingz", o.ceilingz);
            mh.i("radius", o.radius);
            mh.i("height", o.height);
            mh.i("health", o.health);
            mh.i("state", o.state as i32);
            mh.i("tics", o.tics);
            mh.i("sprite", o.sprite);
            mh.i("frame", o.frame);
            mh.i("flags", o.flags);
            mh.i("movedir", o.movedir);
            mh.i("movecount", o.movecount);
            mh.i("reactiontime", o.reactiontime);
            mh.i("threshold", o.threshold);
            mh.i("lastlook", o.lastlook);
            mh.i("target", idx(o.target));
            mh.i("tracer", idx(o.tracer));
            mh.i("player", o.player.map_or(-1, |p| p as i32));
            m.h = mh.h;
            if let Some(rec) = mh.rec {
                mjson.push(obj(&rec));
            }
        }
        // S
        let mut s = H::new(false);
        let mut sjson = Vec::new();
        for sec in &self.lv.sectors {
            let mut sh = H { h: s.h, rec: if dump { Some(Vec::new()) } else { None } };
            sh.i("floorheight", sec.floorheight);
            sh.i("ceilingheight", sec.ceilingheight);
            sh.i("lightlevel", sec.lightlevel);
            sh.i("special", sec.special);
            sh.i("tag", sec.tag);
            sh.i("floorpic", sec.floorpic);
            sh.i("ceilingpic", sec.ceilingpic);
            sh.b("specialdata", sec.specialdata.is_some());
            sh.i("soundtraversed", sec.soundtraversed);
            sh.i("soundtarget", idx(sec.soundtarget));
            s.h = sh.h;
            if let Some(rec) = sh.rec {
                sjson.push(obj(&rec));
            }
        }
        // L
        let mut l = H::new(false);
        let mut ljson = Vec::new();
        for li in &self.lv.lines {
            let mut lh = H { h: l.h, rec: if dump { Some(Vec::new()) } else { None } };
            lh.i("special", li.special);
            lh.i("flags", li.flags & !0x100);
            l.h = lh.h;
            if let Some(rec) = lh.rec {
                ljson.push(obj(&rec));
            }
        }
        for sd in &self.lv.sides {
            let mut lh = H { h: l.h, rec: if dump { Some(Vec::new()) } else { None } };
            lh.i("textureoffset", sd.textureoffset);
            lh.i("rowoffset", sd.rowoffset);
            lh.i("toptexture", sd.toptexture);
            lh.i("bottomtexture", sd.bottomtexture);
            lh.i("midtexture", sd.midtexture);
            l.h = lh.h;
            if let Some(rec) = lh.rec {
                ljson.push(obj(&rec));
            }
        }
        // T
        let mut tt = H::new(false);
        let mut tjson = Vec::new();
        let mut t = self.thinkers[0].next;
        while t != 0 {
            let th = &self.thinkers[t];
            t = th.next;
            if th.func == ThinkFn::Removed {
                continue;
            }
            let mut h = H { h: tt.h, rec: if dump { Some(Vec::new()) } else { None } };
            match th.data {
                TData::Door(d) => {
                    h.i("kind", 1);
                    h.i("type", d.type_);
                    h.i("sector", d.sector as i32);
                    h.i("topheight", d.topheight);
                    h.i("speed", d.speed);
                    h.i("direction", d.direction);
                    h.i("topwait", d.topwait);
                    h.i("topcountdown", d.topcountdown);
                }
                TData::Floor(f) => {
                    h.i("kind", 2);
                    h.i("type", f.type_);
                    h.i("crush", f.crush);
                    h.i("sector", f.sector as i32);
                    h.i("direction", f.direction);
                    h.i("newspecial", f.newspecial);
                    h.i("texture", f.texture);
                    h.i("floordestheight", f.floordestheight);
                    h.i("speed", f.speed);
                }
                TData::Ceiling(c) => {
                    h.i("kind", 3);
                    h.i("type", c.type_);
                    h.i("sector", c.sector as i32);
                    h.i("bottomheight", c.bottomheight);
                    h.i("topheight", c.topheight);
                    h.i("speed", c.speed);
                    h.i("crush", c.crush);
                    h.i("direction", c.direction);
                    h.i("tag", c.tag);
                    h.i("olddirection", c.olddirection);
                }
                TData::Plat(p) => {
                    h.i("kind", 4);
                    h.i("sector", p.sector as i32);
                    h.i("speed", p.speed);
                    h.i("low", p.low);
                    h.i("high", p.high);
                    h.i("wait", p.wait);
                    h.i("count", p.count);
                    h.i("status", p.status);
                    h.i("oldstatus", p.oldstatus);
                    h.i("crush", p.crush);
                    h.i("tag", p.tag);
                    h.i("type", p.type_);
                }
                TData::Flash(f) => {
                    h.i("kind", 5);
                    h.i("sector", f.sector as i32);
                    h.i("count", f.count);
                    h.i("maxlight", f.maxlight);
                    h.i("minlight", f.minlight);
                    h.i("maxtime", f.maxtime);
                    h.i("mintime", f.mintime);
                }
                TData::Strobe(f) => {
                    h.i("kind", 6);
                    h.i("sector", f.sector as i32);
                    h.i("count", f.count);
                    h.i("minlight", f.minlight);
                    h.i("maxlight", f.maxlight);
                    h.i("darktime", f.darktime);
                    h.i("brighttime", f.brighttime);
                }
                TData::Glow(g) => {
                    h.i("kind", 7);
                    h.i("sector", g.sector as i32);
                    h.i("minlight", g.minlight);
                    h.i("maxlight", g.maxlight);
                    h.i("direction", g.direction);
                }
                TData::Fire(f) => {
                    h.i("kind", 8);
                    h.i("sector", f.sector as i32);
                    h.i("count", f.count);
                    h.i("maxlight", f.maxlight);
                    h.i("minlight", f.minlight);
                }
                _ => continue,
            }
            tt.h = h.h;
            if let Some(rec) = h.rec {
                tjson.push(obj(&rec));
            }
        }
        tt.i("numspechit", self.numspechit);
        let mut all = H::new(false);
        all.i("", self.leveltime);
        all.i("", self.gametic);
        all.i("", self.gameepisode);
        all.i("", self.gamemap);
        for v in [r.h, p.h, m.h, s.h, l.h, tt.h] {
            all.i("", v as i32);
        }
        let line = format!(
            "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}",
            self.gametic, self.gameepisode, self.gamemap, self.leveltime, self.prndindex, p.h, m.h, s.h, l.h, tt.h, all.h
        );
        if dump {
            let _ = write!(
                json,
                "{{\"gametic\":{},\"leveltime\":{},\"R\":{},\"P\":[{}],\"M\":[{}],\"S\":[{}],\"L\":[{}],\"T\":[{}],\"numspechit\":{}}}",
                self.gametic,
                self.leveltime,
                self.prndindex,
                pjson.join(","),
                mjson.join(",\n"),
                sjson.join(",\n"),
                ljson.join(",\n"),
                tjson.join(",\n"),
                self.numspechit
            );
            (line, Some(json))
        } else {
            (line, None)
        }
    }

    fn refold(h: u32, vals: &[i32]) -> u32 {
        let mut h = h;
        for v in vals {
            for b in v.to_le_bytes() {
                h = (h ^ b as u32).wrapping_mul(0x01000193);
            }
        }
        h
    }

    fn player_values(&self, i: usize, idx: &dyn Fn(Option<usize>) -> i32) -> Vec<i32> {
        let mut v = vec![self.playeringame[i] as i32];
        if !self.playeringame[i] {
            return v;
        }
        let pl = &self.players[i];
        let mo = pl.mo.map(|m| &self.mobjs[m]);
        v.extend_from_slice(&[
            pl.playerstate,
            idx(pl.mo),
            mo.map_or(0, |m| m.x),
            mo.map_or(0, |m| m.y),
            mo.map_or(0, |m| m.z),
            mo.map_or(0, |m| m.angle as i32),
            mo.map_or(0, |m| m.momx),
            mo.map_or(0, |m| m.momy),
            mo.map_or(0, |m| m.momz),
            pl.viewz,
            pl.viewheight,
            pl.deltaviewheight,
            pl.bob,
            pl.health,
            pl.armorpoints,
            pl.armortype,
            pl.readyweapon,
            pl.pendingweapon,
        ]);
        v.extend_from_slice(&pl.ammo);
        v.extend_from_slice(&pl.maxammo);
        v.extend(pl.weaponowned.iter().map(|&b| b as i32));
        v.extend(pl.cards.iter().map(|&b| b as i32));
        v.extend_from_slice(&pl.powers);
        v.extend_from_slice(&[
            pl.backpack as i32,
            pl.killcount,
            pl.itemcount,
            pl.secretcount,
            pl.damagecount,
            pl.bonuscount,
            pl.extralight,
            pl.fixedcolormap,
            pl.refire,
            pl.attackdown as i32,
            pl.usedown as i32,
            pl.cheats,
            idx(pl.attacker),
        ]);
        for k in 0..2 {
            let ps = &pl.psprites[k];
            v.extend_from_slice(&[ps.state.map_or(-1, |s| s as i32), ps.tics, ps.sx, ps.sy]);
        }
        v
    }
}
