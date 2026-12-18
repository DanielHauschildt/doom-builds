//! Saved games: writing and reading the vanilla format (chapter 12 §4-§6).
use crate::game::*;
use crate::fatal;
use crate::fixed::FRACBITS;

const SAVEGAMESIZE: usize = 0x2C000;

struct W(Vec<u8>);

impl W {
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn s(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn zeros(&mut self, n: usize) {
        for _ in 0..n {
            self.0.push(0);
        }
    }
    fn align(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
}

struct R<'a> {
    d: &'a [u8],
    p: usize,
}

impl<'a> R<'a> {
    fn b(&mut self) -> u8 {
        if self.p >= self.d.len() {
            fatal("Bad savegame");
        }
        self.p += 1;
        self.d[self.p - 1]
    }
    fn s(&mut self) -> i32 {
        let lo = self.b() as u16;
        let hi = self.b() as u16;
        (lo | hi << 8) as i16 as i32
    }
    fn i(&mut self) -> i32 {
        let mut v = 0u32;
        for k in 0..4 {
            v |= (self.b() as u32) << (8 * k);
        }
        v as i32
    }
    fn skip(&mut self, n: usize) {
        for _ in 0..n {
            self.b();
        }
    }
    fn align(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
}

fn psp_state(s: i32) -> i32 {
    s
}

fn write_player(w: &mut W, p: &Player) {
    w.align();
    let start = w.0.len();
    w.i(0);
    w.i(match p.playerstate {
        PlayerState::Live => 0,
        PlayerState::Dead => 1,
        PlayerState::Reborn => 2,
    });
    w.b(p.cmd.forwardmove as u8);
    w.b(p.cmd.sidemove as u8);
    w.s(p.cmd.angleturn as i32);
    w.s(p.cmd.consistancy as i32);
    w.b(p.cmd.chatchar);
    w.b(p.cmd.buttons);
    w.i(p.viewz);
    w.i(p.viewheight);
    w.i(p.deltaviewheight);
    w.i(p.bob);
    w.i(p.health);
    w.i(p.armorpoints);
    w.i(p.armortype);
    for v in p.powers {
        w.i(v);
    }
    for v in p.cards {
        w.i(v as i32);
    }
    w.i(p.backpack as i32);
    for v in p.frags {
        w.i(v);
    }
    w.i(p.readyweapon as i32);
    w.i(p.pendingweapon as i32);
    for v in p.weaponowned {
        w.i(v as i32);
    }
    for v in p.ammo {
        w.i(v);
    }
    for v in p.maxammo {
        w.i(v);
    }
    w.i(p.attackdown as i32);
    w.i(p.usedown as i32);
    w.i(p.cheats);
    w.i(p.refire);
    w.i(p.killcount);
    w.i(p.itemcount);
    w.i(p.secretcount);
    w.i(0);
    w.i(p.damagecount);
    w.i(p.bonuscount);
    w.i(0);
    w.i(p.extralight);
    w.i(p.fixedcolormap);
    w.i(p.colormap);
    for ps in &p.psprites {
        w.i(psp_state(ps.state));
        w.i(ps.tics);
        w.i(ps.sx);
        w.i(ps.sy);
    }
    w.i(p.didsecret as i32);
    debug_assert_eq!(w.0.len() - start, 280);
}

fn read_player(r: &mut R, p: &mut Player) {
    r.align();
    r.skip(4);
    p.playerstate = match r.i() {
        0 => PlayerState::Live,
        1 => PlayerState::Dead,
        _ => PlayerState::Reborn,
    };
    p.cmd.forwardmove = r.b() as i8;
    p.cmd.sidemove = r.b() as i8;
    p.cmd.angleturn = r.s() as i16;
    p.cmd.consistancy = r.s() as i16;
    p.cmd.chatchar = r.b();
    p.cmd.buttons = r.b();
    p.viewz = r.i();
    p.viewheight = r.i();
    p.deltaviewheight = r.i();
    p.bob = r.i();
    p.health = r.i();
    p.armorpoints = r.i();
    p.armortype = r.i();
    for v in p.powers.iter_mut() {
        *v = r.i();
    }
    for v in p.cards.iter_mut() {
        *v = r.i() != 0;
    }
    p.backpack = r.i() != 0;
    for v in p.frags.iter_mut() {
        *v = r.i();
    }
    p.readyweapon = r.i() as usize;
    p.pendingweapon = r.i() as usize;
    for v in p.weaponowned.iter_mut() {
        *v = r.i() != 0;
    }
    for v in p.ammo.iter_mut() {
        *v = r.i();
    }
    for v in p.maxammo.iter_mut() {
        *v = r.i();
    }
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
    p.colormap = r.i();
    for ps in p.psprites.iter_mut() {
        let s = r.i();
        ps.state = if s < 0 { 0 } else { s };
        ps.tics = r.i();
        ps.sx = r.i();
        ps.sy = r.i();
    }
    p.didsecret = r.i() != 0;
    p.mo = None;
    p.attacker = None;
    p.message = None;
}

fn write_mobj(w: &mut W, m: &Mobj) {
    w.b(1);
    w.align();
    let start = w.0.len();
    w.zeros(12);
    w.i(m.x);
    w.i(m.y);
    w.i(m.z);
    w.zeros(8);
    w.i(m.angle as i32);
    w.i(m.sprite);
    w.i(m.frame);
    w.zeros(20);
    w.i(m.radius);
    w.i(m.height);
    w.i(m.momx);
    w.i(m.momy);
    w.i(m.momz);
    w.i(0);
    w.i(m.type_ as i32);
    w.i(0);
    w.i(m.tics);
    w.i(m.state);
    w.i(m.flags as i32);
    w.i(m.health);
    w.i(m.movedir);
    w.i(m.movecount);
    w.i(0);
    w.i(m.reactiontime);
    w.i(m.threshold);
    w.i(m.player.map(|p| p as i32 + 1).unwrap_or(0));
    w.i(m.lastlook);
    let sp = m.spawnpoint;
    for v in [sp.x, sp.y, sp.angle, sp.type_, sp.options] {
        w.s(v as i32);
    }
    w.i(0);
    debug_assert_eq!(w.0.len() - start, 154);
}

impl Game {
    fn write_movers(&self, w: &mut W) {
        for t in &self.thinkers {
            let k = t.idx as usize;
            match t.kind {
                ThinkerKind::Ceiling => {
                    let c = &self.ceilings[k];
                    if c.removed {
                        continue;
                    }
                    w.b(0);
                    w.align();
                    w.zeros(8);
                    w.i(!c.in_stasis as i32);
                    for v in [c.type_, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] {
                        w.i(v);
                    }
                }
                ThinkerKind::Door => {
                    let c = &self.doors[k];
                    if c.removed {
                        continue;
                    }
                    w.b(1);
                    w.align();
                    w.zeros(8);
                    w.i(1);
                    for v in [c.type_, c.sector as i32, c.topheight, c.speed, c.direction, c.topwait, c.topcountdown] {
                        w.i(v);
                    }
                }
                ThinkerKind::Floor => {
                    let c = &self.floors[k];
                    if c.removed {
                        continue;
                    }
                    w.b(2);
                    w.align();
                    w.zeros(8);
                    w.i(1);
                    for v in [c.type_, c.crush, c.sector as i32, c.direction, c.newspecial] {
                        w.i(v);
                    }
                    w.s(c.texture);
                    w.i(c.floordestheight);
                    w.i(c.speed);
                }
                ThinkerKind::Plat => {
                    let c = &self.plats[k];
                    // paused lifts are not stored (original mistake)
                    if c.removed || c.in_stasis {
                        continue;
                    }
                    w.b(3);
                    w.align();
                    w.zeros(8);
                    w.i(1);
                    for v in [c.sector as i32, c.speed, c.low, c.high, c.wait, c.count, c.status, c.oldstatus, c.crush, c.tag, c.type_] {
                        w.i(v);
                    }
                }
                ThinkerKind::Flash | ThinkerKind::Strobe | ThinkerKind::Glow => {
                    let l = &self.lights[k];
                    if l.removed {
                        continue;
                    }
                    let vals: Vec<i32> = match t.kind {
                        ThinkerKind::Flash => {
                            w.b(4);
                            vec![l.sector as i32, l.count, l.maxlight, l.minlight, l.maxtime, l.mintime]
                        }
                        ThinkerKind::Strobe => {
                            w.b(5);
                            vec![l.sector as i32, l.count, l.minlight, l.maxlight, l.darktime, l.brighttime]
                        }
                        _ => {
                            w.b(6);
                            vec![l.sector as i32, l.minlight, l.maxlight, l.direction]
                        }
                    };
                    w.align();
                    w.zeros(8);
                    w.i(1);
                    for v in vals {
                        w.i(v);
                    }
                }
                // fire flickers are not stored (original mistake)
                ThinkerKind::Fire | ThinkerKind::Mobj => {}
            }
        }
        w.b(7);
    }

