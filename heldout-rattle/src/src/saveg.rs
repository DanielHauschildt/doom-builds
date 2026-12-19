// Saved games (chapter 12 §4-§6).
use crate::defs::*;
use crate::game::*;
use crate::tables::*;
use crate::fixed::*;
use crate::movers::*;

const SAVEGAMESIZE: usize = 0x2C000;

struct W {
    b: Vec<u8>,
}

impl W {
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn i16(&mut self, v: i32) {
        self.b.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn pad(&mut self) {
        while self.b.len() % 4 != 0 {
            self.b.push(0);
        }
    }
    fn zeros(&mut self, n: usize) {
        for _ in 0..n {
            self.b.push(0);
        }
    }
}

struct R<'a> {
    b: &'a [u8],
    p: usize,
}

impl<'a> R<'a> {
    fn u8(&mut self) -> u8 {
        if self.p >= self.b.len() {
            crate::fatal("Bad savegame");
        }
        let v = self.b[self.p];
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        let a = self.u8() as u16;
        let b = self.u8() as u16;
        (a | (b << 8)) as i16 as i32
    }
    fn i32(&mut self) -> i32 {
        let mut v: u32 = 0;
        for k in 0..4 {
            v |= (self.u8() as u32) << (8 * k);
        }
        v as i32
    }
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
    fn skip(&mut self, n: usize) {
        self.p += n;
    }
}

impl Game {
    pub fn save_game_name(&self, slot: i32) -> String {
        if self.io.savedir.is_empty() {
            format!("doomsav{}.dsg", slot)
        } else {
            format!("{}/doomsav{}.dsg", self.io.savedir, slot)
        }
    }

