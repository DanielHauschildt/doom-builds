//! State check (chapter 14)
use crate::game::*;

pub struct Fnv(pub u32);
impl Fnv {
    pub fn new() -> Fnv {
        Fnv(0x811C9DC5)
    }
    #[inline]
    pub fn put(&mut self, v: i32) {
        for b in v.to_le_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(0x01000193);
        }
    }
}
pub trait Sink {
    /// a new group (player 0, object 5, ...) begins
    fn group(&mut self, _name: &str, _i: usize) {}
    fn val(&mut self, name: &str, v: i32);
}
impl Sink for Fnv {
    #[inline]
    fn val(&mut self, _: &str, v: i32) {
        self.put(v)
    }
}
/// writes the values as JSON
#[derive(Default)]
pub struct Json {
    groups: Vec<String>,
    cur: String,
}
impl Json {
    fn end(&mut self) {
        if !self.cur.is_empty() {
            self.groups.push(format!("{{{}}}", std::mem::take(&mut self.cur)));
        }
    }
}
impl Sink for Json {
    fn group(&mut self, name: &str, i: usize) {
        self.end();
        self.cur = format!("\"{name}\": {i}");
    }
    fn val(&mut self, name: &str, v: i32) {
        let c = if self.cur.is_empty() { "" } else { ", " };
        self.cur += &format!("{c}\"{name}\": {v}");
    }
}

