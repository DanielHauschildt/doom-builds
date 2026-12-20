//! Saved games (chapter 12 §4-§6).
use super::*;
use crate::game::level::MapThing;

const SAVEGAMESIZE: usize = 0x2C000;
const PLAT_IN_STASIS: i32 = 3;

fn version_text(v: GameVersion) -> String {
    let n = match v {
        GameVersion::V1666 => 106,
        GameVersion::V17 => 107,
        GameVersion::V18 => 108,
        _ => 109,
    };
    format!("version {}", n)
}

struct Out {
    b: Vec<u8>,
}
impl Out {
    fn pad(&mut self) {
        while self.b.len() % 4 != 0 {
            self.b.push(0);
        }
    }
    fn u8(&mut self, v: u8) {
        self.b.push(v);
    }
    fn i16(&mut self, v: i32) {
        self.b.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.b.extend_from_slice(&v.to_le_bytes());
    }
    fn zeros(&mut self, n: usize) {
        self.b.extend(std::iter::repeat(0).take(n));
    }
}

struct In<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> In<'a> {
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
    fn u8(&mut self) -> u8 {
        let v = *self.b.get(self.p).unwrap_or_else(|| fatal("Bad savegame"));
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        let v = i16::from_le_bytes([self.u8(), self.u8()]);
        v as i32
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes([self.u8(), self.u8(), self.u8(), self.u8()])
    }
    fn skip(&mut self, n: usize) {
        self.p += n;
    }
}

