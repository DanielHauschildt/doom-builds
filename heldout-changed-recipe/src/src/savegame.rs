// Saved games (chapter 12 §4-6).
use crate::fixed::*;
use crate::game::*;

const SAVESTRINGSIZE: usize = 24;
const VERSIONSIZE: usize = 16;
const SAVEGAMESIZE: usize = 0x2C000;
const VERSION_TEXT: &str = "version 109";

const TC_END: u8 = 0;
const TC_MOBJ: u8 = 1;
const TC_CEILING: u8 = 0;
const TC_DOOR: u8 = 1;
const TC_FLOOR: u8 = 2;
const TC_PLAT: u8 = 3;
const TC_FLASH: u8 = 4;
const TC_STROBE: u8 = 5;
const TC_GLOW: u8 = 6;
const TC_ENDSPECIALS: u8 = 7;

/// Lift phase "in stasis" (paused), chapter 08.
const PLAT_IN_STASIS: i32 = 3;

struct Writer {
    buf: Vec<u8>,
}

impl Writer {
    fn u8(&mut self, v: u8) { self.buf.push(v); }
    fn i16(&mut self, v: i32) { self.buf.extend_from_slice(&(v as i16).to_le_bytes()); }
    fn i32(&mut self, v: i32) { self.buf.extend_from_slice(&v.to_le_bytes()); }
    fn b(&mut self, v: bool) { self.i32(v as i32); }
    fn zeros(&mut self, n: usize) { self.buf.resize(self.buf.len() + n, 0); }
    fn pad(&mut self) {
        while self.buf.len() % 4 != 0 {
            self.buf.push(0);
        }
    }
    fn text(&mut self, s: &str, size: usize) {
        let b = s.as_bytes();
        let n = b.len().min(size);
        self.buf.extend_from_slice(&b[..n]);
        self.zeros(size - n);
    }
}

struct Reader<'a> {
    buf: &'a [u8],
    pos: usize,
}

fn bad() -> ! { crate::fatal("Bad savegame") }

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> &'a [u8] {
        if self.pos + n > self.buf.len() {
            bad();
        }
        let s = &self.buf[self.pos..self.pos + n];
        self.pos += n;
        s
    }
    fn u8(&mut self) -> u8 { self.bytes(1)[0] }
    fn i16(&mut self) -> i32 {
        let b = self.bytes(2);
        i16::from_le_bytes([b[0], b[1]]) as i32
    }
    fn i32(&mut self) -> i32 {
        let b = self.bytes(4);
        i32::from_le_bytes([b[0], b[1], b[2], b[3]])
    }
    fn b(&mut self) -> bool { self.i32() != 0 }
    fn skip(&mut self, n: usize) { self.bytes(n); }
    fn pad(&mut self) {
        while self.pos % 4 != 0 {
            self.pos += 1;
        }
    }
}

impl Game {
    pub fn savegame_path(&self, slot: i32) -> std::path::PathBuf {
        let dir = if self.savedir.is_empty() { "." } else { self.savedir.as_str() };
        std::path::Path::new(dir).join(format!("doomsav{}.dsg", slot))
    }

