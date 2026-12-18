//! Saved games (chapter 12 §4–6). The format keeps the text `version 109` (variant §6).
use super::defs::*;
use super::level::MapThing;
use super::mobj::fatal_error;
use super::movers::*;
use super::{Game, Thinker};

const SAVE_LIMIT: usize = 0x2C000;
const VERSION_TEXT: &str = "version 109";

struct W(Vec<u8>);
impl W {
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn s16(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn zeros(&mut self, n: usize) {
        self.0.extend(std::iter::repeat(0).take(n));
    }
    fn pad(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
    fn text(&mut self, t: &str, n: usize) {
        let mut b: Vec<u8> = t.bytes().take(n).collect();
        b.resize(n, 0);
        self.0.extend_from_slice(&b);
    }
}

struct R<'a> {
    d: &'a [u8],
    p: usize,
}
impl<'a> R<'a> {
    fn b(&mut self) -> u8 {
        let v = self.d.get(self.p).copied().unwrap_or_else(|| fatal_error("Bad savegame".into()));
        self.p += 1;
        v
    }
    fn s16(&mut self) -> i32 {
        let lo = self.b() as u16;
        let hi = self.b() as u16;
        (lo | (hi << 8)) as i16 as i32
    }
    fn i(&mut self) -> i32 {
        let mut v = [0u8; 4];
        for x in v.iter_mut() {
            *x = self.b();
        }
        i32::from_le_bytes(v)
    }
    fn skip(&mut self, n: usize) {
        for _ in 0..n {
            self.b();
        }
    }
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
}

fn door_type(v: i32) -> DoorType {
    use DoorType::*;
    [Normal, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose]
        .get(v as usize)
        .copied()
        .unwrap_or(Normal)
}
fn floor_type(v: i32) -> FloorType {
    use FloorType::*;
    [
        LowerFloor,
        LowerFloorToLowest,
        TurboLower,
        RaiseFloor,
        RaiseFloorToNearest,
        RaiseToTexture,
        LowerAndChange,
        RaiseFloor24,
        RaiseFloor24AndChange,
        RaiseFloorCrush,
        RaiseFloorTurbo,
        DonutRaise,
        RaiseFloor512,
    ]
    .get(v as usize)
    .copied()
    .unwrap_or(LowerFloor)
}
fn ceiling_type(v: i32) -> CeilingType {
    use CeilingType::*;
    [LowerToFloor, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise]
        .get(v as usize)
        .copied()
        .unwrap_or(LowerToFloor)
}
fn plat_type(v: i32) -> PlatType {
    use PlatType::*;
    [PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDwus]
        .get(v as usize)
        .copied()
        .unwrap_or(PerpetualRaise)
}

impl Game {
    pub fn save_path(&self, slot: i32) -> std::path::PathBuf {
        let dir = if self.savedir.is_empty() { "." } else { self.savedir.as_str() };
        std::path::Path::new(dir).join(format!("doomsav{}.dsg", slot))
    }

    /// The bytes of a saved game of the current level (chapter 12 §5).
    pub fn save_bytes(&self, description: &str) -> Vec<u8> {
        let mut w = W(Vec::with_capacity(SAVE_LIMIT));
        w.text(description, 24);
        w.text(VERSION_TEXT, 16);
        w.b(self.gameskill as u8);
        w.b(self.gameepisode as u8);
        w.b(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.b(self.playeringame[i] as u8);
        }
        w.b((self.leveltime >> 16) as u8);
        w.b((self.leveltime >> 8) as u8);
        w.b(self.leveltime as u8);

        // players (§5.2)
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i(0);
            w.i(match p.playerstate {
                PlayerState::Live => 0,
                PlayerState::Dead => 1,
                PlayerState::Reborn => 2,
            });
            let c = p.cmd;
            w.b(c.north as u8);
            w.b(c.east as u8);
            w.s16(c.facing as i16 as i32);
            w.s16(c.consistancy as i32);
            w.b(c.chatchar);
            w.b(c.buttons);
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
            for ps in p.psprites {
                w.i(ps.state.map(|s| s as i32).unwrap_or(0));
                w.i(ps.tics);
                w.i(ps.sx);
                w.i(ps.sy);
            }
            w.i(p.didsecret as i32);
        }

