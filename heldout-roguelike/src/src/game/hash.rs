//! The state checksum of TEST-INTERFACE.md.
use crate::play::world::*;
use crate::level::MobjId;
use std::io::Write;

struct H(u32, Vec<i64>, bool);
impl H {
    fn new(keep: bool) -> H {
        H(0x811C9DC5, Vec::new(), keep)
    }
    fn v(&mut self, x: i32) {
        for b in (x as u32).to_le_bytes() {
            self.0 = (self.0 ^ b as u32).wrapping_mul(0x01000193);
        }
        if self.2 {
            self.1.push(x as i64);
        }
    }
    fn b(&mut self, x: bool) {
        self.v(x as i32)
    }
}

pub struct StateHash {
    pub out: Option<std::io::BufWriter<std::fs::File>>,
    pub path: String,
    pub dump_tic: Option<i32>,
}

impl StateHash {
    pub fn write(&mut self, w: &World, gametic_before: i32) {
        let dump = self.dump_tic == Some(gametic_before);
        let order = w.mobj_order();
        let mut num = vec![-1i32; w.mobjs.len()];
        for (i, &m) in order.iter().enumerate() {
            num[m as usize] = i as i32;
        }
        let n = |o: Option<MobjId>| -> i32 { o.map(|m| num[m as usize]).unwrap_or(-1) };

        let mut r = H::new(dump);
        r.v(w.rng.prndindex as i32);

        let mut p = H::new(dump);
        for i in 0..MAXPLAYERS {
            p.b(w.playeringame[i]);
            if !w.playeringame[i] {
                continue;
            }
            let pl = &w.players[i];
            p.v(pl.playerstate);
            p.v(n(pl.mo));
            match pl.mo {
                Some(m) => {
                    let mo = &w.mobjs[m as usize];
                    for x in [mo.x, mo.y, mo.z, mo.angle as i32, mo.momx, mo.momy, mo.momz] {
                        p.v(x);
                    }
                }
                None => {
                    for _ in 0..7 {
                        p.v(0);
                    }
                }
            }
            for x in [pl.viewz, pl.viewheight, pl.deltaviewheight, pl.bob, pl.health, pl.armorpoints, pl.armortype, pl.readyweapon, pl.pendingweapon] {
                p.v(x);
            }
            for x in [0usize, 1, 2, 3] {
                p.v(pl.ammo[x]);
            }
            for x in [0usize, 1, 2, 3] {
                p.v(pl.maxammo[x]);
            }
            for x in pl.weaponowned {
                p.b(x);
            }
            for x in pl.cards {
                p.b(x);
            }
            for x in pl.powers {
                p.v(x);
            }
            p.b(pl.backpack);
            for x in [pl.killcount, pl.itemcount, pl.secretcount, pl.damagecount, pl.bonuscount, pl.extralight, pl.fixedcolormap, pl.refire] {
                p.v(x);
            }
            p.b(pl.attackdown);
            p.b(pl.usedown);
            p.v(pl.cheats);
            p.v(n(pl.attacker));
            for ps in pl.psprites.iter() {
                p.v(ps.state.unwrap_or(-1));
                p.v(ps.tics);
                p.v(ps.sx);
                p.v(ps.sy);
            }
        }

        let mut m = H::new(dump);
        m.v(order.len() as i32);
        for &id in &order {
            let mo = &w.mobjs[id as usize];
            for x in [
                mo.ty as i32, mo.x, mo.y, mo.z, mo.angle as i32, mo.momx, mo.momy, mo.momz, mo.floorz, mo.ceilingz, mo.radius, mo.height, mo.health, mo.state, mo.tics, mo.sprite,
                mo.frame, mo.flags, mo.movedir, mo.movecount, mo.reactiontime, mo.threshold, mo.lastlook,
            ] {
                m.v(x);
            }
            m.v(n(mo.target));
            m.v(n(mo.tracer));
            m.v(mo.player.map(|x| x as i32).unwrap_or(-1));
        }

        let mut s = H::new(dump);
        for sec in w.level.sectors.iter().take(w.level.numrealsectors) {
            for x in [sec.floorheight, sec.ceilingheight, sec.lightlevel, sec.special, sec.tag, sec.floorpic, sec.ceilingpic] {
                s.v(x);
            }
            s.b(sec.specialdata.is_some());
            s.v(sec.soundtraversed);
            s.v(n(sec.soundtarget));
        }

        let mut l = H::new(dump);
        for li in w.level.lines.iter() {
            l.v(li.special);
            l.v(li.flags & !256);
        }
        for sd in w.level.sides.iter() {
            for x in [sd.textureoffset, sd.rowoffset, sd.toptexture, sd.bottomtexture, sd.midtexture] {
                l.v(x);
            }
        }

        let mut t = H::new(dump);
        for th in w.thinkers.iter() {
            let Thinker::Mover(id) = *th else { continue };
            let mv = &w.movers[id as usize];
            if mv.removed {
                continue;
            }
            match mv.kind {
                MoverKind::Door(d) => {
                    for x in [1, d.ty, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                        t.v(x)
                    }
                }
                MoverKind::Floor(f) => {
                    for x in [2, f.ty, f.crush, f.sector as i32, f.direction, f.newspecial, f.texture, f.floordestheight, f.speed] {
                        t.v(x)
                    }
                }
                MoverKind::Ceiling(c) => {
                    for x in [3, c.ty, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] {
                        t.v(x)
                    }
                }
                MoverKind::Plat(q) => {
                    for x in [4, q.sector as i32, q.speed, q.low, q.high, q.wait, q.count, q.status, q.oldstatus, q.crush, q.tag, q.ty] {
                        t.v(x)
                    }
                }
                MoverKind::Flash(f) => {
                    for x in [5, f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] {
                        t.v(x)
                    }
                }
                MoverKind::Strobe(f) => {
                    for x in [6, f.sector as i32, f.count, f.minlight, f.maxlight, f.darktime, f.brighttime] {
                        t.v(x)
                    }
                }
                MoverKind::Glow(g) => {
                    for x in [7, g.sector as i32, g.minlight, g.maxlight, g.direction] {
                        t.v(x)
                    }
                }
                MoverKind::Fire(f) => {
                    for x in [8, f.sector as i32, f.count, f.maxlight, f.minlight] {
                        t.v(x)
                    }
                }
            }
        }
        t.v(w.numspechit);

        let mut a = H::new(false);
        for x in [w.leveltime, gametic_before, w.gameepisode, w.gamemap] {
            a.v(x);
        }
        for x in [r.0, p.0, m.0, s.0, l.0, t.0] {
            a.v(x as i32);
        }
        if let Some(o) = self.out.as_mut() {
            let _ = writeln!(
                o,
                "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}",
                gametic_before, w.gameepisode, w.gamemap, w.leveltime, w.rng.prndindex, p.0, m.0, s.0, l.0, t.0, a.0
            );
        }
        if dump {
            let f = |h: &H| h.1.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",");
            let json = format!(
                "{{\"gametic\":{},\"R\":[{}],\"P\":[{}],\"M\":[{}],\"S\":[{}],\"L\":[{}],\"T\":[{}]}}\n",
                gametic_before,
                f(&r),
                f(&p),
                f(&m),
                f(&s),
                f(&l),
                f(&t)
            );
            let _ = std::fs::write(format!("{}.{}.json", self.path, gametic_before), json);
        }
    }
}