    fn save_bytes(&self) -> Vec<u8> {
        let mut w = W(Vec::with_capacity(0x10000));
        let mut desc = [0u8; 24];
        for (i, c) in self.savedescription.bytes().take(24).enumerate() {
            desc[i] = c;
        }
        w.0.extend_from_slice(&desc);
        let mut ver = [0u8; 16];
        ver[..11].copy_from_slice(b"version 109");
        w.0.extend_from_slice(&ver);
        w.b(self.skill as u8);
        w.b(self.episode as u8);
        w.b(self.map as u8);
        for i in 0..4 {
            w.b(self.playeringame[i] as u8);
        }
        w.b((self.leveltime >> 16) as u8);
        w.b((self.leveltime >> 8) as u8);
        w.b(self.leveltime as u8);
        // players
        for i in 0..4 {
            if self.playeringame[i] {
                write_player(&mut w, &self.players[i]);
            }
        }
        // map
        for s in &self.sectors[..self.numsectors] {
            w.s(s.floorheight >> FRACBITS);
            w.s(s.ceilingheight >> FRACBITS);
            w.s(s.floorpic);
            w.s(s.ceilingpic);
            w.s(s.lightlevel);
            w.s(s.special);
            w.s(s.tag);
        }
        for l in &self.lines {
            w.s(l.flags);
            w.s(l.special);
            w.s(l.tag);
            for k in 0..2 {
                if l.sidenum[k] == -1 {
                    continue;
                }
                let sd = &self.sides[l.sidenum[k] as usize];
                w.s(sd.textureoffset >> FRACBITS);
                w.s(sd.rowoffset >> FRACBITS);
                w.s(sd.toptexture);
                w.s(sd.bottomtexture);
                w.s(sd.midtexture);
            }
        }
        // objects
        for t in &self.thinkers {
            if t.kind == ThinkerKind::Mobj && !self.mobjs[t.idx as usize].removed {
                write_mobj(&mut w, &self.mobjs[t.idx as usize]);
            }
        }
        w.b(0);
        self.write_movers(&mut w);
        w.b(0x1d);
        w.0
    }