impl Game {
    /// G_DoSaveGame (§4.2)
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.savegame_path(self.savegameslot);
        let mut o = Out { b: Vec::new() };
        let mut desc = self.savedescription.as_bytes().to_vec();
        desc.resize(24, 0);
        o.b.extend_from_slice(&desc);
        let mut v = version_text(self.version).into_bytes();
        v.resize(16, 0);
        o.b.extend_from_slice(&v);
        o.u8(self.gameskill as u8);
        o.u8(self.gameepisode as u8);
        o.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            o.u8(self.playeringame[i] as u8);
        }
        o.u8((self.leveltime >> 16) as u8);
        o.u8((self.leveltime >> 8) as u8);
        o.u8(self.leveltime as u8);
        self.archive_players(&mut o);
        self.archive_world(&mut o);
        self.archive_thinkers(&mut o);
        self.archive_specials(&mut o);
        o.u8(0x1d);
        if o.b.len() > SAVEGAMESIZE {
            fatal("Savegame buffer overrun");
        }
        let _ = std::fs::write(&path, &o.b);
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.message(cp, self.text("game saved"));
    }

    fn archive_players(&self, o: &mut Out) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            o.pad();
            let p = &self.players[i];
            let start = o.b.len();
            o.i32(0);
            o.i32(match p.playerstate {
                PlayerState::Live => 0,
                PlayerState::Dead => 1,
                PlayerState::Reborn => 2,
            });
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
            for k in 0..MAXPLAYERS {
                o.i32(p.frags[k]);
            }
            o.i32(p.readyweapon);
            o.i32(p.pendingweapon);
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
            o.i32(0);
            o.i32(p.damagecount);
            o.i32(p.bonuscount);
            o.i32(0);
            o.i32(p.extralight);
            o.i32(p.fixedcolormap);
            o.i32(p.colormap);
            for k in 0..2 {
                let s = &p.psprites[k];
                o.i32(s.state);
                o.i32(s.tics);
                o.i32(s.sx);
                o.i32(s.sy);
            }
            o.i32(p.didsecret as i32);
            debug_assert_eq!(o.b.len() - start, 280);
        }
    }

    fn archive_world(&self, o: &mut Out) {
        for s in &self.lvl.sectors[..self.lvl.numsectors] {
            o.i16(s.floorheight >> FRACBITS);
            o.i16(s.ceilingheight >> FRACBITS);
            o.i16(s.floorpic);
            o.i16(s.ceilingpic);
            o.i16(s.lightlevel);
            o.i16(s.special);
            o.i16(s.tag);
        }
        for l in &self.lvl.lines {
            o.i16(l.flags);
            o.i16(l.special);
            o.i16(l.tag);
            for k in 0..2 {
                if l.sidenum[k] == -1 {
                    continue;
                }
                let si = &self.lvl.sides[l.sidenum[k] as usize];
                o.i16(si.textureoffset >> FRACBITS);
                o.i16(si.rowoffset >> FRACBITS);
                o.i16(si.toptexture);
                o.i16(si.bottomtexture);
                o.i16(si.midtexture);
            }
        }
    }

    fn archive_thinkers(&self, o: &mut Out) {
        for t in &self.thinkers {
            let Thinker::Mobj(id) = t else { continue };
            let m = &self.mobjs[*id];
            o.u8(1);
            o.pad();
            o.zeros(12);
            o.i32(m.x);
            o.i32(m.y);
            o.i32(m.z);
            o.zeros(8);
            o.i32(m.angle as i32);
            o.i32(m.sprite);
            o.i32(m.frame);
            o.zeros(20);
            o.i32(m.radius);
            o.i32(m.height);
            o.i32(m.momx);
            o.i32(m.momy);
            o.i32(m.momz);
            o.i32(0);
            o.i32(m.ty as i32);
            o.i32(0);
            o.i32(m.tics);
            o.i32(m.state);
            o.i32(m.flags);
            o.i32(m.health);
            o.i32(m.movedir);
            o.i32(m.movecount);
            o.i32(0);
            o.i32(m.reactiontime);
            o.i32(m.threshold);
            o.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            o.i32(m.lastlook);
            let sp = &m.spawnpoint;
            o.i16(sp.x as i32);
            o.i16(sp.y as i32);
            o.i16(sp.angle as i32);
            o.i16(sp.ty as i32);
            o.i16(sp.options as i32);
            o.i32(0);
        }
        o.u8(0);
    }

    fn archive_specials(&self, o: &mut Out) {
        for t in &self.thinkers {
            match t {
                Thinker::Ceiling(c) => {
                    o.u8(0);
                    o.pad();
                    o.zeros(8);
                    o.i32((c.direction != 0) as i32);
                    for v in [c.ty, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag,
                        c.olddirection]
                    {
                        o.i32(v);
                    }
                }
                Thinker::Door(d) => {
                    o.u8(1);
                    o.pad();
                    o.zeros(8);
                    o.i32(1);
                    for v in [d.ty, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                        o.i32(v);
                    }
                }
                Thinker::Floor(f) => {
                    o.u8(2);
                    o.pad();
                    o.zeros(8);
                    o.i32(1);
                    for v in [f.ty, f.crush, f.sector as i32, f.direction, f.newspecial] {
                        o.i32(v);
                    }
                    o.i16(f.texture);
                    o.i32(f.floordestheight);
                    o.i32(f.speed);
                }
                Thinker::Plat(p) => {
                    if p.status == PLAT_IN_STASIS {
                        continue;
                    }
                    o.u8(3);
                    o.pad();
                    o.zeros(8);
                    o.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush,
                        p.tag, p.ty]
                    {
                        o.i32(v);
                    }
                }
                Thinker::Flash(l) => {
                    o.u8(4);
                    o.pad();
                    o.zeros(8);
                    o.i32(1);
                    for v in [l.sector as i32, l.count, l.maxlight, l.minlight, l.maxtime, l.mintime] {
                        o.i32(v);
                    }
                }
                Thinker::Strobe(s) => {
                    o.u8(5);
                    o.pad();
                    o.zeros(8);
                    o.i32(1);
                    for v in [s.sector as i32, s.count, s.minlight, s.maxlight, s.darktime, s.brighttime] {
                        o.i32(v);
                    }
                }
                Thinker::Glow(g) => {
                    o.u8(6);
                    o.pad();
                    o.zeros(8);
                    o.i32(1);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] {
                        o.i32(v);
                    }
                }
                _ => {}
            }
        }
        o.u8(7);
    }

    /// G_DoLoadGame (§6.1)
    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.savegame_path(self.loadgameslot);
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(_) => fatal(&format!("Couldn't read file {}", path)),
        };
        if data.len() < 50 {
            return;
        }
        let mut vt = version_text(self.version).into_bytes();
        vt.resize(16, 0);
        if data[24..40] != vt[..] {
            return;
        }
        let mut r = In { b: &data, p: 40 };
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
        self.leveltime = (a << 16) + (b << 8) + c;
        self.unarchive_players(&mut r);
        self.unarchive_world(&mut r);
        self.unarchive_thinkers(&mut r);
        self.unarchive_specials(&mut r);
        if r.u8() != 0x1d {
            fatal("Bad savegame");
        }
        self.sr_mark_loaded();
    }

    fn unarchive_players(&mut self, r: &mut In) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let mut p = Player::default();
            r.skip(4);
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
            p.damagecount = r.i32();
            p.bonuscount = r.i32();
            r.skip(4);
            p.extralight = r.i32();
            p.fixedcolormap = r.i32();
            p.colormap = r.i32();
            for k in 0..2 {
                p.psprites[k].state = r.i32();
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            p.mo = None;
            p.attacker = None;
            p.message = None;
            self.players[i] = p;
        }
    }

    fn unarchive_world(&mut self, r: &mut In) {
        for s in 0..self.lvl.numsectors {
            let sec = &mut self.lvl.sectors[s];
            sec.floorheight = r.i16() << FRACBITS;
            sec.ceilingheight = r.i16() << FRACBITS;
            sec.floorpic = r.i16();
            sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16();
            sec.special = r.i16();
            sec.tag = r.i16();
            sec.specialdata = None;
            sec.soundtarget = None;
            sec.soundtraversed = 0;
        }
        for l in 0..self.lvl.lines.len() {
            let li = &mut self.lvl.lines[l];
            li.flags = r.i16();
            li.special = r.i16();
            li.tag = r.i16();
            let sn = li.sidenum;
            for k in 0..2 {
                if sn[k] == -1 {
                    continue;
                }
                let si = &mut self.lvl.sides[sn[k] as usize];
                si.textureoffset = r.i16() << FRACBITS;
                si.rowoffset = r.i16() << FRACBITS;
                si.toptexture = r.i16();
                si.bottomtexture = r.i16();
                si.midtexture = r.i16();
            }
        }
    }

    fn unarchive_thinkers(&mut self, r: &mut In) {
        // remove everything of the fresh level
        let n = self.thinkers.len();
        for i in 0..n {
            match self.thinkers[i] {
                Thinker::Mobj(id) => self.remove_mobj(id),
                Thinker::Removed => {}
                _ => self.thinkers[i] = Thinker::Removed,
            }
        }
        for a in self.activeceilings.iter_mut() {
            *a = None;
        }
        for a in self.activeplats.iter_mut() {
            *a = None;
        }
        loop {
            let kind = r.u8();
            match kind {
                0 => break,
                1 => {}
                _ => fatal(&format!("Unknown tclass {} in savegame", kind)),
            }
            r.pad();
            r.skip(12);
            let mut m = Mobj { bcell: -1, ..Default::default() };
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
            m.ty = r.i32().max(0) as usize;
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
            m.lastlook = r.i32();
            m.spawnpoint = MapThing {
                x: r.i16() as i16,
                y: r.i16() as i16,
                angle: r.i16() as i16,
                ty: r.i16() as i16,
                options: r.i16() as i16,
            };
            r.skip(4);
            m.target = None;
            m.tracer = None;
            if pl > 0 {
                m.player = Some((pl - 1) as usize);
            }
            let id = self.mobjs.len();
            self.mobjs.push(m);
            if pl > 0 {
                self.players[(pl - 1) as usize].mo = Some(id);
            }
            self.set_thing_position(id);
            let sec = self.lvl.subsectors[self.mobjs[id].subsector].sector;
            self.mobjs[id].floorz = self.lvl.sectors[sec].floorheight;
            self.mobjs[id].ceilingz = self.lvl.sectors[sec].ceilingheight;
            let t = self.add_thinker(Thinker::Mobj(id));
            self.mobjs[id].thinker = t;
        }
    }

    fn unarchive_specials(&mut self, r: &mut In) {
        loop {
            let kind = r.u8();
            if kind == 7 {
                break;
            }
            if kind > 6 {
                fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", kind));
            }
            r.pad();
            r.skip(8);
            let running = r.i32();
            let _ = running;
            match kind {
                0 => {
                    let c = Ceiling {
                        ty: r.i32(),
                        sector: r.i32() as usize,
                        bottomheight: r.i32(),
                        topheight: r.i32(),
                        speed: r.i32(),
                        crush: r.i32(),
                        direction: r.i32(),
                        tag: r.i32(),
                        olddirection: r.i32(),
                    };
                    let sec = c.sector;
                    let ti = self.add_thinker(Thinker::Ceiling(c));
                    self.lvl.sectors[sec].specialdata = Some(ti);
                    self.add_active_ceiling(ti);
                }
                1 => {
                    let d = Door {
                        ty: r.i32(),
                        sector: r.i32() as usize,
                        topheight: r.i32(),
                        speed: r.i32(),
                        direction: r.i32(),
                        topwait: r.i32(),
                        topcountdown: r.i32(),
                    };
                    let sec = d.sector;
                    let ti = self.add_thinker(Thinker::Door(d));
                    self.lvl.sectors[sec].specialdata = Some(ti);
                }
                2 => {
                    let ty = r.i32();
                    let crush = r.i32();
                    let sector = r.i32() as usize;
                    let direction = r.i32();
                    let newspecial = r.i32();
                    let texture = r.i16();
                    let floordestheight = r.i32();
                    let speed = r.i32();
                    let f = Floor { ty, crush, sector, direction, newspecial, texture, floordestheight, speed };
                    let ti = self.add_thinker(Thinker::Floor(f));
                    self.lvl.sectors[sector].specialdata = Some(ti);
                }
                3 => {
                    let p = Plat {
                        sector: r.i32() as usize,
                        speed: r.i32(),
                        low: r.i32(),
                        high: r.i32(),
                        wait: r.i32(),
                        count: r.i32(),
                        status: r.i32(),
                        oldstatus: r.i32(),
                        crush: r.i32(),
                        tag: r.i32(),
                        ty: r.i32(),
                    };
                    let sec = p.sector;
                    let ti = self.add_thinker(Thinker::Plat(p));
                    self.lvl.sectors[sec].specialdata = Some(ti);
                    self.add_active_plat(ti);
                }
                4 => {
                    let l = LightFlash {
                        sector: r.i32() as usize,
                        count: r.i32(),
                        maxlight: r.i32(),
                        minlight: r.i32(),
                        maxtime: r.i32(),
                        mintime: r.i32(),
                    };
                    self.add_thinker(Thinker::Flash(l));
                }
                5 => {
                    let s = Strobe {
                        sector: r.i32() as usize,
                        count: r.i32(),
                        minlight: r.i32(),
                        maxlight: r.i32(),
                        darktime: r.i32(),
                        brighttime: r.i32(),
                    };
                    self.add_thinker(Thinker::Strobe(s));
                }
                _ => {
                    let g = Glow { sector: r.i32() as usize, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() };
                    self.add_thinker(Thinker::Glow(g));
                }
            }
        }
    }
}