    // ---------- §4.2 / §5 ----------
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.savegame_path(self.savegameslot);
        let mut w = Writer { buf: Vec::with_capacity(0x10000) };
        // §5.1 header
        let desc = self.savedescription.clone();
        w.text(&desc, SAVESTRINGSIZE);
        w.text(VERSION_TEXT, VERSIONSIZE);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.u8(self.playeringame[i] as u8);
        }
        w.u8((self.leveltime >> 16) as u8);
        w.u8((self.leveltime >> 8) as u8);
        w.u8(self.leveltime as u8);
        self.archive_players(&mut w);
        self.archive_world(&mut w);
        self.archive_thinkers(&mut w);
        self.archive_specials(&mut w);
        w.u8(0x1d);
        if w.buf.len() > SAVEGAMESIZE {
            crate::fatal("Savegame buffer overrun");
        }
        if let Err(e) = std::fs::write(&path, &w.buf) {
            eprintln!("could not write {}: {}", path.display(), e);
        }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("game saved"));
    }

    // §5.2
    fn archive_players(&self, w: &mut Writer) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i32(0); // body
            w.i32(p.playerstate as i32);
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
            for v in p.powers {
                w.i32(v);
            }
            for v in p.cards {
                w.b(v);
            }
            w.b(p.backpack);
            for v in p.frags {
                w.i32(v);
            }
            w.i32(p.readyweapon);
            w.i32(p.pendingweapon);
            for v in p.weaponowned {
                w.b(v);
            }
            for v in p.ammo {
                w.i32(v);
            }
            for v in p.maxammo {
                w.i32(v);
            }
            w.b(p.attackdown);
            w.b(p.usedown);
            w.i32(p.cheats);
            w.i32(p.refire);
            w.i32(p.killcount);
            w.i32(p.itemcount);
            w.i32(p.secretcount);
            w.i32(0); // message
            w.i32(p.damagecount);
            w.i32(p.bonuscount);
            w.i32(0); // attacker
            w.i32(p.extralight);
            w.i32(p.fixedcolormap);
            w.i32(p.colormap);
            // Spec ambiguity: §5.1 says "-1 for an empty weapon or flash picture",
            // §5.2 says "State 0 means none". The original stores the null pointer
            // as 0 (and state 0 is the null state), so we follow §5.2: 0 = none.
            for ps in p.psprites {
                w.i32(ps.state);
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.b(p.didsecret);
        }
    }

    // §5.3
    fn archive_world(&self, w: &mut Writer) {
        for s in &self.lvl.sectors[..self.lvl.numsectors] {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for l in &self.lvl.lines {
            w.i16(l.flags);
            w.i16(l.special);
            w.i16(l.tag);
            for j in 0..2 {
                if l.sidenum[j] < 0 {
                    continue;
                }
                let si = &self.lvl.sides[l.sidenum[j] as usize];
                w.i16(si.textureoffset >> FRACBITS);
                w.i16(si.rowoffset >> FRACBITS);
                w.i16(si.toptexture);
                w.i16(si.bottomtexture);
                w.i16(si.midtexture);
            }
        }
    }

    // §5.4
    fn archive_thinkers(&self, w: &mut Writer) {
        for t in &self.thinkers {
            let Thinker::Mobj(id) = *t else { continue };
            let m = &self.mobjs[id];
            if m.removed {
                continue;
            }
            w.u8(TC_MOBJ);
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
            w.i32(m.type_ as i32);
            w.i32(0);
            w.i32(m.tics);
            w.i32(m.state);
            w.i32(m.flags);
            w.i32(m.health);
            w.i32(m.movedir);
            w.i32(m.movecount);
            w.i32(0); // target
            w.i32(m.reactiontime);
            w.i32(m.threshold);
            w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(m.lastlook);
            let sp = m.spawnpoint;
            w.i16(sp.x as i32);
            w.i16(sp.y as i32);
            w.i16(sp.angle as i32);
            w.i16(sp.type_ as i32);
            w.i16(sp.options as i32);
            w.i32(0); // tracer
        }
        w.u8(TC_END);
    }

    // §5.5
    fn archive_specials(&self, w: &mut Writer) {
        for t in &self.thinkers {
            let Thinker::Mover(id) = *t else { continue };
            let mv = &self.movers[id];
            if mv.removed {
                continue;
            }
            match &mv.kind {
                MoverKind::Ceiling(c) => {
                    // A paused ceiling (direction 0) is stored with 0 at offset 8.
                    w.u8(TC_CEILING);
                    w.pad();
                    w.zeros(8);
                    w.i32((c.direction != 0) as i32);
                    w.i32(c.type_);
                    w.i32(c.sector as i32);
                    w.i32(c.bottomheight);
                    w.i32(c.topheight);
                    w.i32(c.speed);
                    w.i32(c.crush);
                    w.i32(c.direction);
                    w.i32(c.tag);
                    w.i32(c.olddirection);
                }
                MoverKind::Door(d) => {
                    w.u8(TC_DOOR);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(d.type_);
                    w.i32(d.sector as i32);
                    w.i32(d.topheight);
                    w.i32(d.speed);
                    w.i32(d.direction);
                    w.i32(d.topwait);
                    w.i32(d.topcountdown);
                }
                MoverKind::Floor(f) => {
                    w.u8(TC_FLOOR);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(f.type_);
                    w.i32(f.crush);
                    w.i32(f.sector as i32);
                    w.i32(f.direction);
                    w.i32(f.newspecial);
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                MoverKind::Plat(p) => {
                    // Paused lifts are not stored (original mistake, §5.5).
                    if p.status == PLAT_IN_STASIS {
                        continue;
                    }
                    w.u8(TC_PLAT);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(p.sector as i32);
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
                MoverKind::Flash(f) => {
                    w.u8(TC_FLASH);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(f.sector as i32);
                    w.i32(f.count);
                    w.i32(f.maxlight);
                    w.i32(f.minlight);
                    w.i32(f.maxtime);
                    w.i32(f.mintime);
                }
                MoverKind::Strobe(s) => {
                    w.u8(TC_STROBE);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(s.sector as i32);
                    w.i32(s.count);
                    w.i32(s.minlight);
                    w.i32(s.maxlight);
                    w.i32(s.darktime);
                    w.i32(s.brighttime);
                }
                MoverKind::Glow(g) => {
                    w.u8(TC_GLOW);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    w.i32(g.sector as i32);
                    w.i32(g.minlight);
                    w.i32(g.maxlight);
                    w.i32(g.direction);
                }
                // Fire flickers are not stored (original mistake, §5.5).
                MoverKind::Fire(_) => {}
            }
        }
        w.u8(TC_ENDSPECIALS);
    }

    // ---------- §6.1 ----------
    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.savegame_path(self.pending_load_slot);
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(_) => crate::fatal(&format!("Couldn't read file {}", path.display())),
        };
        // 2. version
        if data.len() < SAVESTRINGSIZE + VERSIONSIZE {
            return;
        }
        // compared as a text ending with a zero byte, like the original strcmp
        let vfield = &data[SAVESTRINGSIZE..SAVESTRINGSIZE + VERSIONSIZE];
        let vlen = vfield.iter().position(|&c| c == 0).unwrap_or(VERSIONSIZE);
        if &vfield[..vlen] != VERSION_TEXT.as_bytes() {
            return;
        }
        let mut r = Reader { buf: &data, pos: SAVESTRINGSIZE + VERSIONSIZE };
        // 3. skill, episode, map, players in the game
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.u8() != 0;
        }
        // 4. new game; the skill of the file is already in force (§6.2 fast monsters)
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        // ch12 §6.2: the Icon of Sin doesn't know its spots after loading
        self.braintargets.clear();
        self.braintargeton = 0;
        // 5. level clock
        let a = r.u8() as i32;
        let b = r.u8() as i32;
        let c = r.u8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        // 6.-9.
        self.unarchive_players(&mut r);
        self.unarchive_world(&mut r);
        self.unarchive_thinkers(&mut r);
        self.unarchive_specials(&mut r);
        // 10.
        if r.u8() != 0x1d {
            bad();
        }
    }

    fn unarchive_players(&mut self, r: &mut Reader) {
        let nstates = self.info.states.len() as i32;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let p = &mut self.players[i];
            r.skip(4);
            p.mo = None;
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
            for v in p.powers.iter_mut() {
                *v = r.i32();
            }
            for v in p.cards.iter_mut() {
                *v = r.b();
            }
            p.backpack = r.b();
            for v in p.frags.iter_mut() {
                *v = r.i32();
            }
            p.readyweapon = r.i32();
            p.pendingweapon = r.i32();
            for v in p.weaponowned.iter_mut() {
                *v = r.b();
            }
            for v in p.ammo.iter_mut() {
                *v = r.i32();
            }
            for v in p.maxammo.iter_mut() {
                *v = r.i32();
            }
            p.attackdown = r.b();
            p.usedown = r.b();
            p.cheats = r.i32();
            p.refire = r.i32();
            p.killcount = r.i32();
            p.itemcount = r.i32();
            p.secretcount = r.i32();
            r.skip(4);
            p.message = None;
            p.damagecount = r.i32();
            p.bonuscount = r.i32();
            r.skip(4);
            p.attacker = None;
            p.extralight = r.i32();
            p.fixedcolormap = r.i32();
            p.colormap = r.i32();
            for ps in p.psprites.iter_mut() {
                let st = r.i32();
                // 0 (or anything outside the table, e.g. -1) means no picture
                ps.state = if st > 0 && st < nstates { st } else { 0 };
                ps.tics = r.i32();
                ps.sx = r.i32();
                ps.sy = r.i32();
            }
            p.didsecret = r.b();
        }
    }

    fn unarchive_world(&mut self, r: &mut Reader) {
        for i in 0..self.lvl.numsectors {
            let fh = r.i16();
            let ch = r.i16();
            let fp = r.i16();
            let cp = r.i16();
            let light = r.i16();
            let special = r.i16();
            let tag = r.i16();
            let s = &mut self.lvl.sectors[i];
            s.floorheight = fh << FRACBITS;
            s.ceilingheight = ch << FRACBITS;
            s.floorpic = fp;
            s.ceilingpic = cp;
            s.lightlevel = light;
            s.special = special;
            s.tag = tag;
            s.specialdata = None;
            s.soundtarget = None;
            s.soundtraversed = 0;
        }
        for i in 0..self.lvl.lines.len() {
            let flags = r.i16();
            let special = r.i16();
            let tag = r.i16();
            let sidenum = {
                let l = &mut self.lvl.lines[i];
                l.flags = flags;
                l.special = special;
                l.tag = tag;
                l.sidenum
            };
            for sn in sidenum {
                if sn < 0 {
                    continue;
                }
                let tx = r.i16();
                let ty = r.i16();
                let top = r.i16();
                let bottom = r.i16();
                let mid = r.i16();
                let si = &mut self.lvl.sides[sn as usize];
                si.textureoffset = tx << FRACBITS;
                si.rowoffset = ty << FRACBITS;
                si.toptexture = top;
                si.bottomtexture = bottom;
                si.midtexture = mid;
            }
        }
    }

    fn unarchive_thinkers(&mut self, r: &mut Reader) {
        // remove all objects and movers of the fresh level (ordinary removal, §6.2)
        for i in 0..self.thinkers.len() {
            match self.thinkers[i] {
                Thinker::Mobj(id) => self.remove_mobj(id),
                Thinker::Mover(id) => self.remove_mover(id),
                Thinker::Removed => {}
            }
        }
        for s in self.lvl.sectors.iter_mut() {
            s.specialdata = None;
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        let ntypes = self.info.mobjinfo.len() as i32;
        let nstates = self.info.states.len() as i32;
        loop {
            let tclass = r.u8();
            match tclass {
                TC_END => break,
                TC_MOBJ => {}
                _ => crate::fatal(&format!("P_UnArchiveThinkers:Unknown tclass {} in savegame", tclass)),
            }
            r.pad();
            r.skip(12);
            let x = r.i32();
            let y = r.i32();
            let z = r.i32();
            r.skip(8);
            let angle = r.i32() as u32;
            let sprite = r.i32();
            let frame = r.i32();
            r.skip(20);
            let radius = r.i32();
            let height = r.i32();
            let momx = r.i32();
            let momy = r.i32();
            let momz = r.i32();
            r.skip(4);
            let type_ = r.i32();
            r.skip(4);
            let tics = r.i32();
            let state = r.i32();
            let flags = r.i32();
            let health = r.i32();
            let movedir = r.i32();
            let movecount = r.i32();
            r.skip(4);
            let reactiontime = r.i32();
            let threshold = r.i32();
            let player = r.i32();
            let lastlook = r.i32();
            let spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, type_: r.i16() as i16, options: r.i16() as i16 };
            r.skip(4);
            if type_ < 0 || type_ >= ntypes || state < 0 || state >= nstates || player < 0 || player > MAXPLAYERS as i32 {
                bad();
            }
            let id = self.mobjs.len();
            self.mobjs.push(Mobj {
                x,
                y,
                z,
                snext: None,
                sprev: None,
                angle,
                sprite,
                frame,
                bnext: None,
                bprev: None,
                subsector: 0,
                floorz: 0,
                ceilingz: 0,
                radius,
                height,
                momx,
                momy,
                momz,
                validcount: 0,
                type_: type_ as usize,
                tics,
                state,
                flags,
                health,
                movedir,
                movecount,
                target: None,
                reactiontime,
                threshold,
                player: if player > 0 { Some(player as usize - 1) } else { None },
                lastlook,
                spawnpoint,
                tracer: None,
                removed: false,
                thinker: 0,
                blocknum: None,
            });
            if player > 0 {
                self.players[player as usize - 1].mo = Some(id);
            }
            self.set_thing_position(id);
            let sec = self.mobj_sector(id);
            let (fz, cz) = (self.lvl.sectors[sec].floorheight, self.lvl.sectors[sec].ceilingheight);
            self.mobjs[id].floorz = fz;
            self.mobjs[id].ceilingz = cz;
            let th = self.add_thinker(Thinker::Mobj(id));
            self.mobjs[id].thinker = th;
        }
    }

    fn unarchive_specials(&mut self, r: &mut Reader) {
        let nsec = self.lvl.numsectors;
        let sector = |r: &mut Reader| -> usize {
            let s = r.i32();
            if s < 0 || s as usize >= nsec {
                bad();
            }
            s as usize
        };
        loop {
            let tclass = r.u8();
            if tclass == TC_ENDSPECIALS {
                break;
            }
            if tclass > TC_GLOW {
                crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass));
            }
            r.pad();
            r.skip(8);
            let _running = r.i32() != 0; // only matters for ceilings and lifts; ours encode it in direction/phase
            match tclass {
                TC_CEILING => {
                    let type_ = r.i32();
                    let sec = sector(r);
                    let c = Ceiling { type_, sector: sec, bottomheight: r.i32(), topheight: r.i32(), speed: r.i32(), crush: r.i32(), direction: r.i32(), tag: r.i32(), olddirection: r.i32(), listed: false };
                    let id = self.add_mover(MoverKind::Ceiling(c));
                    self.lvl.sectors[sec].specialdata = Some(id);
                    // P_AddActiveCeiling
                    if let Some(slot) = self.activeceilings.iter().position(|a| a.is_none()) {
                        self.activeceilings[slot] = Some(id);
                        if let MoverKind::Ceiling(c) = &mut self.movers[id].kind {
                            c.listed = true;
                        }
                    }
                }
                TC_DOOR => {
                    let type_ = r.i32();
                    let sec = sector(r);
                    let d = Door { type_, sector: sec, topheight: r.i32(), speed: r.i32(), direction: r.i32(), topwait: r.i32(), topcountdown: r.i32() };
                    let id = self.add_mover(MoverKind::Door(d));
                    self.lvl.sectors[sec].specialdata = Some(id);
                }
                TC_FLOOR => {
                    let type_ = r.i32();
                    let crush = r.i32();
                    let sec = sector(r);
                    let f = Floor { type_, crush, sector: sec, direction: r.i32(), newspecial: r.i32(), texture: r.i16(), floordestheight: r.i32(), speed: r.i32() };
                    let id = self.add_mover(MoverKind::Floor(f));
                    self.lvl.sectors[sec].specialdata = Some(id);
                }
                TC_PLAT => {
                    let sec = sector(r);
                    let p = Plat { sector: sec, speed: r.i32(), low: r.i32(), high: r.i32(), wait: r.i32(), count: r.i32(), status: r.i32(), oldstatus: r.i32(), crush: r.i32(), tag: r.i32(), type_: r.i32() };
                    let id = self.add_mover(MoverKind::Plat(p));
                    self.lvl.sectors[sec].specialdata = Some(id);
                    self.add_active_plat(id);
                }
                TC_FLASH => {
                    let sec = sector(r);
                    let f = LightFlash { sector: sec, count: r.i32(), maxlight: r.i32(), minlight: r.i32(), maxtime: r.i32(), mintime: r.i32() };
                    self.add_mover(MoverKind::Flash(f));
                }
                TC_STROBE => {
                    let sec = sector(r);
                    let s = Strobe { sector: sec, count: r.i32(), minlight: r.i32(), maxlight: r.i32(), darktime: r.i32(), brighttime: r.i32() };
                    self.add_mover(MoverKind::Strobe(s));
                }
                _ => {
                    let sec = sector(r);
                    let g = Glow { sector: sec, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() };
                    self.add_mover(MoverKind::Glow(g));
                }
            }
        }
    }
}

