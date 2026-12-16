//! Saved games (chapter 12 §4 to §6, with §8 of the variant).
use super::map::i32le;
use super::spec::*;
use super::*;

#[derive(Clone, Default)]
pub struct SaveState {
    pub dir: std::path::PathBuf,
    pub slot: i32,
    pub desc: String,
    pub load_slot: i32,
}

struct W(Vec<u8>);
impl W {
    fn i(&mut self, v: i32) {
        self.0.extend(v.to_le_bytes());
    }
    fn h(&mut self, v: i32) {
        self.0.extend((v as i16).to_le_bytes());
    }
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn all(&mut self, v: &[i32]) {
        v.iter().for_each(|&x| self.i(x));
    }
    fn zeros(&mut self, n: usize) {
        self.0.resize(self.0.len() + n, 0);
    }
    fn align(&mut self) {
        self.zeros((4 - self.0.len() % 4) % 4);
    }
}

struct R<'a>(&'a [u8], usize);
impl R<'_> {
    fn check(&self, n: usize) {
        if self.1 + n > self.0.len() {
            fatal("Bad savegame");
        }
    }
    fn i(&mut self) -> i32 {
        self.check(4);
        self.1 += 4;
        i32le(self.0, self.1 - 4)
    }
    fn h(&mut self) -> i16 {
        self.check(2);
        self.1 += 2;
        i16::from_le_bytes([self.0[self.1 - 2], self.0[self.1 - 1]])
    }
    fn b(&mut self) -> u8 {
        self.check(1);
        self.1 += 1;
        self.0[self.1 - 1]
    }
    fn skip(&mut self, n: usize) {
        self.check(n);
        self.1 += n;
    }
    fn align(&mut self) {
        self.1 = self.1.next_multiple_of(4);
    }
}

const MARK: i32 = 0x544E4150; // "PANT"

impl Game {
    pub fn save_path(&self, slot: i32) -> std::path::PathBuf {
        self.save.dir.join(format!("doomsav{slot}.dsg"))
    }

    pub fn do_save_game(&mut self) {
        let mut w = W(vec![]);
        let mut d = self.save.desc.clone().into_bytes();
        d.resize(24, 0);
        w.0.extend(&d);
        w.0.extend(b"version 109\0\0\0\0\0");
        w.b(self.skill as u8);
        w.b(self.episode as u8);
        w.b(self.map as u8);
        self.playeringame.iter().for_each(|&p| w.b(p as u8));
        w.0.extend(&self.leveltime.to_be_bytes()[1..]);
        for n in 0..4 {
            if self.playeringame[n] {
                w.align();
                self.save_player(&mut w, n);
            }
        }
        for s in &self.sectors[..self.numsectors] {
            for v in [s.floor >> 16, s.ceil >> 16, s.floorpic, s.ceilpic, s.light as i32, s.special as i32, s.tag as i32] {
                w.h(v);
            }
        }
        for l in &self.lines {
            for v in [l.flags, l.special, l.tag] {
                w.h(v as i32);
            }
            for sd in l.side {
                if sd != NONE {
                    let s = &self.sides[sd];
                    for v in [s.xoff >> 16, s.yoff >> 16, s.top, s.bottom, s.mid] {
                        w.h(v);
                    }
                }
            }
        }
        for t in &self.thinkers {
            let Thinker::Mobj(m) = *t else { continue };
            let o = &self.mo[m];
            if o.removed {
                continue;
            }
            w.b(1);
            w.align();
            w.zeros(12);
            w.all(&[o.x, o.y, o.z]);
            w.zeros(8);
            w.all(&[o.angle as i32, o.sprite, o.frame]);
            w.zeros(20);
            w.all(&[o.radius, o.height, o.momx, o.momy, o.momz, 0, o.ty as i32, 0, o.tics, o.state as i32, o.flags as i32]);
            w.all(&[o.health, o.movedir, o.movecount, 0, o.reactiontime, o.threshold, o.player + 1, o.lastlook]);
            o.spawn.iter().for_each(|&v| w.h(v as i32));
            w.i(0);
        }
        w.b(0);
        for t in &self.thinkers {
            let Thinker::Mover(m) = *t else { continue };
            if !self.movers[m].removed {
                save_mover(&mut w, &self.movers[m].m);
            }
        }
        w.b(7);
        // the variant: numbers and squares
        w.align();
        let p = &self.paint;
        w.all(&[MARK, p.col0, p.row0, p.cols, p.rows, p.countdown, p.has_monsters as i32, p.has_icon as i32]);
        for q in &self.players {
            w.all(&[q.storm, q.points, q.diving as i32, q.protect, q.covered, q.giveup, q.usehold]);
        }
        w.0.extend(&p.sq);
        w.b(0x1D);
        self.save.desc.clear();
        let path = self.save_path(self.save.slot);
        let _ = std::fs::create_dir_all(&self.save.dir);
        if let Err(e) = std::fs::write(&path, &w.0) {
            eprintln!("Cannot write {}: {e}", path.display());
            return;
        }
        let t = self.text("game saved");
        self.players[self.consoleplayer].message = Some(t);
    }

