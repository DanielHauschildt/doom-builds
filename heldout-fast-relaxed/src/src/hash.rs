// State checksum (chapter 14).
use crate::game::*;
use crate::spec::*;

pub struct Fnv(pub u32);
impl Fnv {
    #[inline]
    pub fn new() -> Fnv {
        Fnv(0x811C9DC5)
    }
    #[inline]
    pub fn put(&mut self, v: i32) {
        let mut h = self.0;
        for b in (v as u32).to_le_bytes() {
            h ^= b as u32;
            h = h.wrapping_mul(0x01000193);
        }
        self.0 = h;
    }
}

pub struct HashLine {
    pub r: u32,
    pub p: u32,
    pub m: u32,
    pub s: u32,
    pub l: u32,
    pub t: u32,
    pub all: u32,
}

/// Collects all values of each section; used for both the hash and the JSON dump.
pub fn sections(g: &Game, mut sink: impl FnMut(usize, i32)) {
    // object numbers
    let mut num = vec![-1i32; g.mobjs.len()];
    let mut n = 0;
    for (i, m) in g.mobjs.iter().enumerate() {
        if !m.removed {
            num[i] = n;
            n += 1;
        }
    }
    let on = |r: i32| -> i32 { if r < 0 || r as usize >= num.len() { -1 } else { num[r as usize] } };
    // R
    sink(0, g.prndindex as i32);
    // P
    for i in 0..MAXPLAYERS {
        sink(1, g.playeringame[i] as i32);
        if !g.playeringame[i] {
            continue;
        }
        let p = &g.players[i];
        sink(1, p.playerstate);
        sink(1, on(p.mo));
        if p.mo >= 0 {
            let m = &g.mobjs[p.mo as usize];
            for v in [m.x, m.y, m.z, m.angle as i32, m.momx, m.momy, m.momz] {
                sink(1, v);
            }
        } else {
            for _ in 0..7 {
                sink(1, 0);
            }
        }
        for v in [p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype, p.readyweapon, p.pendingweapon] {
            sink(1, v);
        }
        for v in p.ammo {
            sink(1, v);
        }
        for v in p.maxammo {
            sink(1, v);
        }
        for v in p.weaponowned {
            sink(1, v as i32);
        }
        for v in p.cards {
            sink(1, v as i32);
        }
        for v in p.powers {
            sink(1, v);
        }
        sink(1, p.backpack as i32);
        for v in [p.killcount, p.itemcount, p.secretcount, p.damagecount, p.bonuscount, p.extralight, p.fixedcolormap, p.refire] {
            sink(1, v);
        }
        sink(1, p.attackdown as i32);
        sink(1, p.usedown as i32);
        sink(1, p.cheats);
        sink(1, on(p.attacker));
        for ps in p.psprites.iter() {
            sink(1, ps.state);
            sink(1, ps.tics);
            sink(1, ps.sx);
            sink(1, ps.sy);
        }
    }
    // M
    sink(2, n);
    for m in g.mobjs.iter() {
        if m.removed {
            continue;
        }
        for v in [
            m.type_ as i32,
            m.x,
            m.y,
            m.z,
            m.angle as i32,
            m.momx,
            m.momy,
            m.momz,
            m.floorz,
            m.ceilingz,
            m.radius,
            m.height,
            m.health,
            m.state,
            m.tics,
            m.sprite,
            m.frame,
            m.flags as i32,
            m.movedir,
            m.movecount,
            m.reactiontime,
            m.threshold,
            m.lastlook,
            on(m.target),
            on(m.tracer),
            m.player,
        ] {
            sink(2, v);
        }
    }
    // S
    for s in g.lv.sectors[..g.lv.numsectors].iter() {
        for v in [
            s.floorheight,
            s.ceilingheight,
            s.lightlevel,
            s.special,
            s.tag,
            s.floorpic,
            s.ceilingpic,
            (s.specialdata >= 0) as i32,
            s.soundtraversed,
            on(s.soundtarget),
        ] {
            sink(3, v);
        }
    }
    // L
    for l in g.lv.lines.iter() {
        sink(4, l.special);
        sink(4, l.flags & !256);
    }
    for s in g.lv.sides.iter() {
        for v in [s.textureoffset, s.rowoffset, s.toptexture, s.bottomtexture, s.midtexture] {
            sink(4, v);
        }
    }
    // T
    for t in g.thinkers.iter() {
        if let Thinker::Mover(k) = *t {
            let m = &g.movers[k as usize];
            if m.removed {
                continue;
            }
            sink(5, m.kind as i32);
            let vals: Vec<i32> = match m.kind {
                MK_DOOR => vec![m.type_, m.sector, m.topheight, m.speed, m.direction, m.topwait, m.topcountdown],
                MK_FLOOR => vec![m.type_, m.crush, m.sector, m.direction, m.newspecial, m.texture, m.floordestheight, m.speed],
                MK_CEILING => vec![m.type_, m.sector, m.bottomheight, m.topheight, m.speed, m.crush, m.direction, m.tag, m.olddirection],
                MK_PLAT => vec![m.sector, m.speed, m.low, m.high, m.wait, m.count, m.status, m.oldstatus, m.crush, m.tag, m.type_],
                MK_FLASH => vec![m.sector, m.count, m.maxlight, m.minlight, m.maxtime, m.mintime],
                MK_STROBE => vec![m.sector, m.count, m.minlight, m.maxlight, m.darktime, m.brighttime],
                MK_GLOW => vec![m.sector, m.minlight, m.maxlight, m.direction],
                _ => vec![m.sector, m.count, m.maxlight, m.minlight],
            };
            for v in vals {
                sink(5, v);
            }
        }
    }
    sink(5, g.numspechit);
}

pub fn compute(g: &Game, gametic_before: i32) -> HashLine {
    let mut h = [Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new(), Fnv::new()];
    sections(g, |s, v| h[s].put(v));
    let mut a = Fnv::new();
    a.put(g.leveltime);
    a.put(gametic_before);
    a.put(g.gameepisode);
    a.put(g.gamemap);
    let mut rr = Fnv::new();
    rr.put(g.prndindex as i32);
    a.put(rr.0 as i32);
    for s in h.iter().skip(1) {
        a.put(s.0 as i32);
    }
    HashLine { r: g.prndindex as u32, p: h[1].0, m: h[2].0, s: h[3].0, l: h[4].0, t: h[5].0, all: a.0 }
}

pub fn format_line(g: &Game, gametic_before: i32, h: &HashLine) -> String {
    format!(
        "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
        gametic_before, g.gameepisode, g.gamemap, g.leveltime, h.r, h.p, h.m, h.s, h.l, h.t, h.all
    )
}

pub fn dump_json(g: &Game) -> String {
    let names = ["R", "P", "M", "S", "L", "T"];
    let mut vals: Vec<Vec<i32>> = vec![Vec::new(); 6];
    sections(g, |s, v| vals[s].push(v));
    let mut out = String::from("{");
    for (i, n) in names.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!("\"{}\":[", n));
        let parts: Vec<String> = vals[i].iter().map(|v| v.to_string()).collect();
        out.push_str(&parts.join(","));
        out.push(']');
    }
    out.push_str("}\n");
    out
}
