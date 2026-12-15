//! State check (spec chapter 14).
use crate::game::*;
use crate::specials::Kind;

fn fnv(v: &[i32]) -> u32 {
    let mut h = 0x811C_9DC5u32;
    for x in v {
        for b in x.to_le_bytes() {
            h = (h ^ b as u32).wrapping_mul(0x0100_0193);
        }
    }
    h
}

pub struct Sections {
    pub r: i32,
    pub p: Vec<i32>,
    pub m: Vec<i32>,
    pub s: Vec<i32>,
    pub l: Vec<i32>,
    pub t: Vec<i32>,
}

impl Game {
    pub fn state_sections(&self) -> Sections {
        let live = self.live_mobjs();
        let mut num = vec![-1i32; self.mobjs.len()];
        for (i, &m) in live.iter().enumerate() {
            num[m as usize] = i as i32;
        }
        let nr = |o: Option<Id>| o.map_or(-1, |o| num[o as usize]);

        let mut p = Vec::new();
        for i in 0..4 {
            p.push(self.ingame[i] as i32);
            if !self.ingame[i] {
                continue;
            }
            let pl = &self.players[i];
            p.push(pl.life as i32);
            p.push(nr(pl.mo));
            match pl.mo {
                Some(m) => {
                    let m = self.m(m);
                    p.extend([m.x, m.y, m.z, m.angle as i32, m.momx, m.momy, m.momz]);
                }
                None => p.extend([0; 7]),
            }
            p.extend([pl.viewz, pl.viewheight, pl.deltaviewheight, pl.bob]);
            p.extend([pl.health, pl.armorpoints, pl.armortype, pl.readyweapon as i32, pl.pendingweapon as i32]);
            p.extend(pl.ammo);
            p.extend(pl.maxammo);
            p.extend(pl.weaponowned.map(|b| b as i32));
            p.extend(pl.cards.map(|b| b as i32));
            p.extend(pl.powers);
            p.push(pl.backpack as i32);
            p.extend([pl.killcount, pl.itemcount, pl.secretcount]);
            p.extend([pl.damagecount, pl.bonuscount, pl.extralight, pl.fixedcolormap]);
            p.extend([pl.refire, pl.attackdown as i32, pl.usedown as i32, pl.cheats, nr(pl.attacker)]);
            for s in &pl.psprites {
                p.extend([s.state.map_or(-1, |s| s as i32), s.tics, s.sx, s.sy]);
            }
        }

        let mut m = vec![live.len() as i32];
        for &i in &live {
            let o = self.m(i);
            m.extend([
                o.typ as i32, o.x, o.y, o.z, o.angle as i32, o.momx, o.momy, o.momz, o.floorz, o.ceilingz, o.radius, o.height,
                o.health, o.state as i32, o.tics, o.sprite, o.frame, o.flags as i32, o.movedir, o.movecount, o.reactiontime,
                o.threshold, o.lastlook, nr(o.target), nr(o.tracer), o.player.map_or(-1, |p| p as i32),
            ]);
        }

        let mut s = Vec::new();
        for c in &self.sectors[..self.nsec] {
            s.extend([
                c.floor, c.ceil, c.light as i32, c.special as i32, c.tag as i32, c.floorpic, c.ceilpic, c.mover.is_some() as i32,
                c.soundtraversed, nr(c.soundtarget),
            ]);
        }

        let mut l = Vec::new();
        for c in &self.lines {
            l.extend([c.special as i32, c.flags & !256]);
        }
        for c in &self.sides {
            l.extend([c.xoff, c.yoff, c.top, c.bottom, c.mid]);
        }

        let mut t = Vec::new();
        for o in &self.order {
            let v = match *o {
                Thinker::Mover(i) if !self.movers[i].removed => &self.movers[i],
                _ => continue,
            };
            let sec = v.sector as i32;
            t.push(v.kind as i32);
            match v.kind {
                Kind::Door => t.extend([v.typ, sec, v.top, v.speed, v.dir, v.wait, v.count]),
                Kind::Floor => t.extend([v.typ, v.crush, sec, v.dir, v.newspecial, v.newflat, v.bottom, v.speed]),
                Kind::Ceiling => t.extend([v.typ, sec, v.bottom, v.top, v.speed, v.crush, v.dir, v.tag, v.olddir]),
                Kind::Lift => t.extend([sec, v.speed, v.bottom, v.top, v.wait, v.count, v.dir, v.olddir, v.crush, v.tag, v.typ]),
                Kind::Broken => t.extend([sec, v.count, v.bright, v.dark, v.brighttime, v.darktime]),
                Kind::Strobe => t.extend([sec, v.count, v.dark, v.bright, v.darktime, v.brighttime]),
                Kind::Glow => t.extend([sec, v.dark, v.bright, v.dir]),
                Kind::Flicker => t.extend([sec, v.count, v.bright, v.dark]),
            }
        }
        t.push(self.numspechit);
        Sections { r: self.rndindex as i32, p, m, s, l, t }
    }

    /// The line for the tic that has just been run.
    pub fn hash_line(&self) -> String {
        let s = self.state_sections();
        let tic = self.gametic - 1;
        let h = [fnv(&[s.r]), fnv(&s.p), fnv(&s.m), fnv(&s.s), fnv(&s.l), fnv(&s.t)];
        let mut all = vec![self.leveltime, tic, self.episode, self.map];
        all.extend(h.map(|x| x as i32));
        format!(
            "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}\n",
            tic, self.episode, self.map, self.leveltime, s.r, h[1], h[2], h[3], h[4], h[5], fnv(&all)
        )
    }

    pub fn dump_json(&self) -> String {
        let s = self.state_sections();
        let j = |v: &[i32]| format!("[{}]", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
        let rows = |v: &[i32], n: usize| v.chunks(n).map(j).collect::<Vec<_>>().join(",\n  ");
        let nl = self.lines.len() * 2;
        format!(
            "{{\n\"tic\": {},\n\"episode\": {},\n\"map\": {},\n\"leveltime\": {},\n\"R\": {},\n\"P\": {},\n\"M\": {{\"count\": {}, \"objects\": [\n  {}\n]}},\n\"S\": [\n  {}\n],\n\"L\": {{\"lines\": [\n  {}\n], \"sides\": [\n  {}\n]}},\n\"T\": {}\n}}\n",
            self.gametic - 1,
            self.episode,
            self.map,
            self.leveltime,
            s.r,
            j(&s.p),
            s.m[0],
            rows(&s.m[1..], 26),
            rows(&s.s, 10),
            rows(&s.l[..nl], 2),
            rows(&s.l[nl..], 5),
            j(&s.t)
        )
    }
}
