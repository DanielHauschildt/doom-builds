//! Saved games (chapter 12 §5, §6, VARIANT §9).
use crate::game::*;
use crate::wad::fatal;

struct Out {
    b: Vec<u8>,
}
impl Out {
    fn i32(&mut self, v: i32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn i16(&mut self, v: i32) {
        self.b.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn pad(&mut self) {
        while self.b.len() % 4 != 0 {
            self.b.push(0);
        }
    }
}

struct In<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> In<'a> {
    fn i32(&mut self) -> i32 {
        if self.p + 4 > self.b.len() {
            fatal("saved game too short");
        }
        let v = i32::from_le_bytes(self.b[self.p..self.p + 4].try_into().unwrap());
        self.p += 4;
        v
    }
    fn i16(&mut self) -> i32 {
        if self.p + 2 > self.b.len() {
            fatal("saved game too short");
        }
        let v = i16::from_le_bytes(self.b[self.p..self.p + 2].try_into().unwrap()) as i32;
        self.p += 2;
        v
    }
    fn u8(&mut self) -> u8 {
        if self.p >= self.b.len() {
            fatal("saved game too short");
        }
        let v = self.b[self.p];
        self.p += 1;
        v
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

pub fn version_text(v: GameVersion) -> String {
    format!("version {}", crate::demo::version_byte(v))
}

/// Write a saved game of the current level.
pub fn write(w: &World, desc: &str) -> Vec<u8> {
    let mut o = Out { b: Vec::new() };
    let mut d = [0u8; 24];
    for (i, c) in desc.bytes().take(24).enumerate() {
        d[i] = c;
    }
    o.b.extend_from_slice(&d);
    let mut v = [0u8; 16];
    for (i, c) in version_text(w.opts.version).bytes().enumerate() {
        v[i] = c;
    }
    o.b.extend_from_slice(&v);
    o.u8(w.opts.skill as u8);
    o.u8(w.opts.episode as u8);
    o.u8(w.opts.map as u8);
    for i in 0..4 {
        o.u8(w.playeringame[i] as u8);
    }
    o.u8((w.leveltime >> 16) as u8);
    o.u8((w.leveltime >> 8) as u8);
    o.u8(w.leveltime as u8);

    // players
    for i in 0..MAXPLAYERS {
        if !w.playeringame[i] {
            continue;
        }
        o.pad();
        let p = &w.players[i];
        o.i32(0);
        o.i32(p.playerstate as i32);
        o.u8(p.cmd.forwardmove as u8);
        o.u8(p.cmd.sidemove as u8);
        o.i16(p.cmd.angleturn as i32);
        o.i16(p.cmd.consistancy as i32);
        o.u8(p.cmd.chatchar);
        o.u8(p.cmd.buttons);
        o.i32(p.viewz);
        o.i32(p.viewheight);
        o.i32(p.deltaviewheight);
        o.i32(p.bob);
        o.i32(p.health);
        o.i32(p.armorpoints);
        o.i32(p.armortype);
        for k in 0..NUMPOWERS {
            o.i32(p.powers[k]);
        }
        for k in 0..NUMCARDS {
            o.i32(p.cards[k] as i32);
        }
        o.i32(p.backpack as i32);
        for k in 0..4 {
            o.i32(p.frags[k]);
        }
        o.i32(p.readyweapon as i32);
        o.i32(p.pendingweapon as i32);
        for k in 0..NUMWEAPONS {
            o.i32(p.weaponowned[k] as i32);
        }
        for k in 0..NUMAMMO {
            o.i32(p.ammo[k]);
        }
        for k in 0..NUMAMMO {
            o.i32(p.maxammo[k]);
        }
        o.i32(p.attackdown as i32);
        o.i32(p.usedown as i32);
        o.i32(p.cheats);
        o.i32(p.refire);
        o.i32(p.killcount);
        o.i32(p.itemcount);
        o.i32(p.secretcount);
        o.i32(p.possess_time); // 216: VARIANT §9
        o.i32(p.damagecount);
        o.i32(p.bonuscount);
        o.i32(p.possessdown as i32); // 228: VARIANT §9
        o.i32(p.extralight);
        o.i32(p.fixedcolormap);
        o.i32(p.colormap);
        for ps in &p.psprites {
            o.i32(ps.state.map(|s| s as i32).unwrap_or(0));
            o.i32(ps.tics);
            o.i32(ps.sx);
            o.i32(ps.sy);
        }
        o.i32(p.didsecret as i32);
    }

    // map
    for s in &w.level.sectors {
        o.i16(s.floorheight >> 16);
        o.i16(s.ceilingheight >> 16);
        o.i16(s.floorpic);
        o.i16(s.ceilingpic);
        o.i16(s.lightlevel);
        o.i16(s.special);
        o.i16(s.tag);
    }
    for l in &w.level.lines {
        o.i16(l.flags);
        o.i16(l.special);
        o.i16(l.tag);
        for k in 0..2 {
            if l.sidenum[k] == -1 {
                continue;
            }
            let sd = &w.level.sides[l.sidenum[k] as usize];
            o.i16(sd.textureoffset >> 16);
            o.i16(sd.rowoffset >> 16);
            o.i16(sd.toptexture);
            o.i16(sd.bottomtexture);
            o.i16(sd.midtexture);
        }
    }

    // objects
    for id in w.mobj_ids() {
        let m = &w.mobjs[id];
        o.u8(1);
        o.pad();
        o.b.extend_from_slice(&[0u8; 12]);
        o.i32(m.x);
        o.i32(m.y);
        o.i32(m.z);
        o.b.extend_from_slice(&[0u8; 8]);
        o.i32(m.angle as i32);
        o.i32(m.sprite);
        o.i32(m.frame);
        o.b.extend_from_slice(&[0u8; 20]);
        o.i32(m.radius);
        o.i32(m.height);
        o.i32(m.momx);
        o.i32(m.momy);
        o.i32(m.momz);
        o.i32(0);
        o.i32(m.typ as i32);
        o.i32(m.possessor.map(|p| p as i32 + 1).unwrap_or(0)); // 92: VARIANT §9
        o.i32(m.tics);
        o.i32(m.state as i32);
        o.i32(m.flags as i32);
        o.i32(m.health);
        o.i32(m.movedir);
        o.i32(m.movecount);
        o.i32(0);
        o.i32(m.reactiontime);
        o.i32(m.threshold);
        o.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
        o.i32(m.lastlook);
        let sp = m.spawnpoint;
        for v in [sp.x, sp.y, sp.angle, sp.typ, sp.options] {
            o.i16(v as i32);
        }
        o.i32(0);
    }
    o.u8(0);

    // movers
    for th in &w.thinkers {
        match th {
            Thinker::Ceiling(c) => {
                o.u8(0);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(!c.paused as i32);
                for v in [c.typ, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection] {
                    o.i32(v);
                }
            }
            Thinker::Door(d) => {
                o.u8(1);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(1);
                for v in [d.typ, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                    o.i32(v);
                }
            }
            Thinker::Floor(f) => {
                o.u8(2);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(1);
                for v in [f.typ, f.crush, f.sector as i32, f.direction, f.newspecial] {
                    o.i32(v);
                }
                o.i16(f.texture);
                o.i32(f.floordestheight);
                o.i32(f.speed);
            }
            Thinker::Plat(p) => {
                if p.paused {
                    continue;
                }
                o.u8(3);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(1);
                for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush, p.tag, p.typ] {
                    o.i32(v);
                }
            }
            Thinker::Flash(f) => {
                o.u8(4);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(1);
                for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] {
                    o.i32(v);
                }
            }
            Thinker::Strobe(f) => {
                o.u8(5);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(1);
                for v in [f.sector as i32, f.count, f.minlight, f.maxlight, f.darktime, f.brighttime] {
                    o.i32(v);
                }
            }
            Thinker::Glow(g) => {
                o.u8(6);
                o.pad();
                o.b.extend_from_slice(&[0u8; 8]);
                o.i32(1);
                for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] {
                    o.i32(v);
                }
            }
            _ => {}
        }
    }
    o.u8(7);
    o.u8(0x1d);
    o.b
}

