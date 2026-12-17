//! TEST-INTERFACE: checksums of the whole game state after every tic. Never changes the game.
use crate::game::*;

pub struct Fnv {
    pub h: u32,
    /// values for -statedump
    pub dump: Option<Vec<i64>>,
}

impl Fnv {
    pub fn new(dump: bool) -> Fnv {
        Fnv { h: 0x811C9DC5, dump: if dump { Some(Vec::new()) } else { None } }
    }
    #[inline]
    pub fn v(&mut self, x: i32) {
        for b in (x as u32).to_le_bytes() {
            self.h ^= b as u32;
            self.h = self.h.wrapping_mul(0x01000193);
        }
        if let Some(d) = &mut self.dump {
            d.push(x as i64);
        }
    }
    pub fn b(&mut self, x: bool) {
        self.v(x as i32)
    }
}

pub struct StateHash {
    pub line: String,
    pub json: Option<String>,
}

fn sections(w: &World, dump: bool) -> (Vec<(&'static str, Fnv)>, Vec<i32>) {
    // object numbers
    let mut num = vec![-1i32; w.mobjs.len()];
    let ids = w.mobj_ids();
    for (n, &id) in ids.iter().enumerate() {
        num[id] = n as i32;
    }
    let onum = |o: Option<MobjId>| -> i32 {
        match o {
            Some(id) if id < num.len() => num[id],
            _ => -1,
        }
    };

    let mut r = Fnv::new(dump);
    r.v(w.rng.prndindex as i32);

    let mut p = Fnv::new(dump);
    for i in 0..MAXPLAYERS {
        p.b(w.playeringame[i]);
        if !w.playeringame[i] {
            continue;
        }
        let pl = &w.players[i];
        p.v(pl.playerstate as i32);
        p.v(onum(pl.mo));
        if let Some(mo) = pl.mo {
            let m = &w.mobjs[mo];
            p.v(m.x);
            p.v(m.y);
            p.v(m.z);
            p.v(m.angle as i32);
            p.v(m.momx);
            p.v(m.momy);
            p.v(m.momz);
        } else {
            for _ in 0..7 {
                p.v(0);
            }
        }
        p.v(pl.viewz);
        p.v(pl.viewheight);
        p.v(pl.deltaviewheight);
        p.v(pl.bob);
        p.v(pl.health);
        p.v(pl.armorpoints);
        p.v(pl.armortype);
        p.v(pl.readyweapon as i32);
        p.v(pl.pendingweapon as i32);
        for a in 0..NUMAMMO {
            p.v(pl.ammo[a]);
        }
        for a in 0..NUMAMMO {
            p.v(pl.maxammo[a]);
        }
        for wp in 0..NUMWEAPONS {
            p.b(pl.weaponowned[wp]);
        }
        for k in 0..NUMCARDS {
            p.b(pl.cards[k]);
        }
        for k in 0..NUMPOWERS {
            p.v(pl.powers[k]);
        }
        p.b(pl.backpack);
        p.v(pl.killcount);
        p.v(pl.itemcount);
        p.v(pl.secretcount);
        p.v(pl.damagecount);
        p.v(pl.bonuscount);
        p.v(pl.extralight);
        p.v(pl.fixedcolormap);
        p.v(pl.refire);
        p.b(pl.attackdown);
        p.b(pl.usedown);
        p.v(pl.cheats);
        p.v(onum(pl.attacker));
        for ps in &pl.psprites {
            p.v(ps.state.map(|s| s as i32).unwrap_or(-1));
            p.v(ps.tics);
            p.v(ps.sx);
            p.v(ps.sy);
        }
    }

    let mut m = Fnv::new(dump);
    m.v(ids.len() as i32);
    for &id in &ids {
        let o = &w.mobjs[id];
        m.v(o.typ as i32);
        m.v(o.x);
        m.v(o.y);
        m.v(o.z);
        m.v(o.angle as i32);
        m.v(o.momx);
        m.v(o.momy);
        m.v(o.momz);
        m.v(o.floorz);
        m.v(o.ceilingz);
        m.v(o.radius);
        m.v(o.height);
        m.v(o.health);
        m.v(o.state as i32);
        m.v(o.tics);
        m.v(o.sprite);
        m.v(o.frame);
        m.v(o.flags as i32);
        m.v(o.movedir);
        m.v(o.movecount);
        m.v(o.reactiontime);
        m.v(o.threshold);
        m.v(o.lastlook);
        m.v(onum(o.target));
        m.v(onum(o.tracer));
        m.v(o.player.map(|p| p as i32).unwrap_or(-1));
    }

    let mut s = Fnv::new(dump);
    for sec in &w.level.sectors {
        s.v(sec.floorheight);
        s.v(sec.ceilingheight);
        s.v(sec.lightlevel);
        s.v(sec.special);
        s.v(sec.tag);
        s.v(sec.floorpic);
        s.v(sec.ceilingpic);
        s.b(sec.specialdata.is_some());
        s.v(sec.soundtraversed);
        s.v(onum(sec.soundtarget));
    }

    let mut l = Fnv::new(dump);
    for li in &w.level.lines {
        l.v(li.special);
        l.v(li.flags & !256);
    }
    for sd in &w.level.sides {
        l.v(sd.textureoffset);
        l.v(sd.rowoffset);
        l.v(sd.toptexture);
        l.v(sd.bottomtexture);
        l.v(sd.midtexture);
    }

    let mut t = Fnv::new(dump);
    for th in &w.thinkers {
        match th {
            Thinker::Door(d) => {
                t.v(1);
                for x in [d.typ, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                    t.v(x);
                }
            }
            Thinker::Floor(f) => {
                t.v(2);
                for x in [f.typ, f.crush, f.sector as i32, f.direction, f.newspecial, f.texture, f.floordestheight, f.speed] {
                    t.v(x);
                }
            }
            Thinker::Ceiling(c) => {
                t.v(3);
                for x in [c.typ, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] {
                    t.v(x);
                }
            }
            Thinker::Plat(pl) => {
                t.v(4);
                for x in [pl.sector as i32, pl.speed, pl.low, pl.high, pl.wait, pl.count, pl.status, pl.oldstatus, pl.crush, pl.tag, pl.typ] {
                    t.v(x);
                }
            }
            Thinker::Flash(f) => {
                t.v(5);
                for x in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] {
                    t.v(x);
                }
            }
            Thinker::Strobe(f) => {
                t.v(6);
                for x in [f.sector as i32, f.count, f.minlight, f.maxlight, f.darktime, f.brighttime] {
                    t.v(x);
                }
            }
            Thinker::Glow(g) => {
                t.v(7);
                for x in [g.sector as i32, g.minlight, g.maxlight, g.direction] {
                    t.v(x);
                }
            }
            Thinker::Fire(f) => {
                t.v(8);
                for x in [f.sector as i32, f.count, f.maxlight, f.minlight] {
                    t.v(x);
                }
            }
            _ => {}
        }
    }
    t.v(w.numspechit);
    (vec![("R", r), ("P", p), ("M", m), ("S", s), ("L", l), ("T", t)], num)
}

