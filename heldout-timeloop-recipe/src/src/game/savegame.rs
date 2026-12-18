//! Saved games (chapter 12 §4-§6) with the loop part of the variant (§8).
use super::movers::*;
use super::*;
use crate::tables::*;

struct W {
    b: Vec<u8>,
}
impl W {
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

struct R<'a> {
    b: &'a [u8],
    p: usize,
}
impl<'a> R<'a> {
    fn pad(&mut self) {
        while self.p % 4 != 0 {
            self.p += 1;
        }
    }
    fn u8(&mut self) -> u8 {
        let v = *self.b.get(self.p).unwrap_or_else(|| crate::fatal("Bad savegame"));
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
    fn archive_player(&self, w: &mut W, p: usize) {
        let pl = &self.players[p];
        w.pad();
        let start = w.b.len();
        w.i32(0);
        w.i32(match pl.playerstate {
            PlayerState::Live => 0,
            PlayerState::Dead => 1,
            PlayerState::Reborn => 2,
        });
        let c = pl.cmd;
        w.u8(c.forwardmove as u8);
        w.u8(c.sidemove as u8);
        w.i16(c.angleturn as i32);
        w.i16(c.consistancy as i32);
        w.u8(c.chatchar);
        w.u8(c.buttons);
        w.i32(pl.viewz);
        w.i32(pl.viewheight);
        w.i32(pl.deltaviewheight);
        w.i32(pl.bob);
        w.i32(pl.health);
        w.i32(pl.armorpoints);
        w.i32(pl.armortype);
        for v in pl.powers {
            w.i32(v);
        }
        for v in pl.cards {
            w.i32(v as i32);
        }
        w.i32(pl.backpack as i32);
        for v in pl.frags {
            w.i32(v);
        }
        w.i32(pl.readyweapon);
        w.i32(pl.pendingweapon);
        for v in pl.weaponowned {
            w.i32(v as i32);
        }
        for v in pl.ammo {
            w.i32(v);
        }
        for v in pl.maxammo {
            w.i32(v);
        }
        w.i32(pl.attackdown as i32);
        w.i32(pl.usedown as i32);
        w.i32(pl.cheats);
        w.i32(pl.refire);
        w.i32(pl.killcount);
        w.i32(pl.itemcount);
        w.i32(pl.secretcount);
        w.i32(0);
        w.i32(pl.damagecount);
        w.i32(pl.bonuscount);
        w.i32(0);
        w.i32(pl.extralight);
        w.i32(pl.fixedcolormap);
        w.i32(pl.colormap);
        for ps in pl.psprites {
            w.i32(ps.state.unwrap_or(0));
            w.i32(ps.tics);
            w.i32(ps.sx);
            w.i32(ps.sy);
        }
        w.i32(pl.didsecret as i32);
        debug_assert_eq!(w.b.len() - start, 280);
    }

    fn unarchive_player(&mut self, r: &mut R, p: usize) {
        r.pad();
        r.skip(4);
        let mut pl = Player::default();
        pl.playerstate = match r.i32() {
            1 => PlayerState::Dead,
            2 => PlayerState::Reborn,
            _ => PlayerState::Live,
        };
        pl.cmd.forwardmove = r.u8() as i8;
        pl.cmd.sidemove = r.u8() as i8;
        pl.cmd.angleturn = r.i16() as i16;
        pl.cmd.consistancy = r.i16() as i16;
        pl.cmd.chatchar = r.u8();
        pl.cmd.buttons = r.u8();
        pl.viewz = r.i32();
        pl.viewheight = r.i32();
        pl.deltaviewheight = r.i32();
        pl.bob = r.i32();
        pl.health = r.i32();
        pl.armorpoints = r.i32();
        pl.armortype = r.i32();
        for i in 0..6 {
            pl.powers[i] = r.i32();
        }
        for i in 0..6 {
            pl.cards[i] = r.i32() != 0;
        }
        pl.backpack = r.i32() != 0;
        for i in 0..4 {
            pl.frags[i] = r.i32();
        }
        pl.readyweapon = r.i32();
        pl.pendingweapon = r.i32();
        for i in 0..9 {
            pl.weaponowned[i] = r.i32() != 0;
        }
        for i in 0..4 {
            pl.ammo[i] = r.i32();
        }
        for i in 0..4 {
            pl.maxammo[i] = r.i32();
        }
        pl.attackdown = r.i32() != 0;
        pl.usedown = r.i32() != 0;
        pl.cheats = r.i32();
        pl.refire = r.i32();
        pl.killcount = r.i32();
        pl.itemcount = r.i32();
        pl.secretcount = r.i32();
        r.skip(4);
        pl.damagecount = r.i32();
        pl.bonuscount = r.i32();
        r.skip(4);
        pl.extralight = r.i32();
        pl.fixedcolormap = r.i32();
        pl.colormap = r.i32();
        for i in 0..2 {
            let st = r.i32();
            pl.psprites[i].state = if st == 0 || st == -1 { None } else { Some(st) };
            pl.psprites[i].tics = r.i32();
            pl.psprites[i].sx = r.i32();
            pl.psprites[i].sy = r.i32();
        }
        pl.didsecret = r.i32() != 0;
        pl.turbo_mark = self.players[p].turbo_mark;
        self.players[p] = pl;
    }

    fn mover_paused(&self, m: usize) -> bool {
        match &self.movers[m].kind {
            MoverKind::Ceiling { direction, .. } => *direction == 0 && self.activeceilings.contains(&Some(m)),
            MoverKind::Plat { status, .. } => *status == 3,
            _ => false,
        }
    }

    pub fn save_game_bytes(&self, description: &str) -> Vec<u8> {
        let mut w = W { b: Vec::new() };
        let mut d = description.as_bytes().to_vec();
        d.resize(24, 0);
        w.b.extend_from_slice(&d);
        let mut v = b"version 109".to_vec();
        v.resize(16, 0);
        w.b.extend_from_slice(&v);
        w.u8(self.gameskill as u8);
        w.u8(self.gameepisode as u8);
        w.u8(self.gamemap as u8);
        for i in 0..4 {
            w.u8(self.playeringame[i] as u8);
        }
        w.u8(((self.leveltime >> 16) & 255) as u8);
        w.u8(((self.leveltime >> 8) & 255) as u8);
        w.u8((self.leveltime & 255) as u8);
        for p in 0..4 {
            if self.playeringame[p] {
                self.archive_player(&mut w, p);
            }
        }
        // map
        for s in 0..self.lev.numsectors {
            let sec = &self.lev.sectors[s];
            w.i16(sec.floorheight >> FRACBITS);
            w.i16(sec.ceilingheight >> FRACBITS);
            w.i16(sec.floorpic as i32);
            w.i16(sec.ceilingpic as i32);
            w.i16(sec.lightlevel as i32);
            w.i16(sec.special as i32);
            w.i16(sec.tag as i32);
        }
        for l in &self.lev.lines {
            w.i16(l.flags as i32);
            w.i16(l.special as i32);
            w.i16(l.tag as i32);
            for s in 0..2 {
                if l.sidenum[s] == -1 {
                    continue;
                }
                let si = &self.lev.sides[l.sidenum[s] as usize];
                w.i16(si.textureoffset >> FRACBITS);
                w.i16(si.rowoffset >> FRACBITS);
                w.i16(si.toptexture as i32);
                w.i16(si.bottomtexture as i32);
                w.i16(si.midtexture as i32);
            }
        }
        // objects
        for t in &self.thinkers {
            let Thinker::Mobj(i) = *t else { continue };
            let m = &self.mobjs[i];
            w.u8(1);
            w.pad();
            let start = w.b.len();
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
            w.i32(if self.timeloop.active { (m.ghostmarks as i32) << 1 } else { 0 });
            w.i32(m.reactiontime);
            w.i32(m.threshold);
            w.i32(m.player.map(|p| p as i32 + 1).unwrap_or(0));
            w.i32(m.lastlook);
            let sp = m.spawnpoint;
            for v in [sp.x, sp.y, sp.angle, sp.type_, sp.options] {
                w.i16(v as i32);
            }
            w.i32(0);
            debug_assert_eq!(w.b.len() - start, 154);
        }
        w.u8(0);
        // movers
        for t in &self.thinkers {
            let Thinker::Mover(m) = *t else { continue };
            let running = if self.mover_paused(m) { 0 } else { 1 };
            match self.movers[m].kind.clone() {
                MoverKind::Ceiling { type_, sector, bottomheight, topheight, speed, crush, direction, tag, olddirection } => {
                    w.u8(0);
                    w.pad();
                    w.zeros(8);
                    w.i32(running);
                    for v in [type_ as i32, sector as i32, bottomheight, topheight, speed, crush, direction, tag, olddirection] {
                        w.i32(v);
                    }
                }
                MoverKind::Door { type_, sector, topheight, speed, direction, topwait, topcountdown } => {
                    w.u8(1);
                    w.pad();
                    w.zeros(8);
                    w.i32(running);
                    for v in [type_ as i32, sector as i32, topheight, speed, direction, topwait, topcountdown] {
                        w.i32(v);
                    }
                }
                MoverKind::Floor { type_, crush, sector, direction, newspecial, texture, floordestheight, speed } => {
                    w.u8(2);
                    w.pad();
                    w.zeros(8);
                    w.i32(running);
                    for v in [type_ as i32, crush, sector as i32, direction, newspecial] {
                        w.i32(v);
                    }
                    w.i16(texture);
                    w.i32(floordestheight);
                    w.i32(speed);
                }
                MoverKind::Plat { sector, speed, low, high, wait, count, status, oldstatus, crush, tag, type_ } => {
                    if running == 0 {
                        continue;
                    }
                    w.u8(3);
                    w.pad();
                    w.zeros(8);
                    w.i32(running);
                    for v in [sector as i32, speed, low, high, wait, count, status, oldstatus, crush, tag, type_ as i32] {
                        w.i32(v);
                    }
                }
                MoverKind::Flash { sector, count, maxlight, minlight, maxtime, mintime } => {
                    w.u8(4);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [sector as i32, count, maxlight, minlight, maxtime, mintime] {
                        w.i32(v);
                    }
                }
                MoverKind::Strobe { sector, count, minlight, maxlight, darktime, brighttime } => {
                    w.u8(5);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [sector as i32, count, minlight, maxlight, darktime, brighttime] {
                        w.i32(v);
                    }
                }
                MoverKind::Glow { sector, minlight, maxlight, direction } => {
                    w.u8(6);
                    w.pad();
                    w.zeros(8);
                    w.i32(1);
                    for v in [sector as i32, minlight, maxlight, direction] {
                        w.i32(v);
                    }
                }
                MoverKind::Fire { .. } => {}
            }
        }
        w.u8(7);
        if self.timeloop.active && !self.netgame {
            w.pad();
            let tl = &self.timeloop;
            w.i32(tl.loop_number);
            w.i32(tl.total_time);
            w.i32(tl.start_position);
            for v in tl.entry.to_values() {
                w.i32(v);
            }
            for s in 0..3 {
                if let Some(list) = &tl.stored[s] {
                    for k in 0..tl.length as usize {
                        let e = list.get(k).copied().unwrap_or([0; 4]);
                        w.b.extend_from_slice(&e);
                    }
                }
            }
            w.i32(tl.current.len() as i32);
            for e in &tl.current {
                w.b.extend_from_slice(e);
            }
        }
        w.u8(0x1d);
        w.b
    }

    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = self.save_game_bytes(&self.savedescription.clone());
        let limit = if self.timeloop.active { 0x35000 } else { 0x2c000 };
        if data.len() > limit {
            crate::fatal("Savegame buffer overrun");
        }
        let name = self.save_game_name(self.savegameslot);
        if let Err(e) = std::fs::write(&name, &data) {
            self.log.push(format!("could not write {}: {}", name, e));
        }
        self.savedescription.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.info.text("GGSAVED").to_string());
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let name = self.loadgame_name.clone();
        let Ok(data) = std::fs::read(&name) else {
            crate::fatal(&format!("Couldn't read file {}", name));
        };
        if data.len() < 50 {
            return;
        }
        let mut v = b"version 109".to_vec();
        v.resize(16, 0);
        if data[24..40] != v[..] {
            return;
        }
        let mut r = R { b: &data, p: 40 };
        let skill = r.u8() as i32;
        let episode = r.u8() as i32;
        let map = r.u8() as i32;
        for i in 0..4 {
            self.playeringame[i] = r.u8() != 0;
        }
        self.tl_loading = true;
        self.init_new(skill, episode, map);
        self.tl_loading = false;
        let a = r.u8() as i32;
        let b = r.u8() as i32;
        let c = r.u8() as i32;
        self.leveltime = (a << 16) + (b << 8) + c;
        for p in 0..4 {
            if self.playeringame[p] {
                self.unarchive_player(&mut r, p);
            }
        }
        // map
        for s in 0..self.lev.numsectors {
            let fh = r.i16();
            let ch = r.i16();
            let fp = r.i16();
            let cpic = r.i16();
            let ll = r.i16();
            let sp = r.i16();
            let tg = r.i16();
            let sec = &mut self.lev.sectors[s];
            sec.floorheight = fh << FRACBITS;
            sec.ceilingheight = ch << FRACBITS;
            sec.floorpic = fp as i16;
            sec.ceilingpic = cpic as i16;
            sec.lightlevel = ll as i16;
            sec.special = sp as i16;
            sec.tag = tg as i16;
            sec.specialdata = None;
            sec.soundtarget = None;
        }
        for l in 0..self.lev.lines.len() {
            let fl = r.i16();
            let spc = r.i16();
            let tg = r.i16();
            {
                let li = &mut self.lev.lines[l];
                li.flags = fl as _;
                li.special = spc as _;
                li.tag = tg as _;
            }
            for s in 0..2 {
                let sn = self.lev.lines[l].sidenum[s];
                if sn == -1 {
                    continue;
                }
                let si = &mut self.lev.sides[sn as usize];
                si.textureoffset = r.i16() << FRACBITS;
                si.rowoffset = r.i16() << FRACBITS;
                si.toptexture = r.i16() as i16;
                si.bottomtexture = r.i16() as i16;
                si.midtexture = r.i16() as i16;
            }
        }
        // remove the fresh level's objects and movers
        let ts = self.thinkers.clone();
        for t in ts {
            if let Thinker::Mobj(i) = t {
                if !self.mobjs[i].removed {
                    self.remove_mobj(i);
                }
            }
        }
        self.thinkers.clear();
        self.movers.clear();
        self.mobjs.clear();
        self.activeceilings = [None; 30];
        self.activeplats = [None; 30];
        for p in 0..4 {
            self.players[p].mo = None;
        }
        // objects
        loop {
            let tclass = r.u8();
            if tclass == 0 {
                break;
            }
            if tclass != 1 {
                crate::fatal(&format!("Unknown tclass {} in savegame", tclass));
            }
            r.pad();
            r.skip(12);
            let mut m = Mobj::default();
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
            m.type_ = r.i32().clamp(0, self.info.mobjinfo.len() as i32 - 1) as usize;
            r.skip(4);
            m.tics = r.i32();
            m.state = r.i32();
            m.flags = r.i32();
            m.health = r.i32();
            m.movedir = r.i32();
            m.movecount = r.i32();
            m.ghostmarks = ((r.i32() >> 1) & 7) as u8;
            m.reactiontime = r.i32();
            m.threshold = r.i32();
            let pl = r.i32();
            m.lastlook = r.i32();
            m.spawnpoint = MapThing { x: r.i16() as i16, y: r.i16() as i16, angle: r.i16() as i16, type_: r.i16() as i16, options: r.i16() as i16 };
            r.skip(4);
            let idx = self.mobjs.len();
            if pl > 0 && pl <= 4 {
                m.player = Some((pl - 1) as usize);
                self.players[(pl - 1) as usize].mo = Some(idx);
            }
            self.mobjs.push(m);
            self.set_thing_position(idx);
            let sec = self.lev.subsectors[self.mobjs[idx].subsector].sector;
            self.mobjs[idx].floorz = self.lev.sectors[sec].floorheight;
            self.mobjs[idx].ceilingz = self.lev.sectors[sec].ceilingheight;
            let t = self.add_thinker(Thinker::Mobj(idx));
            self.mobjs[idx].thinker = t;
        }
        // movers
        loop {
            let tclass = r.u8();
            if tclass == 7 {
                break;
            }
            r.pad();
            r.skip(8);
            let running = r.i32() != 0;
            let kind = match tclass {
                0 => {
                    let v: Vec<i32> = (0..9).map(|_| r.i32()).collect();
                    MoverKind::Ceiling { type_: CeilingType::from(v[0]), sector: v[1] as usize, bottomheight: v[2], topheight: v[3], speed: v[4], crush: v[5], direction: v[6], tag: v[7], olddirection: v[8] }
                }
                1 => {
                    let v: Vec<i32> = (0..7).map(|_| r.i32()).collect();
                    MoverKind::Door { type_: DoorType::from(v[0]), sector: v[1] as usize, topheight: v[2], speed: v[3], direction: v[4], topwait: v[5], topcountdown: v[6] }
                }
                2 => {
                    let v: Vec<i32> = (0..5).map(|_| r.i32()).collect();
                    let tex = r.i16();
                    let dest = r.i32();
                    let speed = r.i32();
                    MoverKind::Floor { type_: FloorType::from(v[0]), crush: v[1], sector: v[2] as usize, direction: v[3], newspecial: v[4], texture: tex, floordestheight: dest, speed }
                }
                3 => {
                    let v: Vec<i32> = (0..11).map(|_| r.i32()).collect();
                    let mut status = v[6];
                    let mut old = v[7];
                    if !running && status != 3 {
                        old = status;
                        status = 3;
                    }
                    MoverKind::Plat { sector: v[0] as usize, speed: v[1], low: v[2], high: v[3], wait: v[4], count: v[5], status, oldstatus: old, crush: v[8], tag: v[9], type_: PlatType::from(v[10]) }
                }
                4 => {
                    let v: Vec<i32> = (0..6).map(|_| r.i32()).collect();
                    MoverKind::Flash { sector: v[0] as usize, count: v[1], maxlight: v[2], minlight: v[3], maxtime: v[4], mintime: v[5] }
                }
                5 => {
                    let v: Vec<i32> = (0..6).map(|_| r.i32()).collect();
                    MoverKind::Strobe { sector: v[0] as usize, count: v[1], minlight: v[2], maxlight: v[3], darktime: v[4], brighttime: v[5] }
                }
                6 => {
                    let v: Vec<i32> = (0..4).map(|_| r.i32()).collect();
                    MoverKind::Glow { sector: v[0] as usize, minlight: v[1], maxlight: v[2], direction: v[3] }
                }
                k => crate::fatal(&format!("P_UnarchiveSpecials:Unknown tclass {} in savegame", k)),
            };
            let m = self.add_mover(kind.clone());
            match kind {
                MoverKind::Ceiling { sector, .. } => {
                    self.lev.sectors[sector].specialdata = Some(m);
                    if let Some(slot) = self.activeceilings.iter().position(|c| c.is_none()) {
                        self.activeceilings[slot] = Some(m);
                    }
                }
                MoverKind::Door { sector, .. } | MoverKind::Floor { sector, .. } => {
                    self.lev.sectors[sector].specialdata = Some(m);
                }
                MoverKind::Plat { sector, .. } => {
                    self.lev.sectors[sector].specialdata = Some(m);
                    match self.activeplats.iter().position(|c| c.is_none()) {
                        Some(slot) => self.activeplats[slot] = Some(m),
                        None => crate::fatal("P_AddActivePlat: no more plats!"),
                    }
                }
                _ => {}
            }
        }
        // loop part (variant §8)
        if self.timeloop.active {
            r.pad();
            let loop_number = r.i32();
            let total = r.i32();
            let startpos = r.i32();
            let vals: Vec<i32> = (0..25).map(|_| r.i32()).collect();
            let l = self.timeloop.length.max(0) as usize;
            let mut stored: [Option<Vec<[u8; 4]>>; 3] = [None, None, None];
            for s in 0..3 {
                if self.playeringame[s + 1] {
                    let list: Vec<[u8; 4]> = (0..l).map(|_| [r.u8(), r.u8(), r.u8(), r.u8()]).collect();
                    stored[s] = Some(list);
                }
            }
            let n = r.i32().max(0) as usize;
            let current: Vec<[u8; 4]> = (0..n).map(|_| [r.u8(), r.u8(), r.u8(), r.u8()]).collect();
            let tl = &mut self.timeloop;
            tl.loop_number = loop_number;
            tl.total_time = total;
            tl.start_position = startpos;
            tl.entry = EntryValues::from_values(&vals);
            tl.stored = stored;
            tl.current = current;
        }
        if r.u8() != 0x1d {
            crate::fatal("Bad savegame");
        }
    }
}
