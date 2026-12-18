//! Saved games (chapter 12 §4–6).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::info::*;
use crate::level::MapThing;
use crate::wad::fatal;

const SAVEGAMESIZE: usize = 0x2C000;
const VERSIONSIZE: usize = 16;

fn save_dir() -> String {
    let args: Vec<String> = std::env::args().collect();
    for i in 1..args.len() {
        if args[i].eq_ignore_ascii_case("-savedir") {
            if let Some(d) = args.get(i + 1) { return d.clone(); }
        }
    }
    ".".to_string()
}

pub fn save_path(slot: i32) -> String {
    format!("{}/doomsav{}.dsg", save_dir(), slot)
}

struct W { b: Vec<u8> }
impl W {
    fn u8(&mut self, v: u8) { self.b.push(v); }
    fn i16(&mut self, v: i32) { self.b.extend_from_slice(&(v as i16).to_le_bytes()); }
    fn i32(&mut self, v: i32) { self.b.extend_from_slice(&v.to_le_bytes()); }
    fn pad(&mut self) { while self.b.len() % 4 != 0 { self.b.push(0); } }
    fn zeros(&mut self, n: usize) { for _ in 0..n { self.b.push(0); } }
}

struct R<'a> { b: &'a [u8], p: usize }
impl<'a> R<'a> {
    fn u8(&mut self) -> u8 {
        let v = *self.b.get(self.p).unwrap_or_else(|| fatal("Bad savegame: file too short"));
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 { let a = self.u8(); let b = self.u8(); i16::from_le_bytes([a, b]) as i32 }
    fn i32(&mut self) -> i32 { let a = [self.u8(), self.u8(), self.u8(), self.u8()]; i32::from_le_bytes(a) }
    fn pad(&mut self) { while self.p % 4 != 0 { self.p += 1; } }
    fn skip(&mut self, n: usize) { self.p += n; }
}

fn opt_idx(v: Option<usize>) -> i32 { v.map(|x| x as i32).unwrap_or(-1) }

impl Game {
    // ---------------- requests ----------------
    /// Startup option -loadgame.
    pub fn load_game_slot(&mut self, slot: i32) { self.g_load_game(slot); }

    /// Menu: load the game in `slot`; becomes the pending change.
    pub fn g_load_game(&mut self, slot: i32) {
        self.loadgame_name = save_path(slot);
        self.gameaction = GameAction::LoadGame;
    }

    /// Menu: save into `slot` with `description`. The next command carries the save button (chapter 01 §3.4).
    pub fn g_save_game(&mut self, slot: i32, description: &str) {
        self.savegameslot = slot;
        self.savedescription = description.to_string();
        self.input.sendsave = true;
    }

    /// Description stored in the saved game of `slot`, None if the slot is empty or unreadable.
    pub fn read_save_description(&self, slot: i32) -> Option<String> {
        let data = std::fs::read(save_path(slot)).ok()?;
        if data.len() < 24 { return None; }
        let d = &data[..24];
        let end = d.iter().position(|&c| c == 0).unwrap_or(24);
        Some(String::from_utf8_lossy(&d[..end]).to_string())
    }

