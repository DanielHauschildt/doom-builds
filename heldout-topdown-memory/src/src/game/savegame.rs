//! Saved games in the layout of the original (version 109): players, world, thinkers, specials.

use super::*;

const SAVESTRINGSIZE: usize = 24;
const VERSIONSIZE: usize = 16;

struct W(Vec<u8>);
impl W {
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn i(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn s(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn pad(&mut self) {
        while self.0.len() % 4 != 0 {
            self.0.push(0);
        }
    }
    fn thinker(&mut self, active: bool) {
        self.i(0);
        self.i(0);
        self.i(active as i32);
    }
}

struct R<'a> {
    d: &'a [u8],
    p: usize,
}
impl R<'_> {
    fn b(&mut self) -> Result<u8, String> {
        let v = *self.d.get(self.p).ok_or("savegame too short")?;
        self.p += 1;
        Ok(v)
    }
    fn i(&mut self) -> Result<i32, String> {
        if self.p + 4 > self.d.len() {
            return Err("savegame too short".into());
        }
        let v = i32::from_le_bytes(self.d[self.p..self.p + 4].try_into().unwrap());
        self.p += 4;
        Ok(v)
    }
    fn s(&mut self) -> Result<i32, String> {
        if self.p + 2 > self.d.len() {
            return Err("savegame too short".into());
        }
        let v = i16::from_le_bytes([self.d[self.p], self.d[self.p + 1]]) as i32;
        self.p += 2;
        Ok(v)
    }
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
    /// thinker header: returns whether the function was set
    fn thinker(&mut self) -> Result<bool, String> {
        self.i()?;
        self.i()?;
        Ok(self.i()? != 0)
    }
}

fn pstate(p: PlayerState) -> i32 {
    match p {
        PlayerState::Live => 0,
        PlayerState::Dead => 1,
        PlayerState::Reborn => 2,
    }
}

impl Game {
    pub fn save_game_file(&mut self, path: &str) -> Result<(), String> {
        let mut w = W(Vec::with_capacity(200_000));
        let mut desc = self.savedescription.clone().into_bytes();
        desc.resize(SAVESTRINGSIZE, 0);
        w.0.extend_from_slice(&desc);
        let mut ver = b"version 109".to_vec();
        ver.resize(VERSIONSIZE, 0);
        w.0.extend_from_slice(&ver);
        w.b(self.gameskill as u8);
        w.b(self.gameepisode as u8);
        w.b(self.gamemap as u8);
        for i in 0..MAXPLAYERS {
            w.b(self.playeringame[i] as u8);
        }
        w.b((self.leveltime >> 16) as u8);
        w.b((self.leveltime >> 8) as u8);
        w.b(self.leveltime as u8);
        // players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i(0); // mo
            w.i(pstate(p.playerstate));
            w.b(p.cmd.north as u8);
            w.b(p.cmd.east as u8);
            w.s(p.cmd.facing as i32);
            w.s(p.cmd.consistancy as i32);
            w.b(p.cmd.chatchar);
            w.b(p.cmd.buttons);
            for v in [p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype] {
                w.i(v);
            }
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
            for v in [p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.killcount, p.itemcount, p.secretcount, 0, p.damagecount, p.bonuscount, 0, p.extralight, p.fixedcolormap, p.colormap] {
                w.i(v);
            }
            for ps in p.psprites {
                w.i(ps.state.unwrap_or(0) as i32);
                w.i(ps.tics);
                w.i(ps.sx);
                w.i(ps.sy);
            }
            w.i(p.didsecret as i32);
        }
        // world
        for s in &self.level.sectors {
            for v in [s.floorheight >> FRACBITS, s.ceilingheight >> FRACBITS, s.floorpic, s.ceilingpic, s.lightlevel, s.special, s.tag] {
                w.s(v);
            }
        }
        for l in &self.level.lines {
            w.s(l.flags);
            w.s(l.special);
            w.s(l.tag);
            for j in 0..2 {
                if l.sidenum[j] < 0 {
                    continue;
                }
                let si = &self.level.sides[l.sidenum[j] as usize];
                for v in [si.textureoffset >> FRACBITS, si.rowoffset >> FRACBITS, si.toptexture, si.bottomtexture, si.midtexture] {
                    w.s(v);
                }
            }
        }
        // thinkers (objects)
        for t in &self.thinkers {
            let Thinker::Mobj(id) = t else { continue };
            let m = &self.mobjs[*id as usize];
            w.b(1);
            w.pad();
            w.thinker(true);
            for v in [m.x, m.y, m.z, 0, 0, m.angle as i32, m.sprite as i32, m.frame, 0, 0, m.subsector as i32, m.floorz, m.ceilingz, m.radius, m.height, m.momx, m.momy, m.momz, m.validcount, m.kind as i32, 0, m.tics, m.state as i32, m.flags as i32, m.health, m.movedir, m.movecount, 0, m.reactiontime, m.threshold] {
                w.i(v);
            }
            w.i(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i(m.lastlook);
            let sp = m.spawnpoint;
            for v in [sp.x, sp.y, sp.angle, sp.kind, sp.options] {
                w.s(v as i32);
            }
            w.i(0); // tracer
        }
        w.b(0);
        // specials
        for (id, t) in self.thinkers.iter().enumerate() {
            match t {
                Thinker::Ceiling(c) => {
                    if c.stasis && !self.activeceilings.contains(&Some(id)) {
                        continue;
                    }
                    w.b(0);
                    w.pad();
                    w.thinker(!c.stasis);
                    for v in [c.kind as i32, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush as i32, c.direction, c.tag, c.olddirection] {
                        w.i(v);
                    }
                }
                Thinker::Door(d) => {
                    w.b(1);
                    w.pad();
                    w.thinker(true);
                    for v in [d.kind as i32, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown] {
                        w.i(v);
                    }
                }
                Thinker::Floor(f) => {
                    w.b(2);
                    w.pad();
                    w.thinker(true);
                    for v in [f.kind as i32, f.crush as i32, f.sector as i32, f.direction, f.newspecial] {
                        w.i(v);
                    }
                    w.s(f.texture);
                    w.s(0);
                    w.i(f.floordestheight);
                    w.i(f.speed);
                }
                Thinker::Plat(p) => {
                    // as in the original, platforms in stasis aren't saved
                    if p.stasis {
                        continue;
                    }
                    w.b(3);
                    w.pad();
                    w.thinker(true);
                    for v in [p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status as i32, p.oldstatus as i32, p.crush as i32, p.tag, p.kind as i32] {
                        w.i(v);
                    }
                }
                Thinker::Flash(f) => {
                    w.b(4);
                    w.pad();
                    w.thinker(true);
                    for v in [f.sector as i32, f.count, f.maxlight, f.minlight, f.maxtime, f.mintime] {
                        w.i(v);
                    }
                }
                Thinker::Strobe(f) => {
                    w.b(5);
                    w.pad();
                    w.thinker(true);
                    for v in [f.sector as i32, f.count, f.minlight, f.maxlight, f.darktime, f.brighttime] {
                        w.i(v);
                    }
                }
                Thinker::Glow(g) => {
                    w.b(6);
                    w.pad();
                    w.thinker(true);
                    for v in [g.sector as i32, g.minlight, g.maxlight, g.direction] {
                        w.i(v);
                    }
                }
                _ => {}
            }
        }
        w.b(7);
        w.b(0x1d);
        std::fs::write(path, &w.0).map_err(|e| e.to_string())
    }

