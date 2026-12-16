//! Per-tic state hash and field dump (spec ch14).
use crate::game::*;
use crate::spec::Kind;
use std::io::Write;

/// Receives every hashed value together with its field name.
trait Sink {
    fn v(&mut self, name: &str, v: i32);
    /// start of a record inside a section
    fn rec(&mut self, _name: &str) {}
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
    out: String,
    open: bool,
    first: bool,
}
impl Sink for Json {
    fn rec(&mut self, name: &str) {
        self.close();
        if self.out.ends_with('}') {
            self.out.push_str(",\n");
        }
        self.out.push_str(&format!("{{\"_\":\"{name}\""));
        self.open = true;
        self.first = false;
    }
    fn v(&mut self, name: &str, v: i32) {
        if !self.open {
            self.rec("head");
        }
        self.out.push_str(&format!(",\"{name}\":{v}"));
    }
}
impl Json {
    fn close(&mut self) {
        if self.open {
            self.out.push('}');
            self.open = false;
        }
    }
}

#[derive(Default)]
pub struct HashOut {
    pub file: Option<std::io::BufWriter<std::fs::File>>,
    pub path: String,
    pub dump_tic: Option<i32>,
    /// mobj id -> enumeration index + 1, valid for the current tic
    index: Vec<u32>,
    pub lines: u64,
}

impl HashOut {
    pub fn flush(&mut self) {
        if let Some(f) = &mut self.file {
            let _ = f.flush();
        }
    }
}

macro_rules! put {
    ($s:expr, $($name:literal : $v:expr),* $(,)?) => {{ $( $s.v($name, $v as i32); )* }};
}

impl Game {
    fn mobj_order(&self) -> Vec<usize> {
        self.thinkers
            .iter()
            .filter_map(|t| match *t {
                Th::Mobj(m) if !self.mo[m].removed => Some(m),
                _ => None,
            })
            .collect()
    }

    fn sec_players(&self, s: &mut dyn Sink, idx: &dyn Fn(usize) -> i32) {
        for i in 0..4 {
            s.rec("player");
            s.v("playeringame", self.playeringame[i] as i32);
            if !self.playeringame[i] {
                continue;
            }
            let p = &self.players[i];
            let m = &self.mo[p.mo];
            put!(s, "playerstate": p.playerstate, "mo": idx(p.mo), "mo_x": m.x, "mo_y": m.y, "mo_z": m.z,
                "mo_angle": m.angle, "mo_momx": m.momx, "mo_momy": m.momy, "mo_momz": m.momz, "viewz": p.viewz,
                "viewheight": p.viewheight, "deltaviewheight": p.deltaviewheight, "bob": p.bob, "health": p.health,
                "armorpoints": p.armorpoints, "armortype": p.armortype, "readyweapon": p.readyweapon,
                "pendingweapon": p.pendingweapon);
            for (k, v) in ["ammo0", "ammo1", "ammo2", "ammo3"].iter().zip(p.ammo) {
                s.v(k, v);
            }
            for (k, v) in ["maxammo0", "maxammo1", "maxammo2", "maxammo3"].iter().zip(p.maxammo) {
                s.v(k, v);
            }
            for (k, v) in p.weaponowned.iter().enumerate() {
                s.v(["wo0", "wo1", "wo2", "wo3", "wo4", "wo5", "wo6", "wo7", "wo8"][k], *v as i32);
            }
            for (k, v) in p.cards.iter().enumerate() {
                s.v(["card0", "card1", "card2", "card3", "card4", "card5"][k], *v as i32);
            }
            for (k, v) in p.powers.iter().enumerate() {
                s.v(["power0", "power1", "power2", "power3", "power4", "power5"][k], *v);
            }
            put!(s, "backpack": p.backpack, "killcount": p.killcount, "itemcount": p.itemcount,
                "secretcount": p.secretcount, "damagecount": p.damagecount, "bonuscount": p.bonuscount,
                "extralight": p.extralight, "fixedcolormap": p.fixedcolormap, "refire": p.refire,
                "attackdown": p.attackdown, "usedown": p.usedown, "cheats": p.cheats, "attacker": idx(p.attacker));
            for (k, q) in p.psprites.iter().enumerate() {
                let st = if q.state == 0 { -1 } else { q.state as i32 };
                if k == 0 {
                    put!(s, "psp0_state": st, "psp0_tics": q.tics, "psp0_sx": q.sx, "psp0_sy": q.sy);
                } else {
                    put!(s, "psp1_state": st, "psp1_tics": q.tics, "psp1_sx": q.sx, "psp1_sy": q.sy);
                }
            }
        }
    }