        // map (§5.3)
        for s in &self.map.sectors {
            w.s16(s.floorheight >> 16);
            w.s16(s.ceilingheight >> 16);
            w.s16(s.floorpic);
            w.s16(s.ceilingpic);
            w.s16(s.lightlevel as i32);
            w.s16(s.special as i32);
            w.s16(s.tag as i32);
        }
        for l in &self.map.lines {
            w.s16(l.flags as i32);
            w.s16(l.special as i32);
            w.s16(l.tag as i32);
            for j in 0..2 {
                if l.sidenum[j] < 0 {
                    continue;
                }
                let sd = &self.map.sides[l.sidenum[j] as usize];
                w.s16(sd.textureoffset >> 16);
                w.s16(sd.rowoffset >> 16);
                w.s16(sd.toptexture);
                w.s16(sd.bottomtexture);
                w.s16(sd.midtexture);
            }
        }

        // objects (§5.4)
        for t in &self.thinkers {
            let Thinker::Mobj(id) = *t else { continue };
            let m = &self.mobjs[id];
            if m.removed {
                continue;
            }
            w.b(1);
            w.pad();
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
            w.i(self.mobjinfo_index_to_type(m.kind));
            w.i(0);
            w.i(m.tics);
            w.i(m.state as i32);
            w.i(m.flags);
            w.i(m.health);
            w.i(m.movedir);
            w.i(m.movecount);
            w.i(0);
            w.i(m.reactiontime);
            w.i(m.threshold);
            w.i(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i(m.lastlook);
            let sp = m.spawnpoint;
            for v in [sp.x, sp.y, sp.angle, sp.kind, sp.options] {
                w.s16(v as i32);
            }
            w.i(0);
        }
        w.b(0);

        // movers (§5.5)
        for t in &self.thinkers {
            let Thinker::Mover(id) = *t else { continue };
            let mv = &self.movers[id];
            if mv.removed {
                continue;
            }
            let sec = mv.sector as i32;
            match &mv.kind {
                MoverKind::Ceiling(c) => {
                    w.b(0);
                    w.pad();
                    w.zeros(8);
                    w.i((c.direction != 0) as i32);
                    for v in [
                        c.ctype as i32,
                        sec,
                        c.bottomheight,
                        c.topheight,
                        c.speed,
                        c.crush,
                        c.direction,
                        c.tag,
                        c.olddirection,
                    ] {
                        w.i(v);
                    }
                }
                MoverKind::Door(d) => {
                    w.b(1);
                    w.pad();
                    w.zeros(8);
                    w.i(1);
                    for v in [d.dtype as i32, sec, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                        w.i(v);
                    }
                }
                MoverKind::Floor(f) => {
                    w.b(2);
                    w.pad();
                    w.zeros(8);
                    w.i(1);
                    for v in [f.ftype as i32, f.crush, sec, f.direction, f.newspecial] {
                        w.i(v);
                    }
                    w.s16(f.texture);
                    w.i(f.floordestheight);
                    w.i(f.speed);
                }
                MoverKind::Plat(p) => {
                    // paused lifts are not stored (original mistake, §5.5)
                    if p.status == PLAT_IN_STASIS {
                        continue;
                    }
                    w.b(3);
                    w.pad();
                    w.zeros(8);
                    w.i(1);
                    for v in [
                        sec,
                        p.speed,
                        p.low,
                        p.high,
                        p.wait,
                        p.count,
                        p.status,
                        p.oldstatus,
                        p.crush,
                        p.tag,
                        p.ptype as i32,
                    ] {
                        w.i(v);
                    }
                }
                MoverKind::Flash { count, maxlight, minlight, maxtime, mintime } => {
                    w.b(4);
                    w.pad();
                    w.zeros(8);
                    w.i(1);
                    for v in [sec, *count, *maxlight, *minlight, *maxtime, *mintime] {
                        w.i(v);
                    }
                }
                MoverKind::Strobe { count, minlight, maxlight, darktime, brighttime } => {
                    w.b(5);
                    w.pad();
                    w.zeros(8);
                    w.i(1);
                    for v in [sec, *count, *minlight, *maxlight, *darktime, *brighttime] {
                        w.i(v);
                    }
                }
                MoverKind::Glow { minlight, maxlight, direction } => {
                    w.b(6);
                    w.pad();
                    w.zeros(8);
                    w.i(1);
                    for v in [sec, *minlight, *maxlight, *direction] {
                        w.i(v);
                    }
                }
                // fire flickers are not stored (§5.5)
                MoverKind::Fire { .. } => {}
            }
        }
        w.b(7);
        w.b(0x1D);
        w.0
    }