    fn add_active_ceiling(&mut self, idx: usize) {
        for k in 0..30 {
            if self.activeceilings[k].is_none() {
                self.activeceilings[k] = Some(idx as u32);
                break;
            }
        }
    }

    fn add_active_plat(&mut self, idx: usize) {
        for k in 0..30 {
            if self.activeplats[k].is_none() {
                self.activeplats[k] = Some(idx as u32);
                return;
            }
        }
        fatal("P_AddActivePlat: no more plats!");
    }

    fn read_objects(&mut self, r: &mut R) {
        loop {
            let kind = r.b();
            match kind {
                0 => break,
                1 => {}
                _ => fatal(&format!("Unknown tclass {} in savegame", kind)),
            }
            r.align();
            r.skip(12);
            let x = r.i();
            let y = r.i();
            let z = r.i();
            r.skip(8);
            let angle = r.i() as u32;
            let sprite = r.i();
            let frame = r.i();
            r.skip(20);
            let radius = r.i();
            let height = r.i();
            let momx = r.i();
            let momy = r.i();
            let momz = r.i();
            r.skip(4);
            let type_ = r.i() as usize;
            r.skip(4);
            let tics = r.i();
            let state = r.i();
            let flags = r.i() as u32;
            let health = r.i();
            let movedir = r.i();
            let movecount = r.i();
            r.skip(4);
            let reactiontime = r.i();
            let threshold = r.i();
            let player = r.i();
            let lastlook = r.i();
            let spawnpoint = MapThing { x: r.s() as i16, y: r.s() as i16, angle: r.s() as i16, type_: r.s() as i16, options: r.s() as i16 };
            r.skip(4);
            let id = self.mobjs.len() as MobjId;
            self.mobjs.push(Mobj {
                x,
                y,
                z,
                snext: NIL,
                sprev: NIL,
                angle,
                sprite,
                frame,
                bnext: NIL,
                bprev: NIL,
                subsector: 0,
                floorz: 0,
                ceilingz: 0,
                radius,
                height,
                momx,
                momy,
                momz,
                validcount: 0,
                type_,
                tics,
                state,
                flags,
                health,
                movedir,
                movecount,
                target: None,
                reactiontime,
                threshold,
                player: if player > 0 { Some((player - 1) as usize) } else { None },
                lastlook,
                spawnpoint,
                tracer: None,
                removed: false,
                blockcell: -1,
                in_sector_list: false,
                sound_id: 0,
            });
            if player > 0 {
                self.players[(player - 1) as usize & 3].mo = Some(id);
            }
            self.set_thing_position(id);
            let sec = self.subsectors[self.mobjs[id as usize].subsector].sector;
            let (fl, ce) = (self.sectors[sec].floorheight, self.sectors[sec].ceilingheight);
            self.mobjs[id as usize].floorz = fl;
            self.mobjs[id as usize].ceilingz = ce;
            self.thinkers.push(ThinkerRef { kind: ThinkerKind::Mobj, idx: id });
        }
    }

