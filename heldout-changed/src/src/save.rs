//! Saved games (chapter 12 §4 to §6)
use crate::fatal;
use crate::game::*;

#[derive(Default)]
struct Wr(Vec<u8>);
impl Wr {
    fn i(&mut self, v: i32) {
        self.0.extend(v.to_le_bytes());
    }
    fn s(&mut self, v: i32) {
        self.0.extend((v as i16).to_le_bytes());
    }
    fn zero(&mut self, n: usize) {
        self.0.resize(self.0.len() + n, 0);
    }
    fn pad(&mut self) {
        while self.0.len() & 3 != 0 {
            self.0.push(0);
        }
    }
}
struct Rd(Vec<u8>, usize);
impl Rd {
    fn b(&mut self) -> u8 {
        self.1 += 1;
        *self.0.get(self.1 - 1).unwrap_or_else(|| fatal("Bad savegame"))
    }
    fn s(&mut self) -> i32 {
        i16::from_le_bytes([self.b(), self.b()]) as i32
    }
    fn i(&mut self) -> i32 {
        i32::from_le_bytes([self.b(), self.b(), self.b(), self.b()])
    }
    fn pad(&mut self) {
        self.1 = (self.1 + 3) & !3;
    }
}

impl Game {
    pub fn save_name(&self, slot: i32) -> String {
        if self.opt.savedir.is_empty() {
            format!("doomsav{slot}.dsg")
        } else {
            format!("{}/doomsav{slot}.dsg", self.opt.savedir)
        }
    }
    pub fn do_save_game(&mut self, slot: i32, desc: &str) {
        let mut w = Wr::default();
        let mut d = desc.as_bytes().to_vec();
        d.resize(24, 0);
        w.0.extend(d);
        let mut v = b"version 109".to_vec();
        v.resize(16, 0);
        w.0.extend(v);
        w.0.extend([self.skill as u8, self.episode as u8, self.map as u8]);
        w.0.extend(self.playeringame.map(|p| p as u8));
        w.0.extend([(self.leveltime >> 16) as u8, (self.leveltime >> 8) as u8, self.leveltime as u8]);
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i(0);
            w.i(p.life as i32);
            w.0.extend([p.cmd.forward as u8, p.cmd.side as u8]);
            w.s(p.cmd.turn as i32);
            w.s(p.cmd.consistancy as i32);
            w.0.extend([p.cmd.chat, p.cmd.buttons]);
            for v in [p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armor, p.armortype] {
                w.i(v);
            }
            p.powers.iter().for_each(|&v| w.i(v));
            p.cards.iter().for_each(|&v| w.i(v as i32));
            w.i(p.backpack as i32);
            p.frags.iter().for_each(|&v| w.i(v));
            w.i(p.ready);
            w.i(p.pending);
            p.owned.iter().for_each(|&v| w.i(v as i32));
            p.ammo.iter().for_each(|&v| w.i(v));
            p.maxammo.iter().for_each(|&v| w.i(v));
            for v in [p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.kills, p.items, p.secrets, 0] {
                w.i(v);
            }
            for v in [p.damagecount, p.bonuscount, 0, p.extralight, p.fixedcolormap, p.colormap] {
                w.i(v);
            }
            for s in &p.psp {
                for v in [s.state, s.tics, s.sx, s.sy] {
                    w.i(v);
                }
            }
            w.i(p.didsecret as i32);
        }
        for s in &self.l.sectors[..self.l.numsectors] {
            for v in [s.floor >> 16, s.ceil >> 16, s.floorpic, s.ceilpic, s.light, s.special, s.tag] {
                w.s(v);
            }
        }
        for l in &self.l.lines {
            for v in [l.flags, l.special, l.tag] {
                w.s(v);
            }
            for s in l.sides.iter().filter(|&&s| s != -1) {
                let s = &self.l.sides[*s as u16 as usize];
                for v in [s.xoff >> 16, s.yoff >> 16, s.top, s.bottom, s.mid] {
                    w.s(v);
                }
            }
        }
        for t in &self.thinkers {
            let Thinker::Obj(m) = *t else { continue };
            let m = &self.mobjs[m];
            if m.removed {
                continue;
            }
            w.0.push(1);
            w.pad();
            w.zero(12);
            [m.x, m.y, m.z].iter().for_each(|&v| w.i(v));
            w.zero(8);
            [m.angle as i32, m.sprite, m.frame].iter().for_each(|&v| w.i(v));
            w.zero(20);
            [m.radius, m.height, m.momx, m.momy, m.momz, 0, m.typ, 0, m.tics, m.state, m.flags, m.health, m.movedir, m.movecount, 0]
                .iter()
                .for_each(|&v| w.i(v));
            [m.reaction, m.threshold, m.player + 1, m.lastlook].iter().for_each(|&v| w.i(v));
            let s = &m.spawnpoint;
            [s.x, s.y, s.angle, s.typ, s.options].iter().for_each(|&v| w.s(v as i32));
            w.zero(4);
        }
        w.0.push(0);
        for t in &self.thinkers {
            let Thinker::Mov(k) = *t else { continue };
            let m = &self.movers[k];
            let kind = match m.kind {
                _ if !m.alive => continue,
                MK::Ceiling => 0,
                MK::Door => 1,
                MK::Floor => 2,
                MK::Plat if m.paused => continue,
                MK::Plat => 3,
                MK::Flash => 4,
                MK::Strobe => 5,
                MK::Glow => 6,
                _ => continue,
            };
            w.0.push(kind);
            w.pad();
            w.zero(8);
            w.i(!m.paused as i32);
            let s = m.sector as i32;
            match m.kind {
                MK::Ceiling => [m.typ, s, m.low, m.high, m.speed, m.crush, m.dir, m.tag, m.olddir].iter().for_each(|&v| w.i(v)),
                MK::Door => [m.typ, s, m.high, m.speed, m.dir, m.wait, m.count].iter().for_each(|&v| w.i(v)),
                MK::Floor => {
                    [m.typ, m.crush, s, m.dir, m.newspecial].iter().for_each(|&v| w.i(v));
                    w.s(m.texture);
                    w.i(m.dest);
                    w.i(m.speed);
                }
                MK::Plat => {
                    [s, m.speed, m.low, m.high, m.wait, m.count, m.status, m.oldstatus, m.crush, m.tag, m.typ].iter().for_each(|&v| w.i(v))
                }
                MK::Flash => [s, m.count, m.bright, m.dark, m.maxtime, m.mintime].iter().for_each(|&v| w.i(v)),
                MK::Strobe => [s, m.count, m.dark, m.bright, m.mintime, m.maxtime].iter().for_each(|&v| w.i(v)),
                _ => [s, m.dark, m.bright, m.dir].iter().for_each(|&v| w.i(v)),
            }
        }
        w.0.push(7);
        w.0.push(0x1d);
        if w.0.len() > 0x2c000 {
            fatal("Savegame buffer overrun");
        }
        let _ = std::fs::write(self.save_name(slot), &w.0);
        let t = self.d.text("game saved");
        let c = self.consoleplayer;
        self.players[c].message = Some(t);
    }

    pub fn do_load_game(&mut self, file: &str) {
        let Ok(b) = std::fs::read(file) else { fatal(&format!("Couldn't read file {file}")) };
        let mut r = Rd(b, 24);
        let ver: Vec<u8> = (0..16).map(|_| r.b()).collect();
        if ver[..12] != *b"version 109\0" {
            return;
        }
        self.skill = r.b() as i8 as i32;
        let (e, m) = (r.b() as i32, r.b() as i32);
        for i in 0..4 {
            self.playeringame[i] = r.b() != 0;
        }
        self.init_new(self.skill, e, m);
        self.leveltime = (r.b() as i32) << 16 | (r.b() as i32) << 8 | r.b() as i32;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let p = &mut self.players[i];
            r.i();
            p.life = match r.i() {
                0 => Life::Live,
                1 => Life::Dead,
                _ => Life::Reborn,
            };
            p.cmd.forward = r.b() as i8;
            p.cmd.side = r.b() as i8;
            p.cmd.turn = r.s() as i16;
            p.cmd.consistancy = r.s() as u8;
            p.cmd.chat = r.b();
            p.cmd.buttons = r.b();
            for v in [&mut p.viewz, &mut p.viewheight, &mut p.deltaviewheight, &mut p.bob, &mut p.health, &mut p.armor, &mut p.armortype] {
                *v = r.i();
            }
            p.powers.iter_mut().for_each(|v| *v = r.i());
            p.cards.iter_mut().for_each(|v| *v = r.i() != 0);
            p.backpack = r.i() != 0;
            p.frags.iter_mut().for_each(|v| *v = r.i());
            p.ready = r.i();
            p.pending = r.i();
            p.owned.iter_mut().for_each(|v| *v = r.i() != 0);
            p.ammo.iter_mut().for_each(|v| *v = r.i());
            p.maxammo.iter_mut().for_each(|v| *v = r.i());
            p.attackdown = r.i() != 0;
            p.usedown = r.i() != 0;
            for v in [&mut p.cheats, &mut p.refire, &mut p.kills, &mut p.items, &mut p.secrets] {
                *v = r.i();
            }
            r.i();
            p.damagecount = r.i();
            p.bonuscount = r.i();
            r.i();
            p.extralight = r.i();
            p.fixedcolormap = r.i();
            p.colormap = r.i();
            for s in p.psp.iter_mut() {
                *s = Psp { state: r.i(), tics: r.i(), sx: r.i(), sy: r.i() };
            }
            p.didsecret = r.i() != 0;
            p.mo = NONE;
            p.attacker = NONE;
            p.message = None;
        }
        let ns = self.l.numsectors;
        for s in self.l.sectors[..ns].iter_mut() {
            s.floor = r.s() << 16;
            s.ceil = r.s() << 16;
            s.floorpic = r.s();
            s.ceilpic = r.s();
            s.light = r.s();
            s.special = r.s();
            s.tag = r.s();
            s.mover = NONE;
            s.soundtarget = NONE;
        }
        for i in 0..self.l.lines.len() {
            let l = &mut self.l.lines[i];
            l.flags = r.s();
            l.special = r.s();
            l.tag = r.s();
            for s in l.sides.into_iter().filter(|&s| s != -1) {
                let s = &mut self.l.sides[s as u16 as usize];
                s.xoff = r.s() << 16;
                s.yoff = r.s() << 16;
                s.top = r.s();
                s.bottom = r.s();
                s.mid = r.s();
            }
        }
        let all: Vec<usize> = self.objects().collect();
        for m in all {
            self.remove_mobj(m);
        }
        self.thinkers.clear();
        self.movers.clear();
        loop {
            match r.b() {
                0 => break,
                1 => {}
                _ => fatal("Unknown tclass in savegame"),
            }
            r.pad();
            r.1 += 12;
            let (x, y, z) = (r.i(), r.i(), r.i());
            r.1 += 8;
            let (angle, sprite, frame) = (r.i() as u32, r.i(), r.i());
            r.1 += 20;
            let (radius, height, momx, momy, momz) = (r.i(), r.i(), r.i(), r.i(), r.i());
            r.i();
            let typ = r.i();
            r.i();
            let (tics, state, flags, health, movedir, movecount) = (r.i(), r.i(), r.i(), r.i(), r.i(), r.i());
            r.i();
            let (reaction, threshold, player, lastlook) = (r.i(), r.i(), r.i() - 1, r.i());
            let sp = MapThing { x: r.s() as i16, y: r.s() as i16, angle: r.s() as i16, typ: r.s() as i16, options: r.s() as i16 };
            r.i();
            let m = self.mobjs.len();
            self.mobjs.push(Mobj {
                removed: false,
                typ,
                x,
                y,
                z,
                angle,
                momx,
                momy,
                momz,
                floorz: 0,
                ceilingz: 0,
                radius,
                height,
                health,
                state,
                tics,
                sprite,
                frame,
                flags,
                movedir,
                movecount,
                reaction,
                threshold,
                lastlook,
                target: NONE,
                tracer: NONE,
                player,
                spawnpoint: sp,
                snext: NONE,
                sprev: NONE,
                bnext: NONE,
                bprev: NONE,
                subsector: 0,
                sector: 0,
            });
            self.set_position(m);
            let s = self.mobjs[m].sector;
            self.mobjs[m].floorz = self.l.sectors[s].floor;
            self.mobjs[m].ceilingz = self.l.sectors[s].ceil;
            self.thinkers.push(Thinker::Obj(m));
            if player >= 0 {
                self.players[player as usize].mo = m as i32;
            }
        }
        loop {
            let k = r.b();
            if k == 7 {
                break;
            }
            if k > 6 {
                fatal("Unknown mover in savegame");
            }
            r.pad();
            r.1 += 8;
            let run = r.i() != 0;
            let mut m = Mover { alive: true, ..Default::default() };
            let mut g = |v: &mut i32| *v = r.i();
            let mut s = 0;
            match k {
                0 => {
                    m.kind = MK::Ceiling;
                    for v in [&mut m.typ, &mut s, &mut m.low, &mut m.high, &mut m.speed, &mut m.crush, &mut m.dir, &mut m.tag, &mut m.olddir] {
                        g(v)
                    }
                    m.paused = !run;
                }
                1 => {
                    m.kind = MK::Door;
                    for v in [&mut m.typ, &mut s, &mut m.high, &mut m.speed, &mut m.dir, &mut m.wait, &mut m.count] {
                        g(v)
                    }
                }
                2 => {
                    m.kind = MK::Floor;
                    for v in [&mut m.typ, &mut m.crush, &mut s, &mut m.dir, &mut m.newspecial] {
                        g(v)
                    }
                    m.texture = r.s();
                    m.dest = r.i();
                    m.speed = r.i();
                }
                3 => {
                    m.kind = MK::Plat;
                    for v in [
                        &mut s,
                        &mut m.speed,
                        &mut m.low,
                        &mut m.high,
                        &mut m.wait,
                        &mut m.count,
                        &mut m.status,
                        &mut m.oldstatus,
                        &mut m.crush,
                        &mut m.tag,
                        &mut m.typ,
                    ] {
                        g(v)
                    }
                    m.paused = !run;
                }
                4 => {
                    m.kind = MK::Flash;
                    for v in [&mut s, &mut m.count, &mut m.bright, &mut m.dark, &mut m.maxtime, &mut m.mintime] {
                        g(v)
                    }
                }
                5 => {
                    m.kind = MK::Strobe;
                    for v in [&mut s, &mut m.count, &mut m.dark, &mut m.bright, &mut m.mintime, &mut m.maxtime] {
                        g(v)
                    }
                }
                _ => {
                    m.kind = MK::Glow;
                    for v in [&mut s, &mut m.dark, &mut m.bright, &mut m.dir] {
                        g(v)
                    }
                }
            }
            m.sector = s as usize;
            if m.sector >= ns {
                fatal("Bad savegame");
            }
            let i = self.movers.len();
            self.movers.push(m);
            self.thinkers.push(Thinker::Mov(i));
            if k <= 3 {
                self.l.sectors[m.sector].mover = i as i32;
            }
            let list = match k {
                0 => &mut self.activeceilings,
                3 => &mut self.activeplats,
                _ => continue,
            };
            if let Some(f) = list.iter().position(|&c| c == NONE) {
                list[f] = i as i32;
            }
        }
        if r.b() != 0x1d {
            fatal("Bad savegame");
        }
        self.usergame = true;
    }
}