/// The line of TEST-INTERFACE §4 (and optionally the JSON dump).
pub fn state_line(w: &World, gametic: i32, dump: bool) -> StateHash {
    let (secs, num) = sections(w, dump);
    let mut all = Fnv::new(false);
    all.v(w.leveltime);
    all.v(gametic);
    let (ep, map) = (w.opts.episode, w.opts.map);
    all.v(ep);
    all.v(map);
    for (_, f) in &secs {
        all.v(f.h as i32);
    }
    let line = format!(
        "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}",
        gametic,
        ep,
        map,
        w.leveltime,
        w.rng.prndindex,
        secs[1].1.h,
        secs[2].1.h,
        secs[3].1.h,
        secs[4].1.h,
        secs[5].1.h,
        all.h
    );
    let json = if dump {
        let mut s = String::from("{");
        s += &format!("\"gametic\":{},\"leveltime\":{},\"episode\":{},\"map\":{}", gametic, w.leveltime, ep, map);
        for (name, f) in &secs {
            let vals: Vec<String> = f.dump.as_ref().unwrap().iter().map(|v| v.to_string()).collect();
            s += &format!(",\"{}\":[{}]", name, vals.join(","));
        }
        // variant values (layout is free): per player possession time, host number, possessdown
        let mut v = Vec::new();
        for p in &w.players {
            v.push(p.possess_time.to_string());
            v.push(p.host.map(|h| num[h]).unwrap_or(-1).to_string());
            v.push((p.possessdown as i32).to_string());
            v.push(format!("{:?}", p.message.clone().unwrap_or_default()));
        }
        s += &format!(",\"V\":[{}]", v.join(","));
        s += "}";
        Some(s)
    } else {
        None
    };
    StateHash { line, json }
}