pub struct SaveHeader {
    pub skill: i32,
    pub episode: i32,
    pub map: i32,
    pub playeringame: [bool; 4],
}

/// Read and check the header (ch12 §6.1 step 2). None: wrong version, nothing happens.
pub fn read_header(data: &[u8]) -> Option<SaveHeader> {
    if data.len() < 50 {
        return None;
    }
    let vt = &data[24..40];
    let end = vt.iter().position(|&c| c == 0).unwrap_or(16);
    if &vt[..end] != b"version 109" {
        return None;
    }
    Some(SaveHeader {
        skill: data[40] as i32,
        episode: data[41] as i32,
        map: data[42] as i32,
        playeringame: [data[43] != 0, data[44] != 0, data[45] != 0, data[46] != 0],
    })
}

/// Steps 5–10 of ch12 §6.1, after the new game was started.
pub fn apply(w: &mut World, data: &[u8]) {
    let mut r = In { b: data, p: 47 };
    let lt = ((r.u8() as i32) << 16) | ((r.u8() as i32) << 8) | r.u8() as i32;
    w.leveltime = lt;
    // players
    for i in 0..MAXPLAYERS {
        if !w.playeringame[i] {
            continue;
        }
        r.pad();
        let p = &mut w.players[i];
        r.i32();
        p.playerstate = match r.i32() {
            0 => PlayerState::Live,
            1 => PlayerState::Dead,
            _ => PlayerState::Reborn,
        };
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
        for k in 0..4 {
            p.frags[k] = r.i32();
        }
        p.readyweapon = r.i32() as usize;
        p.pendingweapon = r.i32() as usize;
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
        p.possess_time = r.i32();
        p.damagecount = r.i32();
        p.bonuscount = r.i32();
        p.possessdown = r.i32() != 0;
        p.extralight = r.i32();
        p.fixedcolormap = r.i32();
        p.colormap = r.i32();
        for k in 0..2 {
            let s = r.i32();
            p.psprites[k].state = if s == 0 { None } else { Some(s as usize) };
            p.psprites[k].tics = r.i32();
            p.psprites[k].sx = r.i32();
            p.psprites[k].sy = r.i32();
        }
        p.didsecret = r.i32() != 0;
        p.mo = None;
        p.attacker = None;
        p.message = None;
        p.host = None;
    }
    // map
    for s in 0..w.level.sectors.len() {
        let sec = &mut w.level.sectors[s];
        sec.floorheight = r.i16() << 16;
        sec.ceilingheight = r.i16() << 16;
        sec.floorpic = r.i16();
        sec.ceilingpic = r.i16();
        sec.lightlevel = r.i16();
        sec.special = r.i16();
        sec.tag = r.i16();
        sec.specialdata = None;
        sec.soundtarget = None;
        sec.soundtraversed = 0;
    }
    for l in 0..w.level.lines.len() {
        let line = &mut w.level.lines[l];
        line.flags = r.i16();
        line.special = r.i16();
        line.tag = r.i16();
        let sides = line.sidenum;
        for k in 0..2 {
            if sides[k] == -1 {
                continue;
            }
            let sd = &mut w.level.sides[sides[k] as usize];
            sd.textureoffset = r.i16() << 16;
            sd.rowoffset = r.i16() << 16;
            sd.toptexture = r.i16();
            sd.bottomtexture = r.i16();
            sd.midtexture = r.i16();
        }
    }
    // objects: remove those of the fresh level (ordinary removal)
    for id in w.mobj_ids() {
        mobj::remove_mobj(w, id);
    }
    for t in w.thinkers.iter_mut() {
        if !matches!(t, Thinker::Mobj(_)) {
            *t = Thinker::Removed;
        }
    }
    spec::clear_active_lists(w);
    let mut marked: [Option<MobjId>; MAXPLAYERS] = [None; MAXPLAYERS];
    loop {
        let k = r.u8();
        if k == 0 {
            break;
        }
        if k != 1 {
            fatal(&format!("Unknown tclass {k} in savegame"));
        }
        r.pad();
        let st = r.p;
        let mut m = Mobj::default();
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
        r.i32();
        m.typ = r.i32() as usize;
        let poss = r.i32();
        m.tics = r.i32();
        m.state = r.i32() as usize;
        m.flags = r.i32() as u32;
        m.health = r.i32();
        m.movedir = r.i32();
        m.movecount = r.i32();
        r.i32();
        m.reactiontime = r.i32();
        m.threshold = r.i32();
        let pl = r.i32();
        m.lastlook = r.i32();
        m.spawnpoint.x = r.i16() as i16;
        m.spawnpoint.y = r.i16() as i16;
        m.spawnpoint.angle = r.i16() as i16;
        m.spawnpoint.typ = r.i16() as i16;
        m.spawnpoint.options = r.i16() as i16;
        r.i32();
        debug_assert_eq!(r.p - st, 154);
        m.player = if pl > 0 { Some((pl - 1) as usize) } else { None };
        m.target = None;
        m.tracer = None;
        let id = w.mobjs.len();
        w.mobjs.push(m);
        w.thinkers.push(Thinker::Mobj(id));
        maputl::set_thing_position(w, id);
        let ss = w.mobjs[id].subsector;
        let sec = w.level.subsectors[ss].sector;
        w.mobjs[id].floorz = w.level.sectors[sec].floorheight;
        w.mobjs[id].ceilingz = w.level.sectors[sec].ceilingheight;
        if let Some(p) = w.mobjs[id].player {
            w.players[p].mo = Some(id);
        }
        if poss > 0 && (poss as usize) <= MAXPLAYERS {
            marked[(poss - 1) as usize] = Some(id);
        }
    }
    // VARIANT §9: hosts
    for p in 0..MAXPLAYERS {
        if w.players[p].possess_time != 0 {
            match marked[p] {
                Some(id) => {
                    w.players[p].host = Some(id);
                    w.mobjs[id].possessor = Some(p);
                }
                None => w.players[p].possess_time = 0,
            }
        }
    }
    // movers
    loop {
        let k = r.u8();
        if k == 7 {
            break;
        }
        r.pad();
        r.skip(8);
        let running = r.i32() != 0;
        match k {
            0 => {
                let mut c = Ceiling::default();
                c.typ = r.i32();
                c.sector = r.i32() as usize;
                c.bottomheight = r.i32();
                c.topheight = r.i32();
                c.speed = r.i32();
                c.crush = r.i32();
                c.direction = r.i32();
                c.tag = r.i32();
                c.olddirection = r.i32();
                c.paused = !running;
                let sec = c.sector;
                let idx = w.add_thinker(Thinker::Ceiling(c));
                w.level.sectors[sec].specialdata = Some(idx);
                spec::add_active_ceiling(w, idx);
            }
            1 => {
                let mut d = Door::default();
                d.typ = r.i32();
                d.sector = r.i32() as usize;
                d.topheight = r.i32();
                d.speed = r.i32();
                d.direction = r.i32();
                d.topwait = r.i32();
                d.topcountdown = r.i32();
                let sec = d.sector;
                let idx = w.add_thinker(Thinker::Door(d));
                w.level.sectors[sec].specialdata = Some(idx);
            }
            2 => {
                let mut f = Floor::default();
                f.typ = r.i32();
                f.crush = r.i32();
                f.sector = r.i32() as usize;
                f.direction = r.i32();
                f.newspecial = r.i32();
                f.texture = r.i16();
                f.floordestheight = r.i32();
                f.speed = r.i32();
                let sec = f.sector;
                let idx = w.add_thinker(Thinker::Floor(f));
                w.level.sectors[sec].specialdata = Some(idx);
            }
            3 => {
                let mut p = Plat::default();
                p.sector = r.i32() as usize;
                p.speed = r.i32();
                p.low = r.i32();
                p.high = r.i32();
                p.wait = r.i32();
                p.count = r.i32();
                p.status = r.i32();
                p.oldstatus = r.i32();
                p.crush = r.i32();
                p.tag = r.i32();
                p.typ = r.i32();
                p.paused = !running;
                let sec = p.sector;
                let idx = w.add_thinker(Thinker::Plat(p));
                w.level.sectors[sec].specialdata = Some(idx);
                spec::add_active_plat(w, idx);
            }
            4 => {
                let mut f = LightFlash::default();
                f.sector = r.i32() as usize;
                f.count = r.i32();
                f.maxlight = r.i32();
                f.minlight = r.i32();
                f.maxtime = r.i32();
                f.mintime = r.i32();
                w.add_thinker(Thinker::Flash(f));
            }
            5 => {
                let mut f = Strobe::default();
                f.sector = r.i32() as usize;
                f.count = r.i32();
                f.minlight = r.i32();
                f.maxlight = r.i32();
                f.darktime = r.i32();
                f.brighttime = r.i32();
                w.add_thinker(Thinker::Strobe(f));
            }
            6 => {
                let mut g = Glow::default();
                g.sector = r.i32() as usize;
                g.minlight = r.i32();
                g.maxlight = r.i32();
                g.direction = r.i32();
                w.add_thinker(Thinker::Glow(g));
            }
            _ => fatal(&format!("P_UnarchiveSpecials: Unknown tclass {k} in savegame")),
        }
    }
    if r.u8() != 0x1d {
        fatal("Bad savegame");
    }
}