    fn save_player(&self, w: &mut W, n: usize) {
        let p = &self.players[n];
        w.all(&[0, p.life as i32]);
        w.b(p.cmd.forward as u8);
        w.b(p.cmd.side as u8);
        w.h(p.cmd.turn as i32);
        w.h(0);
        w.b(p.cmd.chat);
        w.b(p.cmd.buttons);
        w.all(&[p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype]);
        w.all(&p.powers);
        p.cards.iter().for_each(|&c| w.i(c as i32));
        w.i(p.backpack as i32);
        w.all(&p.frags);
        w.all(&[p.ready as i32, p.pending as i32]);
        p.owned.iter().for_each(|&c| w.i(c as i32));
        w.all(&p.ammo);
        w.all(&p.maxammo);
        w.all(&[p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.kills, p.items, p.secrets, 0, p.damagecount, p.bonuscount, 0]);
        w.all(&[p.extralight, p.fixedcolormap, n as i32]);
        for s in &p.psp {
            w.all(&[s.state.max(0), s.tics, s.sx, s.sy]);
        }
        w.i(p.didsecret as i32);
    }

    pub fn do_load_game(&mut self) {
        let path = self.save_path(self.save.load_slot);
        let data = std::fs::read(&path).unwrap_or_else(|e| fatal(&format!("Couldn't read file {}: {e}", path.display())));
        if data.len() < 50 || &data[24..36] != b"version 109\0" {
            return;
        }
        let mut r = R(&data, 40);
        self.skill = r.b() as i32;
        let (ep, map) = (r.b() as i32, r.b() as i32);
        for i in 0..4 {
            self.playeringame[i] = r.b() != 0;
        }
        self.init_new(self.skill, ep, map);
        self.leveltime = (r.b() as i32) << 16 | (r.b() as i32) << 8 | r.b() as i32;
        for n in 0..4 {
            if self.playeringame[n] {
                r.align();
                self.load_player(&mut r, n);
            }
        }
        for s in 0..self.numsectors {
            let s = &mut self.sectors[s];
            s.floor = (r.h() as i32) << 16;
            s.ceil = (r.h() as i32) << 16;
            s.floorpic = r.h() as i32;
            s.ceilpic = r.h() as i32;
            s.light = r.h();
            s.special = r.h();
            s.tag = r.h();
            s.mover = NONE;
            s.soundtarget = NONE;
            s.soundtraversed = 0;
        }
        for l in 0..self.lines.len() {
            let l = &mut self.lines[l];
            l.flags = r.h();
            l.special = r.h();
            l.tag = r.h();
            for sd in l.side {
                if sd != NONE {
                    let s = &mut self.sides[sd];
                    s.xoff = (r.h() as i32) << 16;
                    s.yoff = (r.h() as i32) << 16;
                    s.top = r.h() as i32;
                    s.bottom = r.h() as i32;
                    s.mid = r.h() as i32;
                }
            }
        }
        for i in 0..self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(m) if !self.mo[m].removed => self.remove_mobj(m),
                _ => {}
            }
        }
        self.thinkers.clear();
        self.mo.clear();
        self.movers.clear();
        self.bodyque.clear();
        self.braintargets.clear();
        self.activeceilings = [NONE; 30];
        self.activeplats = [NONE; 30];
        self.tm.thing = NONE;
        loop {
            match r.b() {
                0 => break,
                1 => {
                    r.align();
                    self.load_mobj(&mut r);
                }
                x => fatal(&format!("Unknown tclass {x} in savegame")),
            }
        }
        loop {
            let kind = r.b();
            if kind == 7 {
                break;
            }
            if kind > 7 {
                fatal(&format!("P_UnarchiveSpecials:Unknown tclass {kind} in savegame"));
            }
            r.align();
            self.load_mover(&mut r, kind);
        }
        if r.1 + 1 < data.len() {
            r.align();
            if r.i() == MARK {
                let dims = [r.i(), r.i(), r.i(), r.i()];
                let p = &mut self.paint;
                p.countdown = r.i();
                p.has_monsters = r.i() != 0;
                p.has_icon = r.i() != 0;
                for q in self.players.iter_mut() {
                    q.storm = r.i();
                    q.points = r.i();
                    q.diving = r.i() != 0;
                    q.protect = r.i();
                    q.covered = r.i();
                    q.giveup = r.i();
                    q.usehold = r.i();
                }
                if dims != [p.col0, p.row0, p.cols, p.rows] {
                    fatal("Bad savegame");
                }
                r.check(p.sq.len());
                let n = p.sq.len();
                p.sq.copy_from_slice(&data[r.1..r.1 + n]);
                r.skip(n);
                p.n_yours = p.sq.iter().filter(|&&c| c == 1).count() as i32;
                p.n_theirs = p.sq.iter().filter(|&&c| c == 2).count() as i32;
                p.serial += 1;
            }
        }
        if r.b() != 0x1D {
            fatal("Bad savegame");
        }
    }

    fn load_player(&mut self, r: &mut R, n: usize) {
        let p = &mut self.players[n];
        r.skip(4);
        p.life = [Life::Alive, Life::Dead, Life::Reborn][r.i().clamp(0, 2) as usize];
        p.cmd.forward = r.b() as i8;
        p.cmd.side = r.b() as i8;
        p.cmd.turn = r.h();
        r.skip(2);
        p.cmd.chat = r.b();
        p.cmd.buttons = r.b();
        p.viewz = r.i();
        p.viewheight = r.i();
        p.deltaviewheight = r.i();
        p.bob = r.i();
        p.health = r.i();
        p.armorpoints = r.i();
        p.armortype = r.i();
        p.powers.iter_mut().for_each(|v| *v = r.i());
        p.cards.iter_mut().for_each(|v| *v = r.i() != 0);
        p.backpack = r.i() != 0;
        p.frags.iter_mut().for_each(|v| *v = r.i());
        p.ready = r.i().clamp(0, 8) as usize;
        p.pending = r.i().clamp(0, 10) as usize;
        p.owned.iter_mut().for_each(|v| *v = r.i() != 0);
        p.ammo.iter_mut().for_each(|v| *v = r.i());
        p.maxammo.iter_mut().for_each(|v| *v = r.i());
        p.attackdown = r.i() != 0;
        p.usedown = r.i() != 0;
        p.cheats = r.i();
        p.refire = r.i();
        p.kills = r.i();
        p.items = r.i();
        p.secrets = r.i();
        r.skip(4);
        p.damagecount = r.i();
        p.bonuscount = r.i();
        r.skip(4);
        p.extralight = r.i();
        p.fixedcolormap = r.i();
        r.skip(4);
        for s in &mut p.psp {
            let st = r.i();
            *s = Psp { state: if st == 0 { -1 } else { st }, tics: r.i(), sx: r.i(), sy: r.i() };
        }
        p.didsecret = r.i() != 0;
        p.mo = NONE;
        p.attacker = NONE;
        p.message = None;
    }

    fn load_mobj(&mut self, r: &mut R) {
        let mut o = Mobj { target: NONE, tracer: NONE, snext: NONE, sprev: NONE, bnext: NONE, bprev: NONE, ..Default::default() };
        r.skip(12);
        o.x = r.i();
        o.y = r.i();
        o.z = r.i();
        r.skip(8);
        o.angle = r.i() as u32;
        o.sprite = r.i();
        o.frame = r.i();
        r.skip(20);
        o.radius = r.i();
        o.height = r.i();
        o.momx = r.i();
        o.momy = r.i();
        o.momz = r.i();
        r.skip(4);
        o.ty = r.i() as usize;
        r.skip(4);
        o.tics = r.i();
        o.state = r.i() as usize;
        o.flags = r.i() as u32;
        o.health = r.i();
        o.movedir = r.i();
        o.movecount = r.i();
        r.skip(4);
        o.reactiontime = r.i();
        o.threshold = r.i();
        o.player = r.i() - 1;
        o.lastlook = r.i();
        o.spawn.iter_mut().for_each(|v| *v = r.h());
        r.skip(4);
        if o.ty >= self.info.len() || o.state >= self.pat.states.len() || o.player > 3 {
            fatal("Bad savegame");
        }
        let m = self.mo.len();
        let pl = o.player;
        self.mo.push(o);
        self.set_thing_position(m);
        let s = self.mo[m].sector;
        self.mo[m].floorz = self.sectors[s].floor;
        self.mo[m].ceilingz = self.sectors[s].ceil;
        self.thinkers.push(Thinker::Mobj(m));
        if pl >= 0 {
            self.players[pl as usize].mo = m;
        }
    }

    fn load_mover(&mut self, r: &mut R, kind: u8) {
        r.skip(8);
        let running = r.i() != 0;
        let sec = |v: i32| {
            if v < 0 || v as usize >= self.numsectors {
                fatal("Bad savegame");
            }
            v as usize
        };
        let m = match kind {
            0 => {
                let (ty, s) = (r.i(), sec(r.i()));
                Mover::Ceiling(Ceiling { ty, sector: s, bottom: r.i(), top: r.i(), speed: r.i(), crush: r.i(), direction: r.i(), tag: r.i(), olddirection: r.i() })
            }
            1 => {
                let (ty, s) = (r.i(), sec(r.i()));
                Mover::Door(Door { ty, sector: s, top: r.i(), speed: r.i(), direction: r.i(), wait: r.i(), count: r.i() })
            }
            2 => {
                let (ty, crush, s) = (r.i(), r.i(), sec(r.i()));
                Mover::Floor(Floor { ty, crush, sector: s, direction: r.i(), newspecial: r.i(), newflat: r.h() as i32, dest: r.i(), speed: r.i() })
            }
            3 => {
                let s = sec(r.i());
                Mover::Plat(Plat {
                    sector: s, speed: r.i(), low: r.i(), high: r.i(), wait: r.i(), count: r.i(), status: r.i(), oldstatus: r.i(), crush: r.i(),
                    tag: r.i(), ty: r.i(),
                })
            }
            4 => {
                let s = sec(r.i());
                Mover::Flash(Flash { sector: s, count: r.i(), max: r.i(), min: r.i(), maxtime: r.i(), mintime: r.i() })
            }
            5 => {
                let s = sec(r.i());
                Mover::Strobe(Strobe { sector: s, count: r.i(), min: r.i(), max: r.i(), darktime: r.i(), brighttime: r.i() })
            }
            _ => {
                let s = sec(r.i());
                Mover::Glow(Glow { sector: s, min: r.i(), max: r.i(), direction: r.i() })
            }
        };
        let _ = running; // a paused ceiling has direction 0 anyway
        let i = self.movers.len();
        let at = match &m {
            Mover::Ceiling(c) => c.sector,
            Mover::Door(d) => d.sector,
            Mover::Floor(f) => f.sector,
            Mover::Plat(p) => p.sector,
            _ => NONE,
        };
        self.movers.push(MoverSlot { m, removed: false });
        self.thinkers.push(Thinker::Mover(i));
        if at != NONE {
            self.sectors[at].mover = i;
        }
        match kind {
            0 => self.list_ceiling(i),
            3 => self.list_plat(i),
            _ => {}
        }
    }
}