    fn sec_mobjs(&self, s: &mut dyn Sink, order: &[usize], idx: &dyn Fn(usize) -> i32) {
        s.v("count", order.len() as i32);
        for &id in order {
            let m = &self.mo[id];
            s.rec("mobj");
            put!(s, "type": m.typ, "x": m.x, "y": m.y, "z": m.z, "angle": m.angle, "momx": m.momx, "momy": m.momy,
                "momz": m.momz, "floorz": m.floorz, "ceilingz": m.ceilingz, "radius": m.radius, "height": m.height,
                "health": m.health, "state": m.state, "tics": m.tics, "sprite": m.sprite, "frame": m.frame,
                "flags": m.flags, "movedir": m.movedir, "movecount": m.movecount, "reactiontime": m.reactiontime,
                "threshold": m.threshold, "lastlook": m.lastlook, "target": idx(m.target), "tracer": idx(m.tracer),
                "player": if m.player == NIL { -1 } else { m.player as i32 });
        }
    }

    fn sec_sectors(&self, s: &mut dyn Sink, idx: &dyn Fn(usize) -> i32) {
        for c in &self.lv.sectors {
            s.rec("sector");
            put!(s, "floorheight": c.floorheight, "ceilingheight": c.ceilingheight, "lightlevel": c.lightlevel,
                "special": c.special, "tag": c.tag, "floorpic": c.floorpic, "ceilingpic": c.ceilingpic,
                "specialdata": c.specialdata != NIL, "soundtraversed": c.soundtraversed,
                "soundtarget": idx(c.soundtarget));
        }
    }

    fn sec_lines(&self, s: &mut dyn Sink) {
        for l in &self.lv.lines {
            s.rec("line");
            put!(s, "special": l.special, "flags": l.flags & !0x100);
        }
        for d in &self.lv.sides {
            s.rec("side");
            put!(s, "textureoffset": d.textureoffset, "rowoffset": d.rowoffset, "toptexture": d.toptexture,
                "bottomtexture": d.bottomtexture, "midtexture": d.midtexture);
        }
    }

    fn sec_specials(&self, s: &mut dyn Sink) {
        for t in &self.thinkers {
            let Th::Spec(id) = *t else { continue };
            let sp = &self.specs[id];
            if sp.removed {
                continue;
            }
            s.rec("special");
            match sp.kind {
                Kind::Door(d) => put!(s, "kind": 1, "type": d.typ, "sector": d.sector, "topheight": d.topheight,
                    "speed": d.speed, "direction": d.direction, "topwait": d.topwait, "topcountdown": d.topcountdown),
                Kind::Floor(f) => put!(s, "kind": 2, "type": f.typ, "crush": f.crush, "sector": f.sector,
                    "direction": f.direction, "newspecial": f.newspecial, "texture": f.texture,
                    "floordestheight": f.dest, "speed": f.speed),
                Kind::Ceiling(c) => put!(s, "kind": 3, "type": c.typ, "sector": c.sector,
                    "bottomheight": c.bottomheight, "topheight": c.topheight, "speed": c.speed, "crush": c.crush,
                    "direction": c.direction, "tag": c.tag, "olddirection": c.olddirection),
                Kind::Plat(p) => put!(s, "kind": 4, "sector": p.sector, "speed": p.speed, "low": p.low,
                    "high": p.high, "wait": p.wait, "count": p.count, "status": p.status, "oldstatus": p.oldstatus,
                    "crush": p.crush, "tag": p.tag, "type": p.typ),
                Kind::Flash(b) => put!(s, "kind": 5, "sector": b.sector, "count": b.count, "maxlight": b.maxlight,
                    "minlight": b.minlight, "maxtime": b.a, "mintime": b.b),
                Kind::Strobe(b) => put!(s, "kind": 6, "sector": b.sector, "count": b.count, "minlight": b.minlight,
                    "maxlight": b.maxlight, "darktime": b.a, "brighttime": b.b),
                Kind::Glow(g) => put!(s, "kind": 7, "sector": g.sector, "minlight": g.minlight,
                    "maxlight": g.maxlight, "direction": g.direction),
                Kind::Flicker(b) => put!(s, "kind": 8, "sector": b.sector, "count": b.count, "maxlight": b.maxlight,
                    "minlight": b.minlight),
            }
        }
        s.rec("tail");
        s.v("numspechit", self.mv.numspechit);
    }

