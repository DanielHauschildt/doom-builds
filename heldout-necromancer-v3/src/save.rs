//! Savegames in the DOS v1.9 layout (spec 12 §4).
use crate::game::*;
use crate::math::FRACUNIT;

const VERSION: &[u8] = b"version 109";
const SAVEGAMESIZE: usize = 0x2c000;

struct W(Vec<u8>);
impl W {
    fn pad(&mut self) { while self.0.len() & 3 != 0 { self.0.push(0); } }
    fn i(&mut self, v: i32) { self.0.extend(v.to_le_bytes()); }
    fn s(&mut self, v: i32) { self.0.extend((v as i16).to_le_bytes()); }
    fn is(&mut self, v: &[i32]) { for &x in v { self.i(x); } }
}
struct R<'a>(&'a [u8], usize);
impl R<'_> {
    fn pad(&mut self) { self.1 = (self.1 + 3) & !3; }
    fn b(&mut self) -> i32 { self.1 += 1; self.0[self.1 - 1] as i32 }
    fn i(&mut self) -> i32 { self.1 += 4; crate::wad::rd_i32(self.0, self.1 - 4) }
    fn s(&mut self) -> i32 { self.1 += 2; crate::wad::rd_i16(self.0, self.1 - 2) }
    fn skip(&mut self, n: usize) { self.1 += n; }
}