    pub fn do_save_game(&mut self) {
        self.gameaction = GA_NOTHING;
        let mut w = W { b: Vec::new() };
        let mut desc = [0u8; 24];
        for (i, c) in self.savedescription.bytes().take(24).enumerate() {
            desc[i] = c;
        }
        w.b.extend_from_slice(&desc);
        let mut ver = [0u8; 16];
        let vs = format!("version {}", self.version_code());
        for (i, c) in vs.bytes().enumerate() {
            ver[i] = c;
        }
        w.b.extend_from_slice(&ver);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.u8(self.playeringame[i] as u8);
        }
        w.u8(((self.leveltime >> 16) & 0xff) as u8);
        w.u8(((self.leveltime >> 8) & 0xff) as u8);
        w.u8((self.leveltime & 0xff) as u8);
        // players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i32(0);
            w.i32(p.playerstate);
            w.u8(p.cmd.forwardmove as u8);
            w.u8(p.cmd.sidemove as u8);
            w.i16(p.cmd.angleturn as i32);
            w.i16(p.cmd.consistancy as i32);
            w.u8(p.cmd.chatchar);
            w.u8(p.cmd.buttons);
            w.i32(p.viewz);
            w.i32(p.viewheight);
            w.i32(p.deltaviewheight);
            w.i32(p.bob);
            w.i32(p.health);
            w.i32(p.armorpoints);
            w.i32(p.armortype);
            for k in 0..NUMPOWERS {
                w.i32(p.powers[k]);
            }
            for k in 0..NUMCARDS {
                w.i32(p.cards[k] as i32);
            }
            w.i32(p.backpack as i32);
            for k in 0..MAXPLAYERS {
                w.i32(p.frags[k]);
            }
            w.i32(p.readyweapon);
            w.i32(p.pendingweapon);
            for k in 0..NUMWEAPONS {
                w.i32(p.weaponowned[k] as i32);
            }
            for k in 0..NUMAMMO {
                w.i32(p.ammo[k]);
            }
            for k in 0..NUMAMMO {
                w.i32(p.maxammo[k]);
            }
            w.i32(p.attackdown as i32);
            w.i32(p.usedown as i32);
            w.i32(p.cheats);
            w.i32(p.refire);
            w.i32(p.killcount);
            w.i32(p.itemcount);
            w.i32(p.secretcount);
            w.i32(0);
            w.i32(p.damagecount);
            w.i32(p.bonuscount);
            w.i32(0);
            w.i32(p.extralight);
            w.i32(p.fixedcolormap);
            w.i32(p.colormap);
            for k in 0..2 {
                let ps = p.psprites[k];
                w.i32(if ps.state < 0 { 0 } else { ps.state });
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in self.sectors.iter() {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for l in self.lines.iter() {
            w.i16(l.flags);
            w.i16(l.special);
            w.i16(l.tag);
            for k in 0..2 {
                let sn = l.sidenum[k];
                if sn < 0 {
                    continue;
                }
                let sd = &self.sides[sn as usize];
                w.i16(sd.textureoffset >> FRACBITS);
                w.i16(sd.rowoffset >> FRACBITS);
                w.i16(sd.toptexture);
                w.i16(sd.bottomtexture);
                w.i16(sd.midtexture);
            }
        }
        // objects
        for t in self.thinkers.iter() {
            if let Think::Mobj(mi) = *t {
                let m = &self.mobjs[mi as usize];
                if m.removed {
                    continue;
                }
                w.u8(1);
                w.pad();
                w.zeros(12);
                w.i32(m.x);
                w.i32(m.y);
                w.i32(m.z);
                w.zeros(8);
                w.i32(m.angle as i32);
                w.i32(m.sprite);
                w.i32(m.frame);
                w.zeros(20);
                w.i32(m.radius);
                w.i32(m.height);
                w.i32(m.momx);
                w.i32(m.momy);
                w.i32(m.momz);
                w.i32(0);
                w.i32(m.type_);
                w.i32(0);
                w.i32(m.tics);
                w.i32(m.state);
                w.i32(m.flags);
                w.i32(m.health);
                w.i32(m.movedir);
                w.i32(m.movecount);
                w.i32(0);
                w.i32(m.reactiontime);
                w.i32(m.threshold);
                w.i32(if m.player >= 0 { m.player + 1 } else { 0 });
                w.i32(m.lastlook);
                let sp = m.spawnpoint;
                w.i16(sp.x as i32);
                w.i16(sp.y as i32);
                w.i16(sp.angle as i32);
                w.i16(sp.type_ as i32);
                w.i16(sp.options as i32);
                w.i32(0);
            }
        }
        w.u8(0);
        // movers
        for t in self.thinkers.iter() {
            match *t {
                Think::Ceiling(c) => {
                    let c = self.ceilings[c as usize];
                    w.u8(0);
                    w.pad();
                    w.zeros(8);
                    w.i32((c.direction != 0) as i32);
                    w.i32(c.type_);
                    w.i32(c.sector);
                    w.i32(c.bottomheight);
                    w.i32(c.topheight);
                    w.i32(c.speed);
                    w.i32(c.crush);
                    w.i32(c.direction);
                    w.i32(c.tag);
                    w.i32(c.olddirection);
                }
                Think::Door(d) => {
                    let d = self.doors[d as usize];
                    w.u8(1);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(d.type_);
                    w.i32(d.sector);
                    w.i32(d.topheight);
                    w.i32(d.speed);
                    w.i32(d.direction);
                    w.i32(d.topwait);
                    w.i32(d.topcountdown);
                }
                Think::Floor(f) => {
                    let f = self.floors[f as usize];
                    w.u8(2);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(f.type_);
                    w.i32(f.crush);
                    w.i32(f.sector);
                    w.i32(f.direction);
                    w.i32(f.newspecial);
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                Think::Plat(p) => {
                    let p = self.plats[p as usize];
                    if p.status == PS_IN_STASIS {
                        continue;
                    }
                    w.u8(3);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(p.sector);
                    w.i32(p.speed);
                    w.i32(p.low);
                    w.i32(p.high);
                    w.i32(p.wait);
                    w.i32(p.count);
                    w.i32(p.status);
                    w.i32(p.oldstatus);
                    w.i32(p.crush);
                    w.i32(p.tag);
                    w.i32(p.type_);
                }
                Think::Light(l) => {
                    let l = self.lights[l as usize];
                    match l.kind {
                        0 => {
                            w.u8(4);
                            w.pad();
                            w.zeros(8);
                            w.i32(1);
                            w.i32(l.sector);
                            w.i32(l.count);
                            w.i32(l.maxlight);
                            w.i32(l.minlight);
                            w.i32(l.maxtime);
                            w.i32(l.mintime);
                        }
                        1 => {
                            w.u8(5);
                            w.pad();
                            w.zeros(8);
                            w.i32(1);
                            w.i32(l.sector);
                            w.i32(l.count);
                            w.i32(l.minlight);
                            w.i32(l.maxlight);
                            w.i32(l.darktime);
                            w.i32(l.brighttime);
                        }
                        2 => {
                            w.u8(6);
                            w.pad();
                            w.zeros(8);
                            w.i32(1);
                            w.i32(l.sector);
                            w.i32(l.minlight);
                            w.i32(l.maxlight);
                            w.i32(l.direction);
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        w.u8(7);
        w.u8(0x1d);
        if w.b.len() > SAVEGAMESIZE {
            crate::fatal("Savegame buffer overrun");
        }
        let name = self.save_game_name(self.savegameslot);
        let _ = std::fs::write(&name, &w.b);
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = T_GAME_SAVED as i32;
        if self.io.log_events {
            eprintln!("tic {}: saved {} at leveltime {}", self.gametic, name, self.leveltime);
        }
        if !self.nodrawers && !self.r.setsizeneeded {
            self.r_fill_back_screen();
        }
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GA_NOTHING;
        let name = self.loadgame_name.clone();
        let data = match std::fs::read(&name) {
            Ok(d) => d,
            Err(_) => crate::fatal(&format!("Couldn't read file {}", name)),
        };
        if data.len() < 50 {
            return;
        }
        let mut ver = [0u8; 16];
        let vs = format!("version {}", self.version_code());
        for (i, c) in vs.bytes().enumerate() {
            ver[i] = c;
        }
        if data[24..40] != ver[..] {
            return;
        }
        let mut r = R { b: &data, p: 40 };
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.u8() != 0;
        }
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        let a = r.u8() as i32;
        let b = r.u8() as i32;
        let c = r.u8() as i32;
        self.leveltime = (a << 16) | (b << 8) | c;

        // players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let p = &mut self.players[i];
            r.skip(4);
            p.mo = -1;
            p.playerstate = r.i32();
            p.cmd.forwardmove = r.u8() as i8;
            p.cmd.sidemove = r.u8() as i8;
            p.cmd.angleturn = r.i16() as i16;
            p.cmd.consistancy = r.i16() as i16;
            p.cmd.chatchar = r.u8();
            p.cmd.buttons = r.u8();
            p.viewz = r.i32();
            p.viewheight = r.i32();
            p.deltaviewheight = r.i32();
            p.bob = r.i32();
            p.health = r.i32();
            p.armorpoints = r.i32();
            p.armortype = r.i32();
            for k in 0..NUMPOWERS {
                p.powers[k] = r.i32();
            }
            for k in 0..NUMCARDS {
                p.cards[k] = r.i32() != 0;
            }
            p.backpack = r.i32() != 0;
            for k in 0..MAXPLAYERS {
                p.frags[k] = r.i32();
            }
            p.readyweapon = r.i32();
            p.pendingweapon = r.i32();
            for k in 0..NUMWEAPONS {
                p.weaponowned[k] = r.i32() != 0;
            }
            for k in 0..NUMAMMO {
                p.ammo[k] = r.i32();
            }
            for k in 0..NUMAMMO {
                p.maxammo[k] = r.i32();
            }
            p.attackdown = r.i32() != 0;
            p.usedown = r.i32() != 0;
            p.cheats = r.i32();
            p.refire = r.i32();
            p.killcount = r.i32();
            p.itemcount = r.i32();
            p.secretcount = r.i32();
            r.skip(4);
            p.message = -1;
            p.damagecount = r.i32();
            p.bonuscount = r.i32();
            r.skip(4);
            p.attacker = -1;
            p.extralight = r.i32();
            p.fixedcolormap = r.i32();
            p.colormap = r.i32();
            for k in 0..2 {
                let st = r.i32();
                p.psprites[k].state = if st == 0 { -1 } else { st };
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
        }
        // map
        for s in 0..self.sectors.len() {
            let sec = &mut self.sectors[s];
            sec.floorheight = r.i16() << FRACBITS;
            sec.ceilingheight = r.i16() << FRACBITS;
            sec.floorpic = r.i16();
            sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16();
            sec.special = r.i16();
            sec.tag = r.i16();
            sec.specialdata = SpecData::None;
            sec.soundtarget = -1;
            sec.soundtraversed = 0;
        }
        for l in 0..self.lines.len() {
            self.lines[l].flags = r.i16();
            self.lines[l].special = r.i16();
            self.lines[l].tag = r.i16();
            for k in 0..2 {
                let sn = self.lines[l].sidenum[k];
                if sn < 0 {
                    continue;
                }
                let sd = &mut self.sides[sn as usize];
                sd.textureoffset = r.i16() << FRACBITS;
                sd.rowoffset = r.i16() << FRACBITS;
                sd.toptexture = r.i16();
                sd.bottomtexture = r.i16();
                sd.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        let old = self.thinkers.clone();
        for t in old.iter() {
            if let Think::Mobj(m) = *t {
                self.remove_mobj(m);
            }
        }
        self.thinkers.clear();
        self.ceilings.clear();
        self.doors.clear();
        self.floors.clear();
        self.plats.clear();
        self.lights.clear();
        for i in 0..MAXCEILINGS {
            self.activeceilings[i] = -1;
        }
        for i in 0..MAXPLATS {
            self.activeplats[i] = -1;
        }
        // objects
        loop {
            let tc = r.u8();
            if tc == 0 {
                break;
            }
            if tc != 1 {
                crate::fatal(&format!("Unknown tclass {} in savegame", tc));
            }
            r.pad();
            let mut m = Mobj::blank();
            r.skip(12);
            m.x = r.i32();
            m.y = r.i32();
            m.z = r.i32();
            r.skip(8);
            m.angle = r.i32() as u32;
            m.sprite = r.i32();
            m.frame = r.i32();
            r.skip(20);
            m.radius = r.i32();
            m.height = r.i32();
            m.momx = r.i32();
            m.momy = r.i32();
            m.momz = r.i32();
            r.skip(4);
            m.type_ = r.i32();
            r.skip(4);
            m.tics = r.i32();
            m.state = r.i32();
            m.flags = r.i32();
            m.health = r.i32();
            m.movedir = r.i32();
            m.movecount = r.i32();
            r.skip(4);
            m.reactiontime = r.i32();
            m.threshold = r.i32();
            let pl = r.i32();
            m.player = if pl > 0 { pl - 1 } else { -1 };
            m.lastlook = r.i32();
            m.spawnpoint.x = r.i16() as i16;
            m.spawnpoint.y = r.i16() as i16;
            m.spawnpoint.angle = r.i16() as i16;
            m.spawnpoint.type_ = r.i16() as i16;
            m.spawnpoint.options = r.i16() as i16;
            r.skip(4);
            if m.state < 0 || m.state as usize >= self.states.len() || m.type_ < 0 || m.type_ as usize >= self.mobjinfo.len() {
                crate::fatal("Bad object in savegame");
            }
            m.target = -1;
            m.tracer = -1;
            let idx = self.mobjs.len() as i32;
            self.mobjs.push(m);
            if pl > 0 && ((pl - 1) as usize) < MAXPLAYERS {
                self.players[(pl - 1) as usize].mo = idx;
            }
            self.set_thing_position(idx);
            let sec = self.mobjs[idx as usize].sector as usize;
            self.mobjs[idx as usize].floorz = self.sectors[sec].floorheight;
            self.mobjs[idx as usize].ceilingz = self.sectors[sec].ceilingheight;
            let t = self.add_thinker(Think::Mobj(idx));
            self.mobjs[idx as usize].thinker = t;
        }
        // movers
        loop {
            let tc = r.u8();
            match tc {
                7 => break,
                0 => {
                    r.pad();
                    r.skip(12);
                    let c = Ceiling {
                        type_: r.i32(),
                        sector: r.i32(),
                        bottomheight: r.i32(),
                        topheight: r.i32(),
                        speed: r.i32(),
                        crush: r.i32(),
                        direction: r.i32(),
                        tag: r.i32(),
                        olddirection: r.i32(),
                        thinker: 0,
                    };
                    let ci = self.ceilings.len();
                    self.ceilings.push(c);
                    self.sectors[c.sector as usize].specialdata = SpecData::Ceiling(ci as i32);
                    let t = self.add_thinker(Think::Ceiling(ci as i32));
                    self.ceilings[ci].thinker = t;
                    for i in 0..MAXCEILINGS {
                        if self.activeceilings[i] < 0 {
                            self.activeceilings[i] = ci as i32;
                            break;
                        }
                    }
                }
                1 => {
                    r.pad();
                    r.skip(12);
                    let d = Door {
                        type_: r.i32(),
                        sector: r.i32(),
                        topheight: r.i32(),
                        speed: r.i32(),
                        direction: r.i32(),
                        topwait: r.i32(),
                        topcountdown: r.i32(),
                        thinker: 0,
                    };
                    let di = self.doors.len();
                    self.doors.push(d);
                    self.sectors[d.sector as usize].specialdata = SpecData::Door(di as i32);
                    let t = self.add_thinker(Think::Door(di as i32));
                    self.doors[di].thinker = t;
                }
                2 => {
                    r.pad();
                    r.skip(12);
                    let type_ = r.i32();
                    let crush = r.i32();
                    let sector = r.i32();
                    let direction = r.i32();
                    let newspecial = r.i32();
                    let texture = r.i16();
                    let floordestheight = r.i32();
                    let speed = r.i32();
                    let f = Floor { type_, crush, sector, direction, newspecial, texture, floordestheight, speed, thinker: 0 };
                    let fi = self.floors.len();
                    self.floors.push(f);
                    self.sectors[sector as usize].specialdata = SpecData::Floor(fi as i32);
                    let t = self.add_thinker(Think::Floor(fi as i32));
                    self.floors[fi].thinker = t;
                }
                3 => {
                    r.pad();
                    r.skip(12);
                    let p = Plat {
                        sector: r.i32(),
                        speed: r.i32(),
                        low: r.i32(),
                        high: r.i32(),
                        wait: r.i32(),
                        count: r.i32(),
                        status: r.i32(),
                        oldstatus: r.i32(),
                        crush: r.i32(),
                        tag: r.i32(),
                        type_: r.i32(),
                        thinker: 0,
                    };
                    let pi = self.plats.len();
                    self.plats.push(p);
                    self.sectors[p.sector as usize].specialdata = SpecData::Plat(pi as i32);
                    let t = self.add_thinker(Think::Plat(pi as i32));
                    self.plats[pi].thinker = t;
                    let mut ok = false;
                    for i in 0..MAXPLATS {
                        if self.activeplats[i] < 0 {
                            self.activeplats[i] = pi as i32;
                            ok = true;
                            break;
                        }
                    }
                    if !ok {
                        crate::fatal("P_AddActivePlat: no more plats!");
                    }
                }
                4 | 5 | 6 => {
                    r.pad();
                    r.skip(12);
                    let mut l = Light {
                        kind: (tc - 4) as i32,
                        sector: r.i32(),
                        count: 0,
                        maxlight: 0,
                        minlight: 0,
                        maxtime: 0,
                        mintime: 0,
                        darktime: 0,
                        brighttime: 0,
                        direction: 0,
                        thinker: 0,
                    };
                    match tc {
                        4 => {
                            l.count = r.i32();
                            l.maxlight = r.i32();
                            l.minlight = r.i32();
                            l.maxtime = r.i32();
                            l.mintime = r.i32();
                        }
                        5 => {
                            l.count = r.i32();
                            l.minlight = r.i32();
                            l.maxlight = r.i32();
                            l.darktime = r.i32();
                            l.brighttime = r.i32();
                        }
                        _ => {
                            l.minlight = r.i32();
                            l.maxlight = r.i32();
                            l.direction = r.i32();
                        }
                    }
                    let li = self.lights.len();
                    self.lights.push(l);
                    let t = self.add_thinker(Think::Light(li as i32));
                    self.lights[li].thinker = t;
                }
                _ => crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tc)),
            }
        }
        if r.u8() != 0x1d {
            crate::fatal("Bad savegame");
        }
        if self.io.log_events {
            eprintln!("tic {}: loaded {} at leveltime {}", self.gametic, name, self.leveltime);
        }
        if !self.nodrawers {
            if self.r.setsizeneeded {
                self.r_execute_set_view_size();
            }
            self.r_fill_back_screen();
        }
    }
}