    /// Emits the hash line (and the dump) for the tic that has just run.
    pub fn emit_hash(&mut self, gametic: i32) {
        if self.hash.file.is_none() && self.hash.dump_tic.is_none() {
            return;
        }
        let order = self.mobj_order();
        let mut index = std::mem::take(&mut self.hash.index);
        index.clear();
        index.resize(self.mo.len(), 0);
        for (i, &m) in order.iter().enumerate() {
            index[m] = i as u32 + 1;
        }
        let idx = |m: usize| if m == NIL { -1 } else { index[m] as i32 - 1 };

        if self.hash.file.is_some() {
            let mut h: [Fnv; 6] = std::array::from_fn(|_| Fnv::new());
            h[0].v("", self.prnd as i32);
            self.sec_players(&mut h[1], &idx);
            self.sec_mobjs(&mut h[2], &order, &idx);
            self.sec_sectors(&mut h[3], &idx);
            self.sec_lines(&mut h[4]);
            self.sec_specials(&mut h[5]);
            let mut all = Fnv::new();
            for v in [self.leveltime, gametic, self.gameepisode, self.gamemap] {
                all.v("", v);
            }
            for s in &h {
                all.v("", s.0 as i32);
            }
            let line = format!(
                "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
                gametic, self.gameepisode, self.gamemap, self.leveltime, self.prnd, h[1].0, h[2].0, h[3].0, h[4].0,
                h[5].0, all.0
            );
            if let Some(f) = &mut self.hash.file {
                if let Err(e) = f.write_all(line.as_bytes()) {
                    panic!("writing the state hash: {e}");
                }
            }
            self.hash.lines += 1;
        }
        if self.hash.dump_tic == Some(gametic) {
            let mut secs: [Json; 6] = Default::default();
            secs[0].v("prndindex", self.prnd as i32);
            self.sec_players(&mut secs[1], &idx);
            self.sec_mobjs(&mut secs[2], &order, &idx);
            self.sec_sectors(&mut secs[3], &idx);
            self.sec_lines(&mut secs[4]);
            self.sec_specials(&mut secs[5]);
            let mut out = format!(
                "{{\"gametic\":{gametic},\"leveltime\":{},\"episode\":{},\"map\":{}",
                self.leveltime, self.gameepisode, self.gamemap
            );
            for (n, mut s) in ["R", "P", "M", "S", "L", "T"].iter().zip(secs) {
                s.close();
                out.push_str(&format!(",\n\"{n}\":[\n{}\n]", s.out));
            }
            out.push_str("}\n");
            let path = format!("{}.{}.json", self.hash.path, gametic);
            if let Err(e) = std::fs::write(&path, out) {
                eprintln!("could not write {path}: {e}");
            }
        }
        self.hash.index = index;
    }
}
