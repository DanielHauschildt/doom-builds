//! The state check (chapter 14, and §8 of the variant). Never changes the game.
use super::spec::Mover;
use super::*;
use std::fmt::Write;

/// FNV-1a over 32-bit numbers, and optionally the numbers themselves.
struct Fnv {
    h: u32,
    dump: Option<Vec<i64>>,
}
const P: u32 = 0x01000193;
const P4: u32 = P.wrapping_mul(P).wrapping_mul(P).wrapping_mul(P);

impl Fnv {
    fn new(dump: bool) -> Fnv {
        Fnv { h: 0x811C9DC5, dump: dump.then(Vec::new) }
    }
    #[inline]
    fn w(&mut self, v: i32) {
        for b in v.to_le_bytes() {
            self.h = (self.h ^ b as u32).wrapping_mul(P);
        }
        if let Some(d) = &mut self.dump {
            d.push(v as i64);
        }
    }
    /// a number from 0 to 255
    #[inline]
    fn small(&mut self, v: u8) {
        self.h = (self.h ^ v as u32).wrapping_mul(P4);
        if let Some(d) = &mut self.dump {
            d.push(v as i64);
        }
    }
    fn all(&mut self, v: &[i32]) {
        for &x in v {
            self.w(x);
        }
    }
}

impl Game {
    /// The line of this tic (§4), and with `dump` all values as JSON.
    pub fn state_line(&mut self, dump: bool) -> (String, Option<String>) {
        let mut n = 0;
        for i in 0..self.thinkers.len() {
            if let Thinker::Mobj(m) = self.thinkers[i] {
                if !self.mo[m].removed {
                    self.mo[m].ord = n;
                    n += 1;
                }
            }
        }
        let num = |m: usize| if m == NONE || m >= self.mo.len() || self.mo[m].removed { -1 } else { self.mo[m].ord };

        let mut p = Fnv::new(dump);
        for i in 0..4 {
            p.w(self.playeringame[i] as i32);
            if !self.playeringame[i] {
                continue;
            }
            let q = &self.players[i];
            let o = if q.mo == NONE { Mobj::default() } else { self.mo[q.mo].clone() };
            p.all(&[q.life as i32, num(q.mo), o.x, o.y, o.z, o.angle as i32, o.momx, o.momy, o.momz]);
            p.all(&[q.viewz, q.viewheight, q.deltaviewheight, q.bob, q.health, q.armorpoints, q.armortype]);
            p.all(&[q.ready as i32, q.pending as i32]);
            p.all(&q.ammo);
            p.all(&q.maxammo);
            q.owned.iter().for_each(|&b| p.w(b as i32));
            q.cards.iter().for_each(|&b| p.w(b as i32));
            p.all(&q.powers);
            p.all(&[q.backpack as i32, q.kills, q.items, q.secrets, q.damagecount, q.bonuscount, q.extralight, q.fixedcolormap]);
            p.all(&[q.refire, q.attackdown as i32, q.usedown as i32, q.cheats, num(q.attacker)]);
            for s in &q.psp {
                p.all(&[s.state, s.tics, s.sx, s.sy]);
            }
        }

        let mut m = Fnv::new(dump);
        m.w(n);
        for t in &self.thinkers {
            let Thinker::Mobj(i) = *t else { continue };
            let o = &self.mo[i];
            if o.removed {
                continue;
            }
            m.all(&[o.ty as i32, o.x, o.y, o.z, o.angle as i32, o.momx, o.momy, o.momz, o.floorz, o.ceilingz, o.radius, o.height]);
            m.all(&[o.health, o.state as i32, o.tics, o.sprite, o.frame, o.flags as i32, o.movedir, o.movecount, o.reactiontime]);
            m.all(&[o.threshold, o.lastlook, num(o.target), num(o.tracer), o.player]);
        }

        let mut s = Fnv::new(dump);
        for c in &self.sectors[..self.numsectors] {
            s.all(&[c.floor, c.ceil, c.light as i32, c.special as i32, c.tag as i32, c.floorpic, c.ceilpic]);
            s.all(&[(c.mover != NONE) as i32, c.soundtraversed, num(c.soundtarget)]);
        }

        let mut l = Fnv::new(dump);
        for x in &self.lines {
            l.all(&[x.special as i32, (x.flags & !ML_MAPPED) as i32]);
        }
        for x in &self.sides {
            l.all(&[x.xoff, x.yoff, x.top, x.bottom, x.mid]);
        }

        let mut t = Fnv::new(dump);
        for k in &self.thinkers {
            let Thinker::Mover(i) = *k else { continue };
            if self.movers[i].removed {
                continue;
            }
            match &self.movers[i].m {
                Mover::Door(d) => t.all(&[1, d.ty, d.sector as i32, d.top, d.speed, d.direction, d.wait, d.count]),
                Mover::Floor(f) => t.all(&[2, f.ty, f.crush, f.sector as i32, f.direction, f.newspecial, f.newflat, f.dest, f.speed]),
                Mover::Ceiling(c) => t.all(&[3, c.ty, c.sector as i32, c.bottom, c.top, c.speed, c.crush, c.direction, c.tag, c.olddirection]),
                Mover::Plat(q) => t.all(&[4, q.sector as i32, q.speed, q.low, q.high, q.wait, q.count, q.status, q.oldstatus, q.crush, q.tag, q.ty]),
                Mover::Flash(f) => t.all(&[5, f.sector as i32, f.count, f.max, f.min, f.maxtime, f.mintime]),
                Mover::Strobe(f) => t.all(&[6, f.sector as i32, f.count, f.min, f.max, f.darktime, f.brighttime]),
                Mover::Glow(g) => t.all(&[7, g.sector as i32, g.min, g.max, g.direction]),
                Mover::Fire(f) => t.all(&[8, f.sector as i32, f.count, f.max, f.min]),
            }
        }
        t.w(self.tm.numspechit);

        let mut k = Fnv::new(dump);
        let q = &self.paint;
        k.all(&[q.n_inside, q.n_yours, q.n_theirs, q.countdown]);
        for i in 0..4 {
            if self.playeringame[i] {
                let p = &self.players[i];
                k.all(&[p.storm, p.points, p.diving as i32, p.protect, p.covered, p.giveup, p.usehold]);
            }
        }
        for &c in &q.sq {
            k.small(c);
        }

        let mut r = Fnv::new(dump);
        r.w(self.prnd as i32);
        let mut a = Fnv::new(dump);
        a.all(&[self.leveltime, self.gametic - 1, self.episode, self.map]);
        for x in [&r, &p, &m, &s, &l, &t, &k] {
            a.w(x.h as i32);
        }
        let line = format!(
            "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} K={:08x} ALL={:08x}",
            self.gametic - 1, self.episode, self.map, self.leveltime, self.prnd, p.h, m.h, s.h, l.h, t.h, k.h, a.h
        );
        let json = dump.then(|| {
            let mut o = String::from("{\n");
            for (name, f) in [("R", &r), ("P", &p), ("M", &m), ("S", &s), ("L", &l), ("T", &t), ("K", &k), ("ALL", &a)] {
                let v: Vec<String> = f.dump.as_ref().unwrap().iter().map(|x| x.to_string()).collect();
                let _ = writeln!(o, " \"{name}\": {{\"hash\": \"{:08x}\", \"values\": [{}]}}{}", f.h, v.join(","), if name == "ALL" { "" } else { "," });
            }
            o + "}\n"
        });
        (line, json)
    }
}