    // ---------------- saving (§4.2, §5) ----------------
    pub fn g_do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W { b: Vec::with_capacity(SAVEGAMESIZE) };
        let mut desc = self.savedescription.as_bytes().to_vec();
        desc.resize(24, 0);
        w.b.extend_from_slice(&desc);
        let mut ver = b"version 109".to_vec();
        ver.resize(VERSIONSIZE, 0);
        w.b.extend_from_slice(&ver);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..MAXPLAYERS { w.u8(self.playeringame[i] as u8); }
        w.u8(((self.leveltime >> 16) & 0xff) as u8);
        w.u8(((self.leveltime >> 8) & 0xff) as u8);
        w.u8((self.leveltime & 0xff) as u8);
        self.save_players(&mut w);
        self.save_world(&mut w);
        self.save_objects(&mut w);
        self.save_movers(&mut w);
        w.u8(0x1d);
        if w.b.len() > SAVEGAMESIZE { fatal("Savegame buffer overrun"); }
        let path = save_path(self.savegameslot);
        if let Err(e) = std::fs::write(&path, &w.b) { eprintln!("couldn't write {}: {}", path, e); }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("game saved"));
    }

    fn save_players(&self, w: &mut W) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            w.pad();
            let p = &self.players[i];
            w.i32(0);
            w.i32(match p.playerstate { PlayerState::Live => 0, PlayerState::Dead => 1, PlayerState::Reborn => 2 });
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
            for k in 0..NUMPOWERS { w.i32(p.powers[k]); }
            for k in 0..6 { w.i32(p.cards[k] as i32); }
            w.i32(p.backpack as i32);
            for k in 0..MAXPLAYERS { w.i32(p.frags[k]); }
            w.i32(p.readyweapon as i32);
            w.i32(p.pendingweapon as i32);
            for k in 0..NUMWEAPONS { w.i32(p.weaponowned[k] as i32); }
            for k in 0..NUMAMMO { w.i32(p.ammo[k]); }
            for k in 0..NUMAMMO { w.i32(p.maxammo[k]); }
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
                let ps = &p.psprites[k];
                w.i32(ps.state.unwrap_or(0));
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
    }

    fn save_world(&self, w: &mut W) {
        for s in &self.level.sectors[..self.level.numsectors] {
            w.i16(s.floorheight >> FRACBITS);
            w.i16(s.ceilingheight >> FRACBITS);
            w.i16(s.floorpic);
            w.i16(s.ceilingpic);
            w.i16(s.lightlevel);
            w.i16(s.special);
            w.i16(s.tag);
        }
        for l in &self.level.lines {
            w.i16(l.flags);
            w.i16(l.special);
            w.i16(l.tag);
            for k in 0..2 {
                if l.sidenum[k] < 0 { continue; }
                let sd = &self.level.sides[l.sidenum[k] as usize];
                w.i16(sd.textureoffset >> FRACBITS);
                w.i16(sd.rowoffset >> FRACBITS);
                w.i16(sd.toptexture);
                w.i16(sd.bottomtexture);
                w.i16(sd.midtexture);
            }
        }
    }

    fn save_objects(&self, w: &mut W) {
        for m in self.mobjs_in_order() {
            let o = &self.mobjs[m];
            w.u8(1);
            w.pad();
            w.zeros(12);
            w.i32(o.x);
            w.i32(o.y);
            w.i32(o.z);
            w.zeros(8);
            w.i32(o.angle as i32);
            w.i32(o.sprite);
            w.i32(o.frame);
            w.zeros(20);
            w.i32(o.radius);
            w.i32(o.height);
            w.i32(o.momx);
            w.i32(o.momy);
            w.i32(o.momz);
            w.i32(0);
            w.i32(o.type_ as i32);
            w.i32(0);
            w.i32(o.tics);
            w.i32(o.state);
            w.i32(o.flags as i32);
            w.i32(o.health);
            w.i32(o.movedir);
            w.i32(o.movecount);
            w.i32(0);
            w.i32(o.reactiontime);
            w.i32(o.threshold);
            w.i32(o.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(o.lastlook);
            let sp = &o.spawnpoint;
            for v in [sp.x, sp.y, sp.angle, sp.type_, sp.options] { w.i16(v as i32); }
            w.i32(0);
        }
        w.u8(0);
    }

    fn save_movers(&self, w: &mut W) {
        for th in self.thinkers.iter().flatten() {
            let Thinker::Mover(id) = *th else { continue; };
            let mv = &self.movers[id];
            if mv.removed { continue; }
            match &mv.kind {
                MoverKind::Ceiling(c) => {
                    w.u8(0); w.pad(); w.zeros(8);
                    w.i32(if c.direction == 0 { 0 } else { 1 });
                    for v in [c.type_, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush as i32, c.direction, c.tag, c.olddirection] { w.i32(v); }
                }
                MoverKind::Door(d) => {
                    w.u8(1); w.pad(); w.zeros(8); w.i32(1);
                    for v in [d.type_, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] { w.i32(v); }
                }
                MoverKind::Floor(f) => {
                    w.u8(2); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.type_, f.crush, f.sector as i32, f.direction, f.newspecial] { w.i32(v); }
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                MoverKind::Plat(p) => {
                    if p.status == PLAT_INSTASIS { continue; } // paused lifts aren't stored (§5.5)
                    w.u8(3); w.pad(); w.zeros(8); w.i32(1);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus, p.crush as i32, p.tag, p.type_] { w.i32(v); }
                }
                MoverKind::Flash(f) => {
                    w.u8(4); w.pad(); w.zeros(8); w.i32(1);
                    for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] { w.i32(v); }
                }
                MoverKind::Strobe(s) => {
                    w.u8(5); w.pad(); w.zeros(8); w.i32(1);
                    for v in [s.sector as i32, s.count, s.minlight, s.maxlight, s.darktime, s.brighttime] { w.i32(v); }
                }
                MoverKind::Glow(g) => {
                    w.u8(6); w.pad(); w.zeros(8); w.i32(1);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] { w.i32(v); }
                }
                MoverKind::Fire(_) => {} // fire flickers aren't stored (§5.5)
            }
        }
        w.u8(7);
    }

    // ---------------- loading (§6) ----------------
    pub fn g_do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = match std::fs::read(&self.loadgame_name) {
            Ok(d) => d,
            Err(_) => fatal(&format!("Couldn't read file {}", self.loadgame_name)),
        };
        if data.len() < 24 + VERSIONSIZE { return; }
        let mut ver = b"version 109".to_vec();
        ver.resize(VERSIONSIZE, 0);
        if data[24..24 + VERSIONSIZE] != ver[..] { return; }
        let mut r = R { b: &data, p: 24 + VERSIONSIZE };
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..MAXPLAYERS { self.playeringame[i] = r.u8() != 0; }
        // The skill of the file is already in force when the new game starts (§6.2 fast monsters).
        self.gameskill = skill;
        self.g_init_new(skill, episode, map);
        let a = r.u8() as i32; let b = r.u8() as i32; let c = r.u8() as i32;
        self.leveltime = (a << 16) | (b << 8) | c;
        self.load_players(&mut r);
        self.load_world(&mut r);
        self.load_objects(&mut r);
        self.load_movers(&mut r);
        if r.u8() != 0x1d { fatal("Bad savegame"); }
        self.r_level_setup();
        // Hidden test switch: write the loaded state again at once into slot 9 (round-trip check).
        if std::env::var_os("NECRO_RESAVE").is_some() {
            self.savegameslot = 9;
            self.savedescription = "RESAVE".into();
            self.g_do_save_game();
        }
    }

    fn load_players(&mut self, r: &mut R) {
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] { continue; }
            r.pad();
            let p = &mut self.players[i];
            r.skip(4);
            p.playerstate = match r.i32() { 0 => PlayerState::Live, 1 => PlayerState::Dead, _ => PlayerState::Reborn };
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
            for k in 0..NUMPOWERS { p.powers[k] = r.i32(); }
            for k in 0..6 { p.cards[k] = r.i32() != 0; }
            p.backpack = r.i32() != 0;
            for k in 0..MAXPLAYERS { p.frags[k] = r.i32(); }
            p.readyweapon = r.i32() as usize;
            p.pendingweapon = r.i32() as usize;
            for k in 0..NUMWEAPONS { p.weaponowned[k] = r.i32() != 0; }
            for k in 0..NUMAMMO { p.ammo[k] = r.i32(); }
            for k in 0..NUMAMMO { p.maxammo[k] = r.i32(); }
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
                let st = r.i32();
                p.psprites[k].state = if st != 0 { Some(st) } else { None };
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            p.mo = None;
            p.attacker = None;
            p.message = None;
        }
    }

    fn load_world(&mut self, r: &mut R) {
        for i in 0..self.level.numsectors {
            let s = &mut self.level.sectors[i];
            s.floorheight = r.i16() << FRACBITS;
            s.ceilingheight = r.i16() << FRACBITS;
            s.floorpic = r.i16();
            s.ceilingpic = r.i16();
            s.lightlevel = r.i16();
            s.special = r.i16();
            s.tag = r.i16();
            s.specialdata = None;
            s.soundtarget = None;
            s.soundtraversed = 0;
        }
        for li in 0..self.level.lines.len() {
            let l = &mut self.level.lines[li];
            l.flags = r.i16();
            l.special = r.i16();
            l.tag = r.i16();
            let sides = l.sidenum;
            for k in 0..2 {
                if sides[k] < 0 { continue; }
                let sd = &mut self.level.sides[sides[k] as usize];
                sd.textureoffset = r.i16() << FRACBITS;
                sd.rowoffset = r.i16() << FRACBITS;
                sd.toptexture = r.i16();
                sd.bottomtexture = r.i16();
                sd.midtexture = r.i16();
            }
        }
    }

    fn load_objects(&mut self, r: &mut R) {
        // Remove everything of the fresh level (an ordinary removal).
        for th in 0..self.thinkers.len() {
            match self.thinkers[th] {
                Some(Thinker::Mobj(m)) => self.remove_mobj(m),
                Some(Thinker::Mover(id)) => self.remove_mover(id),
                None => {}
            }
        }
        self.activeceilings = [None; MAXCEILINGS];
        self.activeplats = [None; MAXPLATS];
        loop {
            match r.u8() {
                0 => break,
                1 => {}
                k => fatal(&format!("Unknown tclass {} in savegame", k)),
            }
            r.pad();
            let mut o = Mobj::default();
            r.skip(12);
            o.x = r.i32();
            o.y = r.i32();
            o.z = r.i32();
            r.skip(8);
            o.angle = r.i32() as u32;
            o.sprite = r.i32();
            o.frame = r.i32();
            r.skip(20);
            o.radius = r.i32();
            o.height = r.i32();
            o.momx = r.i32();
            o.momy = r.i32();
            o.momz = r.i32();
            r.skip(4);
            o.type_ = r.i32() as usize;
            r.skip(4);
            o.tics = r.i32();
            o.state = r.i32();
            o.flags = r.i32() as u32;
            o.health = r.i32();
            o.movedir = r.i32();
            o.movecount = r.i32();
            r.skip(4);
            o.reactiontime = r.i32();
            o.threshold = r.i32();
            let pl = r.i32();
            o.lastlook = r.i32();
            o.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, type_: r.i16() as i16, options: r.i16() as i16 };
            r.skip(4);
            o.target = None;
            o.tracer = None;
            if o.type_ >= self.mobjinfo.len() { fatal("Bad object type in savegame"); }
            let id = self.mobjs.len();
            if pl > 0 {
                let pn = (pl - 1) as usize;
                o.player = Some(pn);
                self.players[pn].mo = Some(id);
            }
            self.mobjs.push(o);
            let th = self.add_thinker(Thinker::Mobj(id));
            self.mobjs[id].thinker = th;
            self.set_thing_position(id);
            let sec = self.mo_sector(id);
            self.mobjs[id].floorz = self.level.sectors[sec].floorheight;
            self.mobjs[id].ceilingz = self.level.sectors[sec].ceilingheight;
        }
    }

    fn load_movers(&mut self, r: &mut R) {
        loop {
            let kind = r.u8();
            if kind == 7 { break; }
            if kind > 6 { fatal(&format!("P_UnarchiveSpecials: unknown tclass {} in savegame", kind)); }
            r.pad();
            r.skip(8);
            let _running = r.i32();
            let mut v = |n: usize| -> Vec<i32> { (0..n).map(|_| r.i32()).collect() };
            match kind {
                0 => {
                    let a = v(9);
                    let c = Ceiling { type_: a[0], sector: a[1] as usize, bottomheight: a[2], topheight: a[3], speed: a[4], crush: a[5] != 0, direction: a[6], tag: a[7], olddirection: a[8] };
                    let s = c.sector;
                    let id = self.add_mover(MoverKind::Ceiling(c));
                    self.level.sectors[s].specialdata = Some(id);
                    if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) { self.activeceilings[slot] = Some(id); }
                }
                1 => {
                    let a = v(7);
                    let d = Door { type_: a[0], sector: a[1] as usize, topheight: a[2], speed: a[3], direction: a[4], topwait: a[5], topcountdown: a[6] };
                    let s = d.sector;
                    let id = self.add_mover(MoverKind::Door(d));
                    self.level.sectors[s].specialdata = Some(id);
                }
                2 => {
                    let a = v(5);
                    let texture = r.i16();
                    let dest = r.i32();
                    let speed = r.i32();
                    let f = Floor { type_: a[0], crush: a[1], sector: a[2] as usize, direction: a[3], newspecial: a[4], texture, floordestheight: dest, speed };
                    let s = f.sector;
                    let id = self.add_mover(MoverKind::Floor(f));
                    self.level.sectors[s].specialdata = Some(id);
                }
                3 => {
                    let a = v(11);
                    let p = Plat { sector: a[0] as usize, speed: a[1], low: a[2], high: a[3], wait: a[4], count: a[5], status: a[6], oldstatus: a[7], crush: a[8] != 0, tag: a[9], type_: a[10] };
                    let s = p.sector;
                    let id = self.add_mover(MoverKind::Plat(p));
                    self.level.sectors[s].specialdata = Some(id);
                    match self.activeplats.iter().position(|x| x.is_none()) {
                        Some(slot) => self.activeplats[slot] = Some(id),
                        None => fatal("P_AddActivePlat: no more plats!"),
                    }
                }
                4 => {
                    let a = v(6);
                    self.add_mover(MoverKind::Flash(LightFlash { sector: a[0] as usize, count: a[1], maxlight: a[2], minlight: a[3], maxtime: a[4], mintime: a[5] }));
                }
                5 => {
                    let a = v(6);
                    self.add_mover(MoverKind::Strobe(Strobe { sector: a[0] as usize, count: a[1], minlight: a[2], maxlight: a[3], darktime: a[4], brighttime: a[5] }));
                }
                _ => {
                    let a = v(4);
                    self.add_mover(MoverKind::Glow(Glow { sector: a[0] as usize, minlight: a[1], maxlight: a[2], direction: a[3] }));
                }
            }
        }
    }
}

#[allow(dead_code)]
fn _unused(_: Fixed) -> i32 { opt_idx(None) }