    fn read_movers(&mut self, r: &mut R) {
        loop {
            let kind = r.b();
            if kind == 7 {
                break;
            }
            if kind > 6 {
                fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", kind));
            }
            r.align();
            r.skip(8);
            let running = r.i() != 0;
            match kind {
                0 => {
                    let c = Ceiling {
                        type_: r.i(),
                        sector: r.i() as usize,
                        bottomheight: r.i(),
                        topheight: r.i(),
                        speed: r.i(),
                        crush: r.i(),
                        direction: r.i(),
                        tag: r.i(),
                        olddirection: r.i(),
                        removed: false,
                        in_stasis: !running,
                    };
                    let sec = c.sector;
                    let idx = self.ceilings.len();
                    self.ceilings.push(c);
                    let tr = ThinkerRef { kind: ThinkerKind::Ceiling, idx: idx as u32 };
                    self.thinkers.push(tr);
                    self.sectors[sec].specialdata = Some(tr);
                    self.add_active_ceiling(idx);
                }
                1 => {
                    let c = Door {
                        type_: r.i(),
                        sector: r.i() as usize,
                        topheight: r.i(),
                        speed: r.i(),
                        direction: r.i(),
                        topwait: r.i(),
                        topcountdown: r.i(),
                        removed: false,
                    };
                    let sec = c.sector;
                    let idx = self.doors.len();
                    self.doors.push(c);
                    let tr = ThinkerRef { kind: ThinkerKind::Door, idx: idx as u32 };
                    self.thinkers.push(tr);
                    self.sectors[sec].specialdata = Some(tr);
                }
                2 => {
                    let type_ = r.i();
                    let crush = r.i();
                    let sector = r.i() as usize;
                    let direction = r.i();
                    let newspecial = r.i();
                    let texture = r.s();
                    let floordestheight = r.i();
                    let speed = r.i();
                    let idx = self.floors.len();
                    self.floors.push(FloorMove { type_, crush, sector, direction, newspecial, texture, floordestheight, speed, removed: false });
                    let tr = ThinkerRef { kind: ThinkerKind::Floor, idx: idx as u32 };
                    self.thinkers.push(tr);
                    self.sectors[sector].specialdata = Some(tr);
                }
                3 => {
                    let c = Plat {
                        sector: r.i() as usize,
                        speed: r.i(),
                        low: r.i(),
                        high: r.i(),
                        wait: r.i(),
                        count: r.i(),
                        status: r.i(),
                        oldstatus: r.i(),
                        crush: r.i(),
                        tag: r.i(),
                        type_: r.i(),
                        removed: false,
                        in_stasis: !running,
                    };
                    let sec = c.sector;
                    let idx = self.plats.len();
                    self.plats.push(c);
                    let tr = ThinkerRef { kind: ThinkerKind::Plat, idx: idx as u32 };
                    self.thinkers.push(tr);
                    self.sectors[sec].specialdata = Some(tr);
                    self.add_active_plat(idx);
                }
                4 => {
                    let l = Light {
                        sector: r.i() as usize,
                        count: r.i(),
                        maxlight: r.i(),
                        minlight: r.i(),
                        maxtime: r.i(),
                        mintime: r.i(),
                        ..Default::default()
                    };
                    self.push_light(ThinkerKind::Flash, l);
                }
                5 => {
                    let l = Light {
                        sector: r.i() as usize,
                        count: r.i(),
                        minlight: r.i(),
                        maxlight: r.i(),
                        darktime: r.i(),
                        brighttime: r.i(),
                        ..Default::default()
                    };
                    self.push_light(ThinkerKind::Strobe, l);
                }
                _ => {
                    let l = Light { sector: r.i() as usize, minlight: r.i(), maxlight: r.i(), direction: r.i(), ..Default::default() };
                    self.push_light(ThinkerKind::Glow, l);
                }
            }
        }
    }