/// Self-test (IH_SAVETEST=<tic>): run the game to the given tic, save to slot 0
/// in IH_SAVETEST_DIR (default: temp dir), load it, save again to slot 1 and
/// compare both files. Then run some more tics and repeat. Exits the program.
pub fn save_selftest(g: &mut Game, tic: i32) -> ! {
    let dir = std::env::var("IH_SAVETEST_DIR").unwrap_or_else(|_| std::env::temp_dir().join("ih_savetest").to_string_lossy().to_string());
    let _ = std::fs::create_dir_all(&dir);
    g.savedir = dir.clone();
    let mut ok = true;
    let mut target = tic;
    for round in 0..3 {
        // with IH_SAVETEST_PLANE set, the first round also waits for a moving door/floor/ceiling/lift
        let want_plane = round == 0 && std::env::var("IH_SAVETEST_PLANE").is_ok();
        let has_plane = |g: &Game| g.thinkers.iter().any(|t| match t {
            Thinker::Mover(id) => matches!(g.movers[*id].kind, MoverKind::Door(_) | MoverKind::Floor(_) | MoverKind::Ceiling(_) | MoverKind::Plat(_)),
            _ => false,
        });
        while g.gametic < target || g.gamestate != GameState::Level || (want_plane && !has_plane(g)) {
            g.ticker();
            if g.quit.is_some() {
                println!("savetest: game ended before tic {}", target);
                std::process::exit(2);
            }
        }
        let nmobjs = g.thinkers.iter().filter(|t| matches!(t, Thinker::Mobj(_))).count();
        let nmovers = g.thinkers.iter().filter(|t| matches!(t, Thinker::Mover(_))).count();
        let nplanes = g.thinkers.iter().filter(|t| match t {
            Thinker::Mover(id) => matches!(g.movers[*id].kind, MoverKind::Door(_) | MoverKind::Floor(_) | MoverKind::Ceiling(_) | MoverKind::Plat(_)),
            _ => false,
        }).count();
        let paused = g.thinkers.iter().filter(|t| match t {
            Thinker::Mover(id) => matches!(&g.movers[*id].kind, MoverKind::Ceiling(c) if c.direction == 0) || matches!(&g.movers[*id].kind, MoverKind::Plat(p) if p.status == PLAT_IN_STASIS),
            _ => false,
        }).count();
        g.savegameslot = 0;
        g.savedescription = "SELFTEST".into();
        g.do_save_game();
        g.pending_load_slot = 0;
        g.do_load_game();
        g.savegameslot = 1;
        g.savedescription = "SELFTEST".into();
        g.do_save_game();
        let a = std::fs::read(g.savegame_path(0)).unwrap_or_default();
        let b = std::fs::read(g.savegame_path(1)).unwrap_or_default();
        let same = !a.is_empty() && a == b;
        let diff = a.iter().zip(b.iter()).position(|(x, y)| x != y);
        println!(
            "savetest round {} tic {} E{}M{} leveltime {} objects {} movers {} (planes {}, paused {}) size {} identical {}{}",
            round,
            g.gametic,
            g.gameepisode,
            g.gamemap,
            g.leveltime,
            nmobjs,
            nmovers,
            nplanes,
            paused,
            a.len(),
            same,
            match diff {
                Some(d) => format!(" (first difference at {})", d),
                None if a.len() != b.len() => format!(" (sizes {} vs {})", a.len(), b.len()),
                None => String::new(),
            }
        );
        ok &= same;
        target = g.gametic + 350;
    }
    println!("savetest {}", if ok { "PASSED" } else { "FAILED" });
    std::process::exit(if ok { 0 } else { 1 });
}