    pub fn load_game_file(&mut self, path: &str) -> Result<(), String> {
        let d = std::fs::read(path).map_err(|e| e.to_string())?;
        let mut r = R { d: &d, p: SAVESTRINGSIZE };
        let mut ver = b"version 109".to_vec();
        ver.resize(VERSIONSIZE, 0);
        if d.len() < SAVESTRINGSIZE + VERSIONSIZE || d[SAVESTRINGSIZE..SAVESTRINGSIZE + VERSIONSIZE] != ver[..] {
            return Err("bad version".into());
        }
        r.p += VERSIONSIZE;
        let skill = Skill::from_i32(r.b()? as i32);
        let ep = r.b()? as i32;
        let map = r.b()? as i32;
        for i in 0..MAXPLAYERS {
            self.playeringame[i] = r.b()? != 0;
        }
        self.init_new(skill, ep, map)?;
        let a = r.b()? as i32;
        let b = r.b()? as i32;
        let c = r.b()? as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        // players
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let mut p = Player::default();
            r.i()?;
            p.playerstate = match r.i()? {
                0 => PlayerState::Live,
                1 => PlayerState::Dead,
                _ => PlayerState::Reborn,
            };
            p.cmd.north = r.b()? as i8;
            p.cmd.east = r.b()? as i8;
            p.cmd.facing = r.s()? as u16;
            p.cmd.consistancy = r.s()? as i16;
            p.cmd.chatchar = r.b()?;
            p.cmd.buttons = r.b()?;
            p.viewz = r.i()?;
            p.viewheight = r.i()?;
            p.deltaviewheight = r.i()?;
            p.bob = r.i()?;
            p.health = r.i()?;
            p.armorpoints = r.i()?;
            p.armortype = r.i()?;
            for k in 0..NUMPOWERS {
                p.powers[k] = r.i()?;
            }
            for k in 0..6 {
                p.cards[k] = r.i()? != 0;
            }
            p.backpack = r.i()? != 0;
            for k in 0..4 {
                p.frags[k] = r.i()?;
            }
            p.readyweapon = (r.i()? as usize).min(8);
            p.pendingweapon = r.i()? as usize;
            for k in 0..9 {
                p.weaponowned[k] = r.i()? != 0;
            }
            for k in 0..4 {
                p.ammo[k] = r.i()?;
            }
            for k in 0..4 {
                p.maxammo[k] = r.i()?;
            }
            p.attackdown = r.i()? != 0;
            p.usedown = r.i()? != 0;
            p.cheats = r.i()?;
            p.refire = r.i()?;
            p.killcount = r.i()?;
            p.itemcount = r.i()?;
            p.secretcount = r.i()?;
            r.i()?;
            p.damagecount = r.i()?;
            p.bonuscount = r.i()?;
            r.i()?;
            p.extralight = r.i()?;
            p.fixedcolormap = r.i()?;
            p.colormap = r.i()?;
            for k in 0..2 {
                let st = r.i()? as usize;
                p.psprites[k].state = if st != 0 && st < self.info.states.len() { Some(st) } else { None };
                p.psprites[k].tics = r.i()?;
                p.psprites[k].sx = r.i()?;
                p.psprites[k].sy = r.i()?;
            }
            p.didsecret = r.i()? != 0;
            self.players[i] = p;
        }
        // world
        for s in self.level.sectors.iter_mut() {
            s.floorheight = r.s()? << FRACBITS;
            s.ceilingheight = r.s()? << FRACBITS;
            s.floorpic = r.s()?;
            s.ceilingpic = r.s()?;
            s.lightlevel = r.s()?;
            s.special = r.s()?;
            s.tag = r.s()?;
            s.specialdata = None;
            s.soundtarget = None;
        }
        for li in 0..self.level.lines.len() {
            let l = &mut self.level.lines[li];
            l.flags = r.s()?;
            l.special = r.s()?;
            l.tag = r.s()?;
            let sn = l.sidenum;
            for j in 0..2 {
                if sn[j] < 0 {
                    continue;
                }
                let si = &mut self.level.sides[sn[j] as usize];
                si.textureoffset = r.s()? << FRACBITS;
                si.rowoffset = r.s()? << FRACBITS;
                si.toptexture = r.s()?;
                si.bottomtexture = r.s()?;
                si.midtexture = r.s()?;
            }
        }
        // thinkers
        self.thinkers.clear();
        self.mobjs.clear();
        self.blocklinks.iter_mut().for_each(|b| *b = None);
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        for p in self.players.iter_mut() {
            p.mo = None;
        }
        loop {
            match r.b()? {
                0 => break,
                1 => {
                    r.pad();
                    r.thinker()?;
                    let mut v = [0i32; 30];
                    for k in v.iter_mut() {
                        *k = r.i()?;
                    }
                    let player = r.i()?;
                    let lastlook = r.i()?;
                    let mut sp = [0i16; 5];
                    for k in sp.iter_mut() {
                        *k = r.s()? as i16;
                    }
                    r.i()?;
                    let id = self.mobjs.len() as MobjId;
                    let kind = (v[19] as usize).min(self.info.mobjinfo.len() - 1);
                    let state = (v[22] as usize).min(self.info.states.len() - 1);
                    let player = if player > 0 && player <= 4 { Some(player as usize - 1) } else { None };
                    self.mobjs.push(Mobj {
                        x: v[0],
                        y: v[1],
                        z: v[2],
                        angle: v[5] as u32,
                        sprite: v[6] as usize,
                        frame: v[7],
                        bnext: None,
                        bprev: None,
                        subsector: 0,
                        floorz: v[11],
                        ceilingz: v[12],
                        radius: v[13],
                        height: v[14],
                        momx: v[15],
                        momy: v[16],
                        momz: v[17],
                        validcount: v[18],
                        kind,
                        tics: v[21],
                        state,
                        flags: v[23] as u32,
                        health: v[24],
                        movedir: v[25],
                        movecount: v[26],
                        target: None,
                        reactiontime: v[28],
                        threshold: v[29],
                        player,
                        lastlook,
                        spawnpoint: MapThing { x: sp[0], y: sp[1], angle: sp[2], kind: sp[3], options: sp[4] },
                        tracer: None,
                        removed: false,
                        in_blocks: false,
                        thinker: 0,
                    });
                    if let Some(p) = player {
                        self.players[p].mo = Some(id);
                    }
                    self.set_thing_position(id);
                    let sec = self.sector_of(id);
                    let (f, c) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
                    self.mo_mut(id).floorz = f;
                    self.mo_mut(id).ceilingz = c;
                    let t = self.add_thinker(Thinker::Mobj(id));
                    self.mo_mut(id).thinker = t;
                }
                k => return Err(format!("unknown thinker class {}", k)),
            }
        }
        // specials
        loop {
            let class = r.b()?;
            if class == 7 {
                break;
            }
            r.pad();
            let active = r.thinker()?;
            match class {
                0 => {
                    let v: Vec<i32> = (0..9).map(|_| r.i()).collect::<Result<_, _>>()?;
                    let kind = match v[0] {
                        0 => CeilingType::LowerToFloor,
                        1 => CeilingType::RaiseToHighest,
                        2 => CeilingType::LowerAndCrush,
                        3 => CeilingType::CrushAndRaise,
                        4 => CeilingType::FastCrushAndRaise,
                        _ => CeilingType::SilentCrushAndRaise,
                    };
                    let sec = v[1] as usize;
                    let c = Ceiling { kind, sector: sec, bottomheight: v[2], topheight: v[3], speed: v[4], crush: v[5] != 0, direction: v[6], tag: v[7], olddirection: v[8], stasis: !active };
                    let id = self.add_thinker(Thinker::Ceiling(c));
                    self.level.sectors[sec].specialdata = Some(id);
                    if let Some(a) = self.activeceilings.iter_mut().find(|a| a.is_none()) {
                        *a = Some(id);
                    }
                }
                1 => {
                    let v: Vec<i32> = (0..7).map(|_| r.i()).collect::<Result<_, _>>()?;
                    use DoorType::*;
                    let kind = [Normal, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose][(v[0] as usize).min(7)];
                    let sec = v[1] as usize;
                    let d = Door { kind, sector: sec, topheight: v[2], speed: v[3], direction: v[4], topwait: v[5], topcountdown: v[6] };
                    let id = self.add_thinker(Thinker::Door(d));
                    self.level.sectors[sec].specialdata = Some(id);
                }
                2 => {
                    let v: Vec<i32> = (0..5).map(|_| r.i()).collect::<Result<_, _>>()?;
                    let texture = r.s()?;
                    r.s()?;
                    let dest = r.i()?;
                    let speed = r.i()?;
                    use FloorType::*;
                    let kinds = [LowerFloor, LowerFloorToLowest, TurboLower, RaiseFloor, RaiseFloorToNearest, RaiseToTexture, LowerAndChange, RaiseFloor24, RaiseFloor24AndChange, RaiseFloorCrush, RaiseFloorTurbo, DonutRaise, RaiseFloor512];
                    let sec = v[2] as usize;
                    let f = FloorMove { kind: kinds[(v[0] as usize).min(12)], crush: v[1] != 0, sector: sec, direction: v[3], newspecial: v[4], texture, floordestheight: dest, speed };
                    let id = self.add_thinker(Thinker::Floor(f));
                    self.level.sectors[sec].specialdata = Some(id);
                }
                3 => {
                    let v: Vec<i32> = (0..11).map(|_| r.i()).collect::<Result<_, _>>()?;
                    let st = |n: i32| match n {
                        0 => PlatStatus::Up,
                        1 => PlatStatus::Down,
                        2 => PlatStatus::Waiting,
                        _ => PlatStatus::InStasis,
                    };
                    use PlatType::*;
                    let kind = [PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS][(v[10] as usize).min(4)];
                    let sec = v[0] as usize;
                    let p = Plat { sector: sec, speed: v[1], low: v[2], high: v[3], wait: v[4], count: v[5], status: st(v[6]), oldstatus: st(v[7]), crush: v[8] != 0, tag: v[9], kind, stasis: !active };
                    let id = self.add_thinker(Thinker::Plat(p));
                    self.level.sectors[sec].specialdata = Some(id);
                    self.add_active_plat(id);
                }
                4 => {
                    let v: Vec<i32> = (0..6).map(|_| r.i()).collect::<Result<_, _>>()?;
                    self.add_thinker(Thinker::Flash(LightFlash { sector: v[0] as usize, count: v[1], maxlight: v[2], minlight: v[3], maxtime: v[4], mintime: v[5] }));
                }
                5 => {
                    let v: Vec<i32> = (0..6).map(|_| r.i()).collect::<Result<_, _>>()?;
                    self.add_thinker(Thinker::Strobe(Strobe { sector: v[0] as usize, count: v[1], minlight: v[2], maxlight: v[3], darktime: v[4], brighttime: v[5] }));
                }
                6 => {
                    let v: Vec<i32> = (0..4).map(|_| r.i()).collect::<Result<_, _>>()?;
                    self.add_thinker(Thinker::Glow(Glow { sector: v[0] as usize, minlight: v[1], maxlight: v[2], direction: v[3] }));
                }
                k => return Err(format!("unknown special class {}", k)),
            }
        }
        if r.b()? != 0x1d {
            return Err("bad savegame".into());
        }
        self.new_body = true;
        self.game_loaded = true;
        Ok(())
    }
}