    fn push_light(&mut self, kind: ThinkerKind, l: Light) {
        let idx = self.lights.len();
        self.lights.push(l);
        self.thinkers.push(ThinkerRef { kind, idx: idx as u32 });
    }
}

pub fn save(g: &mut Game) {
    let data = g.save_bytes();
    if data.len() > SAVEGAMESIZE {
        fatal("Savegame buffer overrun");
    }
    let path = format!("{}/doomsav{}.dsg", g.savedir, g.savegameslot);
    if let Err(e) = std::fs::write(&path, &data) {
        eprintln!("could not write {}: {}", path, e);
    }
    g.savedescription.clear();
    let cp = g.consoleplayer;
    g.players[cp].message = Some(g.text("GGSAVED"));
}

pub fn load(g: &mut Game) {
    let path = format!("{}/doomsav{}.dsg", g.savedir, g.loadgame_slot);
    let data = match std::fs::read(&path) {
        Ok(d) => d,
        Err(_) => fatal(&format!("Couldn't read file {}", path)),
    };
    if data.len() < 50 {
        fatal("Bad savegame");
    }
    let mut ver = [0u8; 16];
    ver[..11].copy_from_slice(b"version 109");
    if data[24..40] != ver {
        return;
    }
    let skill = data[40] as i32;
    let episode = data[41] as i32;
    let map = data[42] as i32;
    for i in 0..4 {
        g.playeringame[i] = data[43 + i] != 0;
    }
    g.init_new(skill, episode, map);
    g.leveltime = (data[47] as i32) << 16 | (data[48] as i32) << 8 | data[49] as i32;
    let mut r = R { d: &data, p: 50 };
    for i in 0..4 {
        if g.playeringame[i] {
            read_player(&mut r, &mut g.players[i]);
        }
    }
    // map
    for s in 0..g.numsectors {
        let sec = &mut g.sectors[s];
        sec.floorheight = r.s() << FRACBITS;
        sec.ceilingheight = r.s() << FRACBITS;
        sec.floorpic = r.s();
        sec.ceilingpic = r.s();
        sec.lightlevel = r.s();
        sec.special = r.s();
        sec.tag = r.s();
        sec.specialdata = None;
        sec.soundtarget = None;
        sec.soundtraversed = 0;
    }
    for l in 0..g.lines.len() {
        g.lines[l].flags = r.s();
        g.lines[l].special = r.s();
        g.lines[l].tag = r.s();
        for k in 0..2 {
            let sn = g.lines[l].sidenum[k];
            if sn == -1 {
                continue;
            }
            let sd = &mut g.sides[sn as usize];
            sd.textureoffset = r.s() << FRACBITS;
            sd.rowoffset = r.s() << FRACBITS;
            sd.toptexture = r.s();
            sd.bottomtexture = r.s();
            sd.midtexture = r.s();
        }
    }
    // remove the fresh level's objects (ordinary removal) and movers
    let fresh: Vec<ThinkerRef> = g.thinkers.clone();
    for t in fresh {
        let k = t.idx as usize;
        match t.kind {
            ThinkerKind::Mobj => {
                if !g.mobjs[k].removed {
                    g.remove_mobj(t.idx);
                }
            }
            ThinkerKind::Ceiling => g.ceilings[k].removed = true,
            ThinkerKind::Door => g.doors[k].removed = true,
            ThinkerKind::Floor => g.floors[k].removed = true,
            ThinkerKind::Plat => g.plats[k].removed = true,
            _ => g.lights[k].removed = true,
        }
    }
    g.thinkers.clear();
    g.read_objects(&mut r);
    g.read_movers(&mut r);
    if r.b() != 0x1d {
        fatal("Bad savegame");
    }
    g.views.clear_known();
    g.views.reset_camera = true;
}