fn save_mover(w: &mut W, m: &Mover) {
    let mut head = |k: u8, run: bool| {
        w.b(k);
        w.align();
        w.zeros(8);
        w.i(run as i32);
    };
    match m {
        Mover::Ceiling(c) => {
            head(0, c.direction != 0);
            w.all(&[c.ty, c.sector as i32, c.bottom, c.top, c.speed, c.crush, c.direction, c.tag, c.olddirection]);
        }
        Mover::Door(d) => {
            head(1, true);
            w.all(&[d.ty, d.sector as i32, d.top, d.speed, d.direction, d.wait, d.count]);
        }
        Mover::Floor(f) => {
            head(2, true);
            w.all(&[f.ty, f.crush, f.sector as i32, f.direction, f.newspecial]);
            w.h(f.newflat);
            w.all(&[f.dest, f.speed]);
        }
        Mover::Plat(p) => {
            if p.status == 3 {
                return;
            }
            head(3, true);
            w.all(&[p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.ty]);
        }
        Mover::Flash(f) => {
            head(4, true);
            w.all(&[f.sector as i32, f.count, f.max, f.min, f.maxtime, f.mintime]);
        }
        Mover::Strobe(f) => {
            head(5, true);
            w.all(&[f.sector as i32, f.count, f.min, f.max, f.darktime, f.brighttime]);
        }
        Mover::Glow(g) => {
            head(6, true);
            w.all(&[g.sector as i32, g.min, g.max, g.direction]);
        }
        Mover::Fire(_) => {}
    }
}