impl Game {
    pub fn do_save_game(&mut self) {
        let mut w = W(vec![0; 40]);
        for (i, b) in self.savedescription.bytes().take(23).enumerate() { w.0[i] = b; }
        w.0[24..24 + VERSION.len()].copy_from_slice(VERSION);
        for v in [self.gameskill, self.gameepisode, self.gamemap] { w.0.push(v as u8); }
        for p in self.playeringame { w.0.push(p as u8); }
        for k in [16, 8, 0] { w.0.push((self.leveltime >> k) as u8); }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let p = &self.players[i];
            w.pad();
            w.is(&[0, p.playerstate]);
            w.0.extend([p.cmd.forward as u8, p.cmd.side as u8]);
            w.s(p.cmd.angleturn as i32);
            w.s(p.cmd.consistancy as i32);
            w.0.extend([p.cmd.chatchar, p.cmd.buttons]);
            w.is(&[p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype]);
            w.is(&p.powers);
            for c in p.cards { w.i(c as i32); }
            w.i(p.backpack as i32);
            w.is(&p.frags);
            w.is(&[p.readyweapon, p.pendingweapon]);
            for c in p.weaponowned { w.i(c as i32); }
            w.is(&p.ammo);
            w.is(&p.maxammo);
            w.is(&[p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.killcount, p.itemcount, p.secretcount, 0, p.damagecount, p.bonuscount, 0]);
            w.is(&[p.extralight, p.fixedcolormap, 0]);
            for s in &p.psprites { w.is(&[s.state, s.tics, s.sx, s.sy]); }
            w.i(p.didsecret as i32);
        }
        for s in &self.sectors { for v in [s.floorheight >> 16, s.ceilingheight >> 16, s.floorpic, s.ceilingpic, s.lightlevel, s.special, s.tag] { w.s(v); } }
        for l in &self.lines {
            for v in [l.flags, l.special, l.tag] { w.s(v); }
            for sd in l.sidenum {
                if sd == NIL { continue; }
                let s = &self.sides[sd];
                for v in [s.textureoffset >> 16, s.rowoffset >> 16, s.top, s.bottom, s.mid] { w.s(v); }
            }
        }
        for t in &self.thinkers {
            let Think::Mobj(id) = *t else { continue };
            let m = &self.mobjs[id];
            if m.removed { continue; }
            w.0.push(1);
            w.pad();
            w.is(&[0, 0, 0, m.x, m.y, m.z, 0, 0, m.angle as i32, m.sprite, m.frame, 0, 0, 0, m.floorz, m.ceilingz, m.radius, m.height]);
            w.is(&[m.momx, m.momy, m.momz, 0, m.ty, 0, m.tics, m.state, m.flags, m.health, m.movedir, m.movecount, 0, m.reactiontime, m.threshold]);
            w.is(&[if m.player == NIL { 0 } else { m.player as i32 + 1 }, m.lastlook]);
            let s = &m.spawnpoint;
            for v in [s.x, s.y, s.angle, s.ty, s.options, 0] { w.s(v as i32); }
            w.i(0);
        }
        w.0.push(0);
        for t in &self.thinkers {
            let Think::Spec(id) = *t else { continue };
            let s = &self.specs[id];
            if s.func == Func::Removed { continue; }
            let run = (s.func == Func::Run) as i32;
            let (class, f): (u8, Vec<i32>) = match &s.k {
                SpecKind::Ceiling(c) => (0, vec![c.ty, c.sector as i32, c.bottom, c.top, c.speed, c.crush, c.direction, c.tag, c.olddirection]),
                SpecKind::Plat(_) if run == 0 => continue, // platforms in stasis are lost, as in the original
                SpecKind::Door(d) => (1, vec![d.ty, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown]),
                SpecKind::Floor(f) => (2, vec![f.ty, f.crush, f.sector as i32, f.direction, f.newspecial, f.texture & 0xffff, f.dest, f.speed]),
                SpecKind::Plat(p) => (3, vec![p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.ty]),
                SpecKind::Flash(l) => (4, vec![l.sector as i32, l.count, l.maxlight, l.minlight, l.t1, l.t2]),
                SpecKind::Strobe(l) => (5, vec![l.sector as i32, l.count, l.minlight, l.maxlight, l.t1, l.t2]),
                SpecKind::Glow(l) => (6, vec![l.sector as i32, l.minlight, l.maxlight, l.t1]),
                SpecKind::Flicker(_) => continue,
            };
            w.0.push(class);
            w.pad();
            w.is(&[0, 0, run]);
            w.is(&f);
        }
        w.0.push(7);
        w.0.push(0x1d);
        if w.0.len() > SAVEGAMESIZE { panic!("Savegame buffer overrun"); }
        let name = format!("doomsav{}.dsg", self.savegameslot);
        let msg = match std::fs::write(&name, &w.0) { Ok(()) => self.s("GGSAVED"), Err(e) => format!("save failed: {}", e) };
        self.gameaction = GA::Nothing;
        self.savedescription.clear();
        self.players[self.consoleplayer].message = Some(msg);
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GA::Nothing;
        let Ok(d) = std::fs::read(&self.savename) else { panic!("Couldn't read file {}", self.savename) };
        if d.len() < 50 || d[24..40].split(|&b| b == 0).next() != Some(VERSION) { return; }
        let mut r = R(&d, 40);
        self.gameskill = r.b();
        self.gameepisode = r.b();
        self.gamemap = r.b();
        for i in 0..4 { self.playeringame[i] = r.b() != 0; }
        self.init_new(self.gameskill, self.gameepisode, self.gamemap);
        self.leveltime = (r.b() << 16) + (r.b() << 8) + r.b();
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            r.pad();
            let mut p = Player::zero();
            r.skip(4);
            p.playerstate = r.i();
            r.skip(8);
            p.viewz = r.i();
            p.viewheight = r.i();
            p.deltaviewheight = r.i();
            p.bob = r.i();
            p.health = r.i();
            p.armorpoints = r.i();
            p.armortype = r.i();
            p.powers = std::array::from_fn(|_| r.i());
            p.cards = std::array::from_fn(|_| r.i() != 0);
            p.backpack = r.i() != 0;
            p.frags = std::array::from_fn(|_| r.i());
            p.readyweapon = r.i();
            p.pendingweapon = r.i();
            p.weaponowned = std::array::from_fn(|_| r.i() != 0);
            p.ammo = std::array::from_fn(|_| r.i());
            p.maxammo = std::array::from_fn(|_| r.i());
            p.attackdown = r.i() != 0;
            p.usedown = r.i() != 0;
            p.cheats = r.i();
            p.refire = r.i();
            p.killcount = r.i();
            p.itemcount = r.i();
            p.secretcount = r.i();
            r.skip(4);
            p.damagecount = r.i();
            p.bonuscount = r.i();
            r.skip(4);
            p.extralight = r.i();
            p.fixedcolormap = r.i();
            r.skip(4);
            p.psprites = std::array::from_fn(|_| PSprite { state: r.i(), tics: r.i(), sx: r.i(), sy: r.i() });
            p.didsecret = r.i() != 0;
            self.players[i] = p;
        }
        for s in self.sectors.iter_mut() {
            s.floorheight = r.s() << 16;
            s.ceilingheight = r.s() << 16;
            s.floorpic = r.s();
            s.ceilingpic = r.s();
            s.lightlevel = r.s();
            s.special = r.s();
            s.tag = r.s();
            s.specialdata = NIL;
            s.soundtarget = NIL;
        }
        for l in self.lines.iter_mut() {
            l.flags = r.s();
            l.special = r.s();
            l.tag = r.s();
            for sd in l.sidenum {
                if sd == NIL { continue; }
                let s = &mut self.sides[sd];
                s.textureoffset = r.s() << 16;
                s.rowoffset = r.s() << 16;
                s.top = r.s();
                s.bottom = r.s();
                s.mid = r.s();
            }
        }
        for m in self.mobj_list() { self.remove_mobj(m); }
        self.thinkers.clear();
        loop {
            match r.b() {
                0 => break,
                1 => {}
                c => panic!("Unknown tclass {} in savegame", c),
            }
            r.pad();
            let mut m = Mobj::zero();
            r.skip(12);
            m.x = r.i();
            m.y = r.i();
            m.z = r.i();
            r.skip(8);
            m.angle = r.i() as u32;
            m.sprite = r.i();
            m.frame = r.i();
            r.skip(20);
            m.radius = r.i();
            m.height = r.i();
            m.momx = r.i();
            m.momy = r.i();
            m.momz = r.i();
            r.skip(4);
            m.ty = r.i();
            r.skip(4);
            m.tics = r.i();
            m.state = r.i();
            m.flags = r.i();
            m.health = r.i();
            m.movedir = r.i();
            m.movecount = r.i();
            r.skip(4);
            m.reactiontime = r.i();
            m.threshold = r.i();
            let pl = r.i();
            m.lastlook = r.i();
            m.spawnpoint = MapThing { x: r.s() as i16, y: r.s() as i16, angle: r.s() as i16, ty: r.s() as i16, options: r.s() as i16 };
            r.skip(6);
            let id = self.mobjs.len();
            if pl != 0 { m.player = pl as usize - 1; self.players[m.player].mo = id; }
            self.mobjs.push(m);
            self.set_thing_position(id);
            let sec = self.sector_of(id);
            self.mobjs[id].floorz = self.sectors[sec].floorheight;
            self.mobjs[id].ceilingz = self.sectors[sec].ceilingheight;
            self.thinkers.push(Think::Mobj(id));
        }
        loop {
            let c = r.b();
            if c == 7 { break; }
            if c > 7 { panic!("P_UnarchiveSpecials:Unknown tclass {} in savegame", c); }
            r.pad();
            r.skip(8);
            let run = r.i() != 0;
            let n = [9, 7, 8, 11, 6, 6, 4][c as usize];
            let v: Vec<i32> = (0..n).map(|_| r.i()).collect();
            let id = self.specs.len();
            let (k, owner) = match c {
                0 => (SpecKind::Ceiling(Ceiling { ty: v[0], sector: v[1] as usize, bottom: v[2], top: v[3], speed: v[4], crush: v[5], direction: v[6], tag: v[7], olddirection: v[8] }), Some(v[1])),
                1 => (SpecKind::Door(Door { ty: v[0], sector: v[1] as usize, topheight: v[2], speed: v[3], direction: v[4], topwait: v[5], topcountdown: v[6] }), Some(v[1])),
                2 => (SpecKind::Floor(Floor { ty: v[0], crush: v[1], sector: v[2] as usize, direction: v[3], newspecial: v[4], texture: v[5] as i16 as i32, dest: v[6], speed: v[7] }), Some(v[2])),
                3 => (SpecKind::Plat(Plat { sector: v[0] as usize, speed: v[1], low: v[2], high: v[3], wait: v[4], count: v[5], status: v[6], oldstatus: v[7], crush: v[8], tag: v[9], ty: v[10] }), Some(v[0])),
                4 => (SpecKind::Flash(Light { sector: v[0] as usize, count: v[1], maxlight: v[2], minlight: v[3], t1: v[4], t2: v[5] }), None),
                5 => (SpecKind::Strobe(Light { sector: v[0] as usize, count: v[1], minlight: v[2], maxlight: v[3], t1: v[4], t2: v[5] }), None),
                _ => (SpecKind::Glow(Light { sector: v[0] as usize, minlight: v[1], maxlight: v[2], t1: v[3], ..Default::default() }), None),
            };
            self.specs.push(Spec { func: if run || !matches!(c, 0 | 3) { Func::Run } else { Func::Stasis }, k });
            self.thinkers.push(Think::Spec(id));
            if let Some(s) = owner { self.sectors[s as usize].specialdata = id; }
            let list = match c { 0 => Some(&mut self.activeceilings), 3 => Some(&mut self.activeplats), _ => None };
            if let Some(slot) = list.and_then(|l| l.iter_mut().find(|x| **x == NIL)) { *slot = id; }
        }
        if r.b() != 0x1d { panic!("Bad savegame"); }
        self.disp.setsizeneeded = true;
        debug_assert!(FRACUNIT == 65536);
    }
}