    /// The number of `things.json` for an internal type index (they are the same here).
    fn mobjinfo_index_to_type(&self, kind: usize) -> i32 {
        kind as i32
    }

    /// Chapter 12 §4.2 step 3–5.
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let desc = std::mem::take(&mut self.savedescription);
        let bytes = self.save_bytes(&desc);
        if bytes.len() > SAVE_LIMIT {
            fatal_error("Savegame buffer overrun".into());
        }
        let path = self.save_path(self.savegameslot);
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(e) = std::fs::write(&path, &bytes) {
            eprintln!("could not write {}: {}", path.display(), e);
        }
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("GGSAVED"));
    }

    /// Reads the description of a slot for the menu: None if the file is missing.
    pub fn save_description(&self, slot: i32) -> Option<String> {
        let d = std::fs::read(self.save_path(slot)).ok()?;
        let n = d.iter().take(24).position(|&b| b == 0).unwrap_or(24.min(d.len()));
        Some(String::from_utf8_lossy(&d[..n]).to_string())
    }

    /// Chapter 12 §6.
    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let path = self.save_path(self.loadgame_slot);
        let data = match std::fs::read(&path) {
            Ok(d) => d,
            Err(_) => fatal_error(format!("Couldn't read file {}", path.display())),
        };
        self.load_bytes(&data);
    }

    pub fn load_bytes(&mut self, data: &[u8]) {
        // step 2: the version text must match exactly
        let mut vt = [0u8; 16];
        vt[..VERSION_TEXT.len()].copy_from_slice(VERSION_TEXT.as_bytes());
        if data.len() < 50 || data[24..40] != vt {
            return;
        }
        let mut r = R { d: data, p: 40 };
        let skill = r.b() as i32;
        let episode = r.b() as i32;
        let map = r.b() as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.b() != 0;
        }
        // step 4: the skill of the file is in force already (§6.2 fast monsters)
        self.gameskill = skill;
        self.prev_skill_for_fast = skill;
        self.init_new(skill, episode, map);
        // step 5
        let a = r.b() as i32;
        let b = r.b() as i32;
        let c = r.b() as i32;
        self.leveltime = (a << 16) | (b << 8) | c;

        // step 6: players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let mut p = Player::default();
            r.i();
            p.playerstate = match r.i() {
                1 => PlayerState::Dead,
                2 => PlayerState::Reborn,
                _ => PlayerState::Live,
            };
            p.cmd.north = r.b() as i8;
            p.cmd.east = r.b() as i8;
            p.cmd.facing = r.s16() as u16;
            p.cmd.consistancy = r.s16() as i16;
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
            r.i();
            p.damagecount = r.i();
            p.bonuscount = r.i();
            r.i();
            p.extralight = r.i();
            p.fixedcolormap = r.i();
            p.colormap = r.i();
            for ps in p.psprites.iter_mut() {
                let st = r.i();
                ps.state = if st != 0 { Some(st as usize) } else { None };
                ps.tics = r.i();
                ps.sx = r.i();
                ps.sy = r.i();
            }
            p.didsecret = r.i() != 0;
            self.players[i] = p;
        }

        // step 7: map
        for s in self.map.sectors.iter_mut() {
            s.floorheight = r.s16() << 16;
            s.ceilingheight = r.s16() << 16;
            s.floorpic = r.s16();
            s.ceilingpic = r.s16();
            s.lightlevel = r.s16() as i16;
            s.special = r.s16() as i16;
            s.tag = r.s16() as i16;
            s.specialdata = None;
            s.soundtarget = None;
            s.soundtraversed = 0;
        }
        for li in 0..self.map.lines.len() {
            let (flags, special, tag) = (r.s16(), r.s16(), r.s16());
            let l = &mut self.map.lines[li];
            l.flags = flags as i16;
            l.special = special as i16;
            l.tag = tag as i16;
            let sides = l.sidenum;
            for sn in sides {
                if sn < 0 {
                    continue;
                }
                let sd = &mut self.map.sides[sn as usize];
                sd.textureoffset = r.s16() << 16;
                sd.rowoffset = r.s16() << 16;
                sd.toptexture = r.s16();
                sd.bottomtexture = r.s16();
                sd.midtexture = r.s16();
            }
        }

        // step 8: the fresh level's objects and movers go (ordinary removal)
        let old: Vec<Thinker> = std::mem::take(&mut self.thinkers);
        for t in old {
            match t {
                Thinker::Mobj(id) => self.remove_mobj(id),
                Thinker::Mover(id) => self.movers[id].removed = true,
                Thinker::Removed => {}
            }
        }
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        loop {
            match r.b() {
                0 => break,
                1 => {}
                k => fatal_error(format!("Unknown tclass {} in savegame", k)),
            }
            r.pad();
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
            r.i();
            let kind = r.i();
            r.i();
            let tics = r.i();
            let state = r.i();
            let flags = r.i();
            let health = r.i();
            let movedir = r.i();
            let movecount = r.i();
            r.i();
            let reactiontime = r.i();
            let threshold = r.i();
            let player = r.i();
            let lastlook = r.i();
            let sp = MapThing {
                x: r.s16() as i16,
                y: r.s16() as i16,
                angle: r.s16() as i16,
                kind: r.s16() as i16,
                options: r.s16() as i16,
            };
            r.i();
            if kind < 0 || kind as usize >= self.mobjinfo.len() || state < 0 || state as usize >= self.states.len() {
                fatal_error("Bad object in savegame".into());
            }
            let id = self.mobjs.len();
            self.mobjs.push(Mobj {
                x,
                y,
                z,
                snext: None,
                sprev: None,
                bnext: None,
                bprev: None,
                angle,
                sprite,
                frame,
                subsector: 0,
                floorz: 0,
                ceilingz: 0,
                radius,
                height,
                momx,
                momy,
                momz,
                validcount: 0,
                kind: kind as usize,
                tics,
                state: state as usize,
                flags,
                health,
                movedir,
                movecount,
                target: None,
                reactiontime,
                threshold,
                player: None,
                lastlook,
                spawnpoint: sp,
                tracer: None,
                removed: false,
                linked_block: false,
                linked_sector: false,
            });
            self.set_thing_position(id);
            let sec = self.map.subsectors[self.mobjs[id].subsector].sector;
            self.mobjs[id].floorz = self.map.sectors[sec].floorheight;
            self.mobjs[id].ceilingz = self.map.sectors[sec].ceilingheight;
            if player > 0 && (player as usize) <= MAXPLAYERS {
                let pn = player as usize - 1;
                self.mobjs[id].player = Some(pn);
                self.players[pn].mo = Some(id);
                if pn == self.consoleplayer {
                    self.input.wanted_facing = (angle >> 16) as u16;
                }
            }
            self.thinkers.push(Thinker::Mobj(id));
        }

        // step 9: movers
        loop {
            let k = r.b();
            if k == 7 {
                break;
            }
            if k > 6 {
                fatal_error(format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", k));
            }
            r.pad();
            r.skip(8);
            let _running = r.i();
            let n = match k {
                0 => 9,
                1 => 7,
                2 => 0,
                3 => 11,
                4 | 5 => 6,
                _ => 4,
            };
            if k == 2 {
                let ftype = floor_type(r.i());
                let crush = r.i();
                let sec = r.i() as usize;
                let direction = r.i();
                let newspecial = r.i();
                let texture = r.s16();
                let floordestheight = r.i();
                let speed = r.i();
                self.check_sector(sec);
                let id = self.add_mover(
                    sec,
                    MoverKind::Floor(Floor { ftype, crush, direction, newspecial, texture, floordestheight, speed }),
                );
                self.map.sectors[sec].specialdata = Some(id);
                continue;
            }
            let v: Vec<i32> = (0..n).map(|_| r.i()).collect();
            match k {
                0 => {
                    let sec = v[1] as usize;
                    self.check_sector(sec);
                    let id = self.add_mover(
                        sec,
                        MoverKind::Ceiling(Ceiling {
                            ctype: ceiling_type(v[0]),
                            bottomheight: v[2],
                            topheight: v[3],
                            speed: v[4],
                            crush: v[5],
                            direction: v[6],
                            tag: v[7],
                            olddirection: v[8],
                        }),
                    );
                    self.map.sectors[sec].specialdata = Some(id);
                    // unlisted if the table is full (chapter 08)
                    if let Some(slot) = self.activeceilings.iter().position(|x| x.is_none()) {
                        self.activeceilings[slot] = Some(id);
                    }
                }
                1 => {
                    let sec = v[1] as usize;
                    self.check_sector(sec);
                    let id = self.add_mover(
                        sec,
                        MoverKind::Door(Door {
                            dtype: door_type(v[0]),
                            topheight: v[2],
                            speed: v[3],
                            direction: v[4],
                            topwait: v[5],
                            topcountdown: v[6],
                        }),
                    );
                    self.map.sectors[sec].specialdata = Some(id);
                }
                3 => {
                    let sec = v[0] as usize;
                    self.check_sector(sec);
                    let id = self.add_mover(
                        sec,
                        MoverKind::Plat(Plat {
                            speed: v[1],
                            low: v[2],
                            high: v[3],
                            wait: v[4],
                            count: v[5],
                            status: v[6],
                            oldstatus: v[7],
                            crush: v[8],
                            tag: v[9],
                            ptype: plat_type(v[10]),
                        }),
                    );
                    self.map.sectors[sec].specialdata = Some(id);
                    match self.activeplats.iter().position(|x| x.is_none()) {
                        Some(slot) => self.activeplats[slot] = Some(id),
                        None => fatal_error("P_AddActivePlat: no more plats!".into()),
                    }
                }
                4 => {
                    let sec = v[0] as usize;
                    self.check_sector(sec);
                    self.add_mover(
                        sec,
                        MoverKind::Flash { count: v[1], maxlight: v[2], minlight: v[3], maxtime: v[4], mintime: v[5] },
                    );
                }
                5 => {
                    let sec = v[0] as usize;
                    self.check_sector(sec);
                    self.add_mover(
                        sec,
                        MoverKind::Strobe { count: v[1], minlight: v[2], maxlight: v[3], darktime: v[4], brighttime: v[5] },
                    );
                }
                _ => {
                    let sec = v[0] as usize;
                    self.check_sector(sec);
                    self.add_mover(sec, MoverKind::Glow { minlight: v[1], maxlight: v[2], direction: v[3] });
                }
            }
        }
        // step 10
        if r.b() != 0x1D {
            fatal_error("Bad savegame".into());
        }
        self.known_reset();
    }

    fn check_sector(&self, sec: usize) {
        if sec >= self.map.sectors.len() {
            fatal_error("Bad sector in savegame".into());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::defs::TicCmd;
    use super::super::flow::Args;
    use super::super::Game;

    #[test]
    fn save_load_round_trip() {
        let home = std::env::var("HOME").unwrap();
        for (wad, warp) in [("freedoom2", vec!["-warp", "1"]), ("freedoom1", vec!["-warp", "1", "3"])] {
            let mut a = vec!["-iwad".to_string(), format!("{}/spec/iwads/{}.wad", home, wad), "-nodraw".into()];
            a.extend(warp.iter().map(|s| s.to_string()));
            let mut g = Game::new(&Args::new(a).unwrap()).unwrap();
            for t in 0..400 {
                let mut c = TicCmd::default();
                c.north = if t % 100 < 50 { 25 } else { -18 };
                c.east = if t % 60 < 30 { 25 } else { -25 };
                c.facing = (t * 300) as u16;
                c.buttons = if t % 7 == 0 { 1 } else { 0 } | if t % 50 == 0 { 2 } else { 0 };
                g.run_tic(c);
            }
            let s1 = g.save_bytes("test");
            assert!(s1.len() > 1000);
            g.load_bytes(&s1);
            let s2 = g.save_bytes("test");
            assert_eq!(s1.len(), s2.len());
            assert!(s1 == s2, "round trip differs");
            // the loaded game goes on
            for _ in 0..100 {
                g.run_tic(TicCmd::default());
            }
        }
    }
}