impl Game {
    fn emit_players(&self, num: &dyn Fn(i32) -> i32, s: &mut dyn Sink) {
        for i in 0..4 {
            s.group("player", i);
            s.val("in game", self.playeringame[i] as i32);
            if !self.playeringame[i] {
                continue;
            }
            let p = &self.players[i];
            s.val("life", p.life as i32);
            s.val("body", num(p.mo));
            let b = if p.mo >= 0 { Some(&self.mobjs[p.mo as usize]) } else { None };
            let g = |f: fn(&Mobj) -> i32| b.map_or(0, f);
            s.val("x", g(|m| m.x));
            s.val("y", g(|m| m.y));
            s.val("z", g(|m| m.z));
            s.val("angle", g(|m| m.angle as i32));
            s.val("momentum x", g(|m| m.momx));
            s.val("momentum y", g(|m| m.momy));
            s.val("momentum z", g(|m| m.momz));
            s.val("eye height in level", p.viewz);
            s.val("eye height", p.viewheight);
            s.val("eye height change", p.deltaviewheight);
            s.val("bob", p.bob);
            s.val("health", p.health);
            s.val("armor", p.armor);
            s.val("armor class", p.armortype);
            s.val("weapon", p.ready);
            s.val("next weapon", p.pending);
            p.ammo.iter().enumerate().for_each(|(i, &v)| s.val(&format!("ammo {i}"), v));
            p.maxammo.iter().enumerate().for_each(|(i, &v)| s.val(&format!("max ammo {i}"), v));
            p.owned.iter().enumerate().for_each(|(i, &v)| s.val(&format!("owned {i}"), v as i32));
            p.cards.iter().enumerate().for_each(|(i, &v)| s.val(&format!("key {i}"), v as i32));
            p.powers.iter().enumerate().for_each(|(i, &v)| s.val(&format!("power {i}"), v));
            s.val("backpack", p.backpack as i32);
            s.val("kills", p.kills);
            s.val("items", p.items);
            s.val("secrets", p.secrets);
            s.val("red flash", p.damagecount);
            s.val("pickup flash", p.bonuscount);
            s.val("extra light", p.extralight);
            s.val("fixed light table", p.fixedcolormap);
            s.val("refire", p.refire);
            s.val("fire held", p.attackdown as i32);
            s.val("use held", p.usedown as i32);
            s.val("cheats", p.cheats);
            s.val("attacker", num(p.attacker));
            for (n, q) in ["weapon", "flash"].iter().zip(&p.psp) {
                s.val(&format!("{n} state"), if q.state == 0 { -1 } else { q.state });
                s.val(&format!("{n} tics"), q.tics);
                s.val(&format!("{n} x"), q.sx);
                s.val(&format!("{n} y"), q.sy);
            }
        }
    }
    fn emit_objects(&self, num: &dyn Fn(i32) -> i32, s: &mut dyn Sink) {
        let live = self.thinkers.iter().filter_map(|t| match *t {
            Thinker::Obj(m) if !self.mobjs[m].removed => Some(&self.mobjs[m]),
            _ => None,
        });
        s.val("count", live.clone().count() as i32);
        for (i, m) in live.enumerate() {
            s.group("object", i);
            for (n, v) in [
                ("type", m.typ),
                ("x", m.x),
                ("y", m.y),
                ("z", m.z),
                ("angle", m.angle as i32),
                ("momentum x", m.momx),
                ("momentum y", m.momy),
                ("momentum z", m.momz),
                ("floor below", m.floorz),
                ("ceiling above", m.ceilingz),
                ("radius", m.radius),
                ("height", m.height),
                ("health", m.health),
                ("state", m.state),
                ("tics", m.tics),
                ("sprite", m.sprite),
                ("picture", m.frame),
                ("flags", m.flags),
                ("walking direction", m.movedir),
                ("step count", m.movecount),
                ("reaction time", m.reaction),
                ("loyalty", m.threshold),
                ("next player", m.lastlook),
                ("target", num(m.target)),
                ("second target", num(m.tracer)),
                ("player", m.player),
            ] {
                s.val(n, v);
            }
        }
    }
    fn emit_sectors(&self, num: &dyn Fn(i32) -> i32, s: &mut dyn Sink) {
        for (i, c) in self.l.sectors[..self.l.numsectors].iter().enumerate() {
            s.group("sector", i);
            for (n, v) in [
                ("floor", c.floor),
                ("ceiling", c.ceil),
                ("light", c.light),
                ("special", c.special),
                ("tag", c.tag),
                ("floor flat", c.floorpic),
                ("ceiling flat", c.ceilpic),
                ("mover", (c.mover != NONE) as i32),
                ("noise", c.soundtraversed),
                ("heard", num(c.soundtarget)),
            ] {
                s.val(n, v);
            }
        }
    }
    fn emit_lines(&self, s: &mut dyn Sink) {
        for (i, l) in self.l.lines.iter().enumerate() {
            s.group("line", i);
            s.val("special", l.special);
            s.val("flags", l.flags & !ML_MAPPED);
        }
        for (i, l) in self.l.sides.iter().enumerate() {
            s.group("side", i);
            s.val("x offset", l.xoff);
            s.val("y offset", l.yoff);
            s.val("upper", l.top);
            s.val("lower", l.bottom);
            s.val("middle", l.mid);
        }
    }
    fn emit_movers(&self, s: &mut dyn Sink) {
        let mut i = 0;
        for t in &self.thinkers {
            let Thinker::Mov(k) = *t else { continue };
            let m = &self.movers[k];
            if !m.alive {
                continue;
            }
            s.group("mover", i);
            i += 1;
            let sec = m.sector as i32;
            let (kind, v): (i32, Vec<(&str, i32)>) = match m.kind {
                MK::Door => (
                    1,
                    vec![
                        ("type", m.typ),
                        ("sector", sec),
                        ("top", m.high),
                        ("speed", m.speed),
                        ("direction", m.dir),
                        ("wait", m.wait),
                        ("remaining wait", m.count),
                    ],
                ),
                MK::Floor => (
                    2,
                    vec![
                        ("type", m.typ),
                        ("crushing", m.crush),
                        ("sector", sec),
                        ("direction", m.dir),
                        ("new special", m.newspecial),
                        ("new flat", m.texture),
                        ("goal", m.dest),
                        ("speed", m.speed),
                    ],
                ),
                MK::Ceiling => (
                    3,
                    vec![
                        ("type", m.typ),
                        ("sector", sec),
                        ("bottom", m.low),
                        ("top", m.high),
                        ("speed", m.speed),
                        ("crushing", m.crush),
                        ("direction", m.dir),
                        ("tag", m.tag),
                        ("old direction", m.olddir),
                    ],
                ),
                MK::Plat => (
                    4,
                    vec![
                        ("sector", sec),
                        ("speed", m.speed),
                        ("low", m.low),
                        ("high", m.high),
                        ("wait", m.wait),
                        ("count", m.count),
                        ("phase", m.status),
                        ("old phase", m.oldstatus),
                        ("crushing", m.crush),
                        ("tag", m.tag),
                        ("type", m.typ),
                    ],
                ),
                MK::Flash => (
                    5,
                    vec![
                        ("sector", sec),
                        ("count", m.count),
                        ("bright", m.bright),
                        ("dark", m.dark),
                        ("longest bright", m.maxtime),
                        ("longest dark", m.mintime),
                    ],
                ),
                MK::Strobe => (
                    6,
                    vec![
                        ("sector", sec),
                        ("count", m.count),
                        ("dark", m.dark),
                        ("bright", m.bright),
                        ("dark time", m.mintime),
                        ("bright time", m.maxtime),
                    ],
                ),
                MK::Glow => (7, vec![("sector", sec), ("dark", m.dark), ("bright", m.bright), ("direction", m.dir)]),
                _ => (8, vec![("sector", sec), ("count", m.count), ("bright", m.bright), ("dark", m.dark)]),
            };
            s.val("kind", kind);
            for (n, x) in v {
                s.val(n, x);
            }
        }
        s.group("end", 0);
        s.val("touched lines", self.numspechit);
    }
    fn numbers(&self) -> Vec<i32> {
        let mut n = vec![-1; self.mobjs.len()];
        let mut c = 0;
        for t in &self.thinkers {
            if let Thinker::Obj(m) = *t {
                if !self.mobjs[m].removed {
                    n[m] = c;
                    c += 1;
                }
            }
        }
        n
    }
    /// the line of §4; clock: game clock before the tic
    pub fn state_line(&self, clock: i32) -> String {
        let n = self.numbers();
        let num = |m: i32| if m < 0 { -1 } else { n[m as usize] };
        let mut h: [Fnv; 5] = std::array::from_fn(|_| Fnv::new());
        self.emit_players(&num, &mut h[0]);
        self.emit_objects(&num, &mut h[1]);
        self.emit_sectors(&num, &mut h[2]);
        self.emit_lines(&mut h[3]);
        self.emit_movers(&mut h[4]);
        let mut r = Fnv::new();
        r.put(self.prnd as i32);
        let mut a = Fnv::new();
        for v in [self.leveltime, clock, self.episode, self.map, r.0 as i32] {
            a.put(v);
        }
        h.iter().for_each(|x| a.put(x.0 as i32));
        format!(
            "{clock} {} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
            self.mapname(),
            self.leveltime,
            self.prnd,
            h[0].0,
            h[1].0,
            h[2].0,
            h[3].0,
            h[4].0,
            a.0
        )
    }
    pub fn state_dump(&self, clock: i32) -> String {
        let n = self.numbers();
        let num = |m: i32| if m < 0 { -1 } else { n[m as usize] };
        let mut out = format!(
            "{{\"game clock\": {clock}, \"map\": \"{}\", \"level clock\": {}, \"episode\": {}, \"map number\": {},\n\"R\": {}",
            self.mapname(),
            self.leveltime,
            self.episode,
            self.map,
            self.prnd
        );
        let sec: [(&str, &dyn Fn(&mut Json)); 5] = [
            ("P", &|j| self.emit_players(&num, j)),
            ("M", &|j| self.emit_objects(&num, j)),
            ("S", &|j| self.emit_sectors(&num, j)),
            ("L", &|j| self.emit_lines(j)),
            ("T", &|j| self.emit_movers(j)),
        ];
        for (k, f) in sec {
            let mut j = Json::default();
            f(&mut j);
            j.end();
            out += &format!(",\n\"{k}\": [\n{}\n]", j.groups.join(",\n"));
        }
        out + "}\n"
    }
}
