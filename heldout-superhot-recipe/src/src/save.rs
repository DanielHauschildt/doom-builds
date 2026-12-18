// Saved games (spec chapter 12 §4-6).
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::level::*;
use crate::sound::SoundOrigin;

struct W(Vec<u8>);
impl W {
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn i16(&mut self, v: i32) {
        self.0.extend_from_slice(&(v as i16).to_le_bytes());
    }
    fn i32(&mut self, v: i32) {
        self.0.extend_from_slice(&v.to_le_bytes());
    }
    fn pad(&mut self) {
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
        let v = *self.d.get(self.p).unwrap_or(&0);
        self.p += 1;
        v
    }
    fn i16(&mut self) -> i32 {
        let v = i16::from_le_bytes([self.b(), self.b()]);
        v as i32
    }
    fn i32(&mut self) -> i32 {
        i32::from_le_bytes([self.b(), self.b(), self.b(), self.b()])
    }
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
}

pub fn save_path(slot: i32) -> String {
    format!("doomsav{}.dsg", slot)
}

impl Game {
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut w = W(Vec::new());
        let mut desc = self.savedescription.as_bytes().to_vec();
        desc.resize(24, 0);
        w.0.extend_from_slice(&desc);
        let mut ver = b"version 109".to_vec();
        ver.resize(16, 0);
        w.0.extend_from_slice(&ver);
        w.b(self.gameskill as u8);
        w.b(self.gameepisode as u8);
        w.b(self.gamemap as u8);
        for i in 0..4 {
            w.b(self.playeringame[i] as u8);
        }
        w.b((self.leveltime >> 16) as u8);
        w.b((self.leveltime >> 8) as u8);
        w.b(self.leveltime as u8);
        // players
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            w.pad();
            let p = &self.players[i];
            w.i32(0);
            w.i32(match p.playerstate {
                PlayerState::Live => 0,
                PlayerState::Dead => 1,
                PlayerState::Reborn => 2,
            });
            w.b(p.cmd.forwardmove as u8);
            w.b(p.cmd.sidemove as u8);
            w.i16(p.cmd.angleturn as i32);
            w.i16(p.cmd.consistancy as i32);
            w.b(p.cmd.chatchar);
            w.b(p.cmd.buttons);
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
            for k in 0..6 {
                w.i32(p.cards[k] as i32);
            }
            w.i32(p.backpack as i32);
            for k in 0..4 {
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
                w.i32(if ps.state == 0 { -1 } else { ps.state });
                w.i32(ps.tics);
                w.i32(ps.sx);
                w.i32(ps.sy);
            }
            w.i32(p.didsecret as i32);
        }
        // map
        for s in 0..self.level.numsectors {
            let sec = &self.level.sectors[s];
            w.i16(sec.floorheight >> 16);
            w.i16(sec.ceilingheight >> 16);
            w.i16(sec.floorpic);
            w.i16(sec.ceilingpic);
            w.i16(sec.lightlevel);
            w.i16(sec.special);
            w.i16(sec.tag);
        }
        for l in 0..self.level.lines.len() {
            let li = &self.level.lines[l];
            w.i16(li.flags);
            w.i16(li.special);
            w.i16(li.tag);
            for k in 0..2 {
                if li.sidenum[k] == -1 {
                    continue;
                }
                let sd = &self.level.sides[li.sidenum[k] as usize];
                w.i16(sd.textureoffset >> 16);
                w.i16(sd.rowoffset >> 16);
                w.i16(sd.toptexture);
                w.i16(sd.bottomtexture);
                w.i16(sd.midtexture);
            }
        }
        // objects
        for t in 0..self.thinkers.len() {
            if let Thinker::Mobj(id) = self.thinkers[t] {
                w.b(1);
                w.pad();
                let m = &self.mobjs[id as usize];
                for _ in 0..3 {
                    w.i32(0);
                }
                w.i32(m.x);
                w.i32(m.y);
                w.i32(m.z);
                w.i32(0);
                w.i32(0);
                w.i32(m.angle as i32);
                w.i32(m.sprite);
                w.i32(m.frame);
                for _ in 0..5 {
                    w.i32(0);
                }
                w.i32(m.radius);
                w.i32(m.height);
                w.i32(m.momx);
                w.i32(m.momy);
                w.i32(m.momz);
                w.i32(0);
                w.i32(m.typ);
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
                w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
                w.i32(m.lastlook);
                let sp = m.spawnpoint;
                w.i16(sp.x as i32);
                w.i16(sp.y as i32);
                w.i16(sp.angle as i32);
                w.i16(sp.typ as i32);
                w.i16(sp.options as i32);
                w.i32(0);
            }
        }
        w.b(0);
        // movers
        for t in 0..self.thinkers.len() {
            let mi = match self.thinkers[t] {
                Thinker::Mover(m) => m as usize,
                _ => continue,
            };
            match &self.movers[mi] {
                Mover::Ceiling(c) => {
                    w.b(0);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
                    w.i32((c.direction != 0) as i32);
                    w.i32(c.typ);
                    w.i32(c.sector as i32);
                    w.i32(c.bottomheight);
                    w.i32(c.topheight);
                    w.i32(c.speed);
                    w.i32(c.crush);
                    w.i32(c.direction);
                    w.i32(c.tag);
                    w.i32(c.olddirection);
                }
                Mover::Door(d) => {
                    w.b(1);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
                    w.i32(1);
                    w.i32(d.typ);
                    w.i32(d.sector as i32);
                    w.i32(d.topheight);
                    w.i32(d.speed);
                    w.i32(d.direction);
                    w.i32(d.topwait);
                    w.i32(d.topcountdown);
                }
                Mover::Floor(f) => {
                    w.b(2);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
                    w.i32(1);
                    w.i32(f.typ);
                    w.i32(f.crush);
                    w.i32(f.sector as i32);
                    w.i32(f.direction);
                    w.i32(f.newspecial);
                    w.i16(f.texture);
                    w.i32(f.floordestheight);
                    w.i32(f.speed);
                }
                Mover::Plat(p) => {
                    if p.status == PLAT_INSTASIS {
                        continue;
                    }
                    w.b(3);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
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
                    w.i32(p.typ);
                }
                Mover::Flash(f) => {
                    w.b(4);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
                    w.i32(1);
                    w.i32(f.sector as i32);
                    w.i32(f.count);
                    w.i32(f.maxlight);
                    w.i32(f.minlight);
                    w.i32(f.maxtime);
                    w.i32(f.mintime);
                }
                Mover::Strobe(s) => {
                    w.b(5);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
                    w.i32(1);
                    w.i32(s.sector as i32);
                    w.i32(s.count);
                    w.i32(s.minlight);
                    w.i32(s.maxlight);
                    w.i32(s.darktime);
                    w.i32(s.brighttime);
                }
                Mover::Glow(g) => {
                    w.b(6);
                    w.pad();
                    w.i32(0);
                    w.i32(0);
                    w.i32(1);
                    w.i32(g.sector as i32);
                    w.i32(g.minlight);
                    w.i32(g.maxlight);
                    w.i32(g.direction);
                }
                Mover::Fire(_) => {}
            }
        }
        w.b(7);
        w.b(0x1d);
        if w.0.len() > 0x2C000 {
            fatal_error("Savegame buffer overrun");
        }
        let _ = std::fs::write(save_path(self.savegameslot), &w.0);
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("GGSAVED"));
    }

    pub fn load_game(&mut self, slot: i32) {
        self.loadgameslot = slot;
        self.gameaction = GameAction::LoadGame;
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = match std::fs::read(save_path(self.loadgameslot)) {
            Ok(d) => d,
            Err(_) => fatal_error(&format!("Couldn't read file {}", save_path(self.loadgameslot))),
        };
        if data.len() < 50 || &data[24..35] != b"version 109" || data[35] != 0 {
            return;
        }
        let mut r = R { d: &data, p: 40 };
        let skill = r.b() as i32;
        let episode = r.b() as i32;
        let map = r.b() as i32;
        for i in 0..4 {
            self.playeringame[i] = r.b() != 0;
        }
        // the skill of the file is in force before the new game starts
        self.gameskill = skill;
        self.init_new(skill, episode, map);
        let a = r.b() as i32;
        let b = r.b() as i32;
        let c = r.b() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        // players
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            r.pad();
            let mut p = Player::default();
            r.i32();
            p.playerstate = match r.i32() {
                1 => PlayerState::Dead,
                2 => PlayerState::Reborn,
                _ => PlayerState::Live,
            };
            p.cmd.forwardmove = r.b() as i8;
            p.cmd.sidemove = r.b() as i8;
            p.cmd.angleturn = r.i16() as i16;
            p.cmd.consistancy = r.i16() as i16;
            p.cmd.chatchar = r.b();
            p.cmd.buttons = r.b();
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
            for k in 0..6 {
                p.cards[k] = r.i32() != 0;
            }
            p.backpack = r.i32() != 0;
            for k in 0..4 {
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
            r.i32();
            p.damagecount = r.i32();
            p.bonuscount = r.i32();
            r.i32();
            p.extralight = r.i32();
            p.fixedcolormap = r.i32();
            p.colormap = r.i32();
            for k in 0..2 {
                let st = r.i32();
                p.psprites[k].state = if st < 0 { 0 } else { st };
                p.psprites[k].tics = r.i32();
                p.psprites[k].sx = r.i32();
                p.psprites[k].sy = r.i32();
            }
            p.didsecret = r.i32() != 0;
            self.players[i] = p;
        }
        // map
        for s in 0..self.level.numsectors {
            let fh = r.i16();
            let ch = r.i16();
            let sec = &mut self.level.sectors[s];
            sec.floorheight = fh << 16;
            sec.ceilingheight = ch << 16;
            sec.floorpic = r.i16();
            sec.ceilingpic = r.i16();
            sec.lightlevel = r.i16();
            sec.special = r.i16();
            sec.tag = r.i16();
            sec.specialdata = None;
            sec.soundtarget = None;
            sec.soundtraversed = 0;
        }
        for l in 0..self.level.lines.len() {
            let li = &mut self.level.lines[l];
            li.flags = r.i16();
            li.special = r.i16();
            li.tag = r.i16();
            let sn = li.sidenum;
            for k in 0..2 {
                if sn[k] == -1 {
                    continue;
                }
                let sd = &mut self.level.sides[sn[k] as usize];
                sd.textureoffset = r.i16() << 16;
                sd.rowoffset = r.i16() << 16;
                sd.toptexture = r.i16();
                sd.bottomtexture = r.i16();
                sd.midtexture = r.i16();
            }
        }
        // remove the fresh level's objects and movers
        for t in 0..self.thinkers.len() {
            match self.thinkers[t] {
                Thinker::Mobj(id) => self.remove_mobj(id),
                Thinker::Mover(_) => self.thinkers[t] = Thinker::Removed,
                Thinker::Removed => {}
            }
        }
        self.activeceilings = [None; crate::spec::MAXCEILINGS];
        self.activeplats = [None; crate::spec::MAXPLATS];
        self.stop_all_sounds();
        // objects
        loop {
            let tclass = r.b();
            if tclass == 0 {
                break;
            }
            if tclass != 1 {
                fatal_error(&format!("Unknown tclass {} in savegame", tclass));
            }
            r.pad();
            let mut m = Mobj::default();
            for _ in 0..3 {
                r.i32();
            }
            m.x = r.i32();
            m.y = r.i32();
            m.z = r.i32();
            r.i32();
            r.i32();
            m.angle = r.i32() as u32;
            m.sprite = r.i32();
            m.frame = r.i32();
            for _ in 0..5 {
                r.i32();
            }
            m.radius = r.i32();
            m.height = r.i32();
            m.momx = r.i32();
            m.momy = r.i32();
            m.momz = r.i32();
            r.i32();
            m.typ = r.i32();
            r.i32();
            m.tics = r.i32();
            m.state = r.i32();
            m.flags = r.i32();
            m.health = r.i32();
            m.movedir = r.i32();
            m.movecount = r.i32();
            r.i32();
            m.reactiontime = r.i32();
            m.threshold = r.i32();
            let pl = r.i32();
            m.lastlook = r.i32();
            m.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, typ: r.i16() as i16, options: r.i16() as i16 };
            r.i32();
            let id = self.mobjs.len() as MobjId;
            m.player = if pl > 0 { Some((pl - 1) as usize) } else { None };
            self.mobjs.push(m);
            self.set_thing_position(id);
            let ss = self.mobjs[id as usize].subsector;
            let sec = self.level.subsectors[ss].sector;
            let (fh, ch) = (self.level.sectors[sec].floorheight, self.level.sectors[sec].ceilingheight);
            self.mobjs[id as usize].floorz = fh;
            self.mobjs[id as usize].ceilingz = ch;
            let t = self.add_thinker(Thinker::Mobj(id));
            self.mobjs[id as usize].thinker = t;
            if pl > 0 {
                self.players[(pl - 1) as usize].mo = Some(id);
            }
        }
        // movers
        loop {
            let tclass = r.b();
            if tclass == 7 {
                break;
            }
            r.pad();
            r.i32();
            r.i32();
            let running = r.i32() != 0;
            let mover = match tclass {
                0 => Mover::Ceiling(Ceiling { typ: r.i32(), sector: r.i32() as usize, bottomheight: r.i32(), topheight: r.i32(), speed: r.i32(), crush: r.i32(), direction: r.i32(), tag: r.i32(), olddirection: r.i32() }),
                1 => Mover::Door(Door { typ: r.i32(), sector: r.i32() as usize, topheight: r.i32(), speed: r.i32(), direction: r.i32(), topwait: r.i32(), topcountdown: r.i32() }),
                2 => {
                    let typ = r.i32();
                    let crush = r.i32();
                    let sector = r.i32() as usize;
                    let direction = r.i32();
                    let newspecial = r.i32();
                    let texture = r.i16();
                    Mover::Floor(Floor { typ, crush, sector, direction, newspecial, texture, floordestheight: r.i32(), speed: r.i32() })
                }
                3 => Mover::Plat(Plat { sector: r.i32() as usize, speed: r.i32(), low: r.i32(), high: r.i32(), wait: r.i32(), count: r.i32(), status: r.i32(), oldstatus: r.i32(), crush: r.i32(), tag: r.i32(), typ: r.i32() }),
                4 => Mover::Flash(LightFlash { sector: r.i32() as usize, count: r.i32(), maxlight: r.i32(), minlight: r.i32(), maxtime: r.i32(), mintime: r.i32() }),
                5 => Mover::Strobe(Strobe { sector: r.i32() as usize, count: r.i32(), minlight: r.i32(), maxlight: r.i32(), darktime: r.i32(), brighttime: r.i32() }),
                6 => Mover::Glow(Glow { sector: r.i32() as usize, minlight: r.i32(), maxlight: r.i32(), direction: r.i32() }),
                _ => fatal_error(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", tclass)),
            };
            let _ = running;
            let idx = self.movers.len() as u32;
            let sec = match &mover {
                Mover::Ceiling(c) => Some(c.sector),
                Mover::Door(d) => Some(d.sector),
                Mover::Floor(f) => Some(f.sector),
                Mover::Plat(p) => Some(p.sector),
                _ => None,
            };
            let is_ceiling = matches!(mover, Mover::Ceiling(_));
            let is_plat = matches!(mover, Mover::Plat(_));
            self.movers.push(mover);
            let t = self.add_thinker(Thinker::Mover(idx));
            self.mover_thinker.push(t);
            if let Some(s) = sec {
                self.level.sectors[s].specialdata = Some(idx);
            }
            if is_ceiling {
                for k in 0..crate::spec::MAXCEILINGS {
                    if self.activeceilings[k].is_none() {
                        self.activeceilings[k] = Some(idx);
                        break;
                    }
                }
            }
            if is_plat {
                for k in 0..crate::spec::MAXPLATS {
                    if self.activeplats[k].is_none() {
                        self.activeplats[k] = Some(idx);
                        break;
                    }
                }
            }
        }
        if r.b() != 0x1d {
            fatal_error("Bad savegame");
        }
        let _ = SoundOrigin::None;
        let _ = Level::default;
        let _ = MF_SOLID;
    }
}
