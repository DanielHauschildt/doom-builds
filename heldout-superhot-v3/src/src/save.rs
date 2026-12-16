//! Savegames (spec/12 4).
use crate::game::Game;
use crate::tables::*;
use crate::types::*;
use crate::wad::i32le;

const VERSION: &[u8] = b"version 109";
const MAXSIZE: usize = 0x2C000;

struct Writer(Vec<u8>);
impl Writer {
    fn pad(&mut self) {
        while self.0.len() & 3 != 0 {
            self.0.push(0);
        }
    }
    fn b(&mut self, v: i32) {
        self.0.push(v as u8);
    }
    fn s(&mut self, v: i32) {
        self.0.extend((v as i16).to_le_bytes());
    }
    fn i(&mut self, v: i32) {
        self.0.extend(v.to_le_bytes());
    }
    fn all(&mut self, v: &[i32]) {
        v.iter().for_each(|&x| self.i(x));
    }
    fn bools(&mut self, v: &[bool]) {
        v.iter().for_each(|&x| self.i(x as i32));
    }
    /// class byte, padding and thinker links of a specials record
    fn special(&mut self, class: i32, active: bool) {
        self.b(class);
        self.pad();
        self.all(&[0, 0, active as i32]);
    }
}

struct Reader<'a>(&'a [u8], usize);
impl Reader<'_> {
    fn pad(&mut self) {
        self.1 = (self.1 + 3) & !3;
    }
    fn take(&mut self, n: usize) -> &[u8] {
        let o = self.1;
        self.1 += n;
        self.0.get(o..o + n).unwrap_or_else(|| panic!("Bad savegame"))
    }
    fn b(&mut self) -> i32 {
        self.take(1)[0] as i32
    }
    fn s(&mut self) -> i32 {
        let b = self.take(2);
        i16::from_le_bytes([b[0], b[1]]) as i32
    }
    fn i(&mut self) -> i32 {
        i32le(self.take(4), 0)
    }
    fn ints<const N: usize>(&mut self) -> [i32; N] {
        std::array::from_fn(|_| self.i())
    }
    fn bools<const N: usize>(&mut self) -> [bool; N] {
        std::array::from_fn(|_| self.i() != 0)
    }
    fn sector(&mut self, n: usize) -> usize {
        let s = self.i() as usize;
        if s >= n {
            panic!("Bad savegame");
        }
        s
    }
}

impl Game {
    pub fn g_do_save_game(&mut self) {
        self.gameaction = GAction::Nothing;
        let mut w = Writer(Vec::new());
        let mut d = self.savedescription.clone().into_bytes();
        d.resize(24, 0);
        d[23] = 0;
        w.0.extend(d);
        let mut v = VERSION.to_vec();
        v.resize(16, 0);
        w.0.extend(v);
        w.b(self.gameskill);
        w.b(self.gameepisode);
        w.b(self.gamemap);
        for p in self.playeringame {
            w.b(p as i32);
        }
        for sh in [16, 8, 0] {
            w.b(self.leveltime >> sh);
        }
        self.archive_players(&mut w);
        self.archive_world(&mut w);
        self.archive_mobjs(&mut w);
        self.archive_specials(&mut w);
        w.b(0x1D);
        if w.0.len() > MAXSIZE {
            panic!("Savegame buffer overrun");
        }
        let name = crate::menu::save_name(self.savegameslot as usize);
        self.savedescription.clear();
        match std::fs::write(&name, &w.0) {
            Ok(()) => self.msg(self.consoleplayer, "GGSAVED"),
            Err(e) => eprintln!("{name}: {e}"),
        }
        self.menu.fillback = true;
    }

    fn archive_players(&self, w: &mut Writer) {
        for i in (0..4).filter(|&i| self.playeringame[i]) {
            let p = &self.players[i];
            w.pad();
            w.i(0);
            w.i(p.playerstate as i32);
            let c = p.cmd;
            w.b(c.forwardmove as i32);
            w.b(c.sidemove as i32);
            w.s(c.angleturn as i32);
            w.s(c.consistancy as i32);
            w.b(c.chatchar as i32);
            w.b(c.buttons as i32);
            w.all(&[p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype]);
            w.all(&p.powers);
            w.bools(&p.cards);
            w.i(p.backpack as i32);
            w.all(&p.frags);
            w.all(&[p.readyweapon as i32, p.pendingweapon as i32]);
            w.bools(&p.weaponowned);
            w.all(&p.ammo);
            w.all(&p.maxammo);
            w.all(&[p.attackdown as i32, p.usedown as i32, p.cheats, p.refire]);
            w.all(&[p.killcount, p.itemcount, p.secretcount, 0, p.damagecount, p.bonuscount, 0]);
            w.all(&[p.extralight, p.fixedcolormap, p.colormap]);
            for s in &p.psprites {
                w.all(&[if s.state == NIL { 0 } else { s.state as i32 }, s.tics, s.sx, s.sy]);
            }
            w.i(p.didsecret as i32);
        }
    }

    fn unarchive_players(&mut self, r: &mut Reader) {
        for i in (0..4).filter(|&i| self.playeringame[i]) {
            r.pad();
            let p = &mut self.players[i];
            p.mo = NIL;
            r.i();
            p.playerstate = match r.i() {
                0 => PState::Live,
                1 => PState::Dead,
                _ => PState::Reborn,
            };
            p.cmd = TicCmd {
                forwardmove: r.b() as i8,
                sidemove: r.b() as i8,
                angleturn: r.s() as i16,
                consistancy: r.s() as i16,
                chatchar: r.b() as u8,
                buttons: r.b() as u8,
            };
            [p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype] = r.ints();
            p.powers = r.ints();
            p.cards = r.bools();
            p.backpack = r.i() != 0;
            p.frags = r.ints();
            p.readyweapon = r.i() as usize;
            p.pendingweapon = r.i() as usize;
            p.weaponowned = r.bools();
            p.ammo = r.ints();
            p.maxammo = r.ints();
            p.attackdown = r.i() != 0;
            p.usedown = r.i() != 0;
            [p.cheats, p.refire, p.killcount, p.itemcount, p.secretcount] = r.ints();
            p.message = None;
            p.attacker = NIL;
            [_, p.damagecount, p.bonuscount, _, p.extralight, p.fixedcolormap, p.colormap] = r.ints();
            for s in &mut p.psprites {
                let st = r.i() as usize;
                s.state = if st == 0 { NIL } else { st };
                [s.tics, s.sx, s.sy] = r.ints();
            }
            p.didsecret = r.i() != 0;
        }
    }

    fn archive_world(&self, w: &mut Writer) {
        for s in &self.sectors {
            w.s(s.floorheight >> 16);
            w.s(s.ceilingheight >> 16);
            for v in [s.floorpic, s.ceilingpic, s.lightlevel, s.special, s.tag] {
                w.s(v);
            }
        }
        for l in &self.lines {
            for v in [l.flags, l.special, l.tag] {
                w.s(v);
            }
            for &n in l.sidenum.iter().filter(|&&n| n != -1) {
                let s = &self.sides[n as usize];
                for v in [s.textureoffset >> 16, s.rowoffset >> 16, s.toptexture, s.bottomtexture, s.midtexture] {
                    w.s(v);
                }
            }
        }
    }

    fn unarchive_world(&mut self, r: &mut Reader) {
        for s in &mut self.sectors {
            s.floorheight = r.s() << 16;
            s.ceilingheight = r.s() << 16;
            s.floorpic = r.s();
            s.ceilingpic = r.s();
            s.lightlevel = r.s();
            s.special = r.s();
            s.tag = r.s();
            s.specialdata = NIL;
            s.soundtarget = NIL;
        }
        for l in &mut self.lines {
            l.flags = r.s();
            l.special = r.s();
            l.tag = r.s();
            for &n in l.sidenum.iter().filter(|&&n| n != -1) {
                let s = &mut self.sides[n as usize];
                s.textureoffset = r.s() << 16;
                s.rowoffset = r.s() << 16;
                s.toptexture = r.s();
                s.bottomtexture = r.s();
                s.midtexture = r.s();
            }
        }
    }

    fn archive_mobjs(&self, w: &mut Writer) {
        for t in &self.thinkers {
            let Th::M(m) = *t else { continue };
            let m = &self.mo[m];
            if m.removed {
                continue;
            }
            w.b(1);
            w.pad();
            w.all(&[0, 0, 1, m.x, m.y, m.z, 0, 0, m.angle as i32, m.sprite, m.frame, 0, 0, 0]);
            w.all(&[m.floorz, m.ceilingz, m.radius, m.height, m.momx, m.momy, m.momz, 0, m.typ as i32, 0]);
            w.all(&[m.tics, m.state as i32, m.flags, m.health, m.movedir, m.movecount, 0]);
            let player = if m.player == NIL { 0 } else { m.player as i32 + 1 };
            w.all(&[m.reactiontime, m.threshold, player, m.lastlook]);
            let s = m.spawnpoint;
            for v in [s.x, s.y, s.angle, s.typ, s.options, 0] {
                w.s(v);
            }
            w.i(0);
        }
        w.b(0);
    }

    fn unarchive_mobjs(&mut self, r: &mut Reader) {
        for t in self.thinkers.clone() {
            if let Th::M(m) = t {
                if !self.mo[m].removed {
                    self.p_remove_mobj(m);
                }
            }
        }
        self.thinkers.clear();
        self.sp.clear();
        loop {
            match r.b() {
                0 => return,
                1 => {}
                c => panic!("Unknown tclass {c} in savegame"),
            }
            r.pad();
            let a: [i32; 35] = r.ints();
            let sp: [i32; 6] = std::array::from_fn(|_| r.s());
            r.i();
            let (typ, state) = (a[22] as usize, a[25] as usize);
            if typ >= self.mobjinfo.len() || state >= self.states.len() || !(0..=4).contains(&a[33]) {
                panic!("Bad savegame");
            }
            let m = self.mo.len();
            let player = if a[33] == 0 { NIL } else { a[33] as usize - 1 };
            self.mo.push(Mobj {
                removed: false,
                x: a[3],
                y: a[4],
                z: a[5],
                snext: NIL,
                sprev: NIL,
                angle: a[8] as u32,
                sprite: a[9],
                frame: a[10],
                bnext: NIL,
                bprev: NIL,
                subsector: 0,
                floorz: 0,
                ceilingz: 0,
                radius: a[16],
                height: a[17],
                momx: a[18],
                momy: a[19],
                momz: a[20],
                typ,
                tics: a[24],
                state,
                flags: a[26],
                health: a[27],
                movedir: a[28],
                movecount: a[29],
                target: NIL,
                reactiontime: a[31],
                threshold: a[32],
                player,
                lastlook: a[34],
                spawnpoint: MapThing { x: sp[0], y: sp[1], angle: sp[2], typ: sp[3], options: sp[4] },
                tracer: NIL,
            });
            if player != NIL {
                self.players[player].mo = m;
            }
            self.p_set_thing_position(m);
            let s = &self.sectors[self.mo_sector(m)];
            let (f, c) = (s.floorheight, s.ceilingheight);
            self.mo[m].floorz = f;
            self.mo[m].ceilingz = c;
            self.thinkers.push(Th::M(m));
        }
    }

    fn archive_specials(&self, w: &mut Writer) {
        for t in &self.thinkers {
            let Th::S(i) = *t else { continue };
            let s = &self.sp[i];
            if s.removed {
                continue;
            }
            match s.sp {
                Sp::Ceiling(c) => {
                    w.special(0, !s.stasis);
                    w.all(&[c.typ, c.sector as i32, c.bottomheight, c.topheight, c.speed, c.crush, c.direction]);
                    w.all(&[c.tag, c.olddirection]);
                }
                Sp::Door(d) => {
                    w.special(1, true);
                    w.all(&[d.typ, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown]);
                }
                Sp::Floor(f) => {
                    w.special(2, true);
                    w.all(&[f.typ, f.crush, f.sector as i32, f.direction, f.newspecial]);
                    w.s(f.texture);
                    w.s(0);
                    w.all(&[f.dest, f.speed]);
                }
                // platforms in stasis are lost, as in the original
                Sp::Plat(p) if !s.stasis => {
                    w.special(3, true);
                    w.all(&[p.sector as i32, p.speed, p.low, p.high, p.wait, p.count, p.status, p.oldstatus]);
                    w.all(&[p.crush, p.tag, p.typ]);
                }
                Sp::Flash(l) => {
                    w.special(4, true);
                    w.all(&[l.sector as i32, l.count, l.maxlight, l.minlight, l.a, l.b]);
                }
                Sp::Strobe(l) => {
                    w.special(5, true);
                    w.all(&[l.sector as i32, l.count, l.minlight, l.maxlight, l.a, l.b]);
                }
                Sp::Glow(l) => {
                    w.special(6, true);
                    w.all(&[l.sector as i32, l.minlight, l.maxlight, l.b]);
                }
                Sp::Plat(_) | Sp::Flicker(_) => {}
            }
        }
        w.b(7);
    }

    fn unarchive_specials(&mut self, r: &mut Reader) {
        let n = self.sectors.len();
        loop {
            let class = r.b();
            if class == 7 {
                return;
            }
            r.pad();
            let [_, _, func]: [i32; 3] = r.ints();
            let i = self.sp.len();
            let mut moves = NIL;
            let sp = match class {
                0 => {
                    let typ = r.i();
                    let sector = r.sector(n);
                    let [bottomheight, topheight, speed, crush, direction, tag, olddirection] = r.ints();
                    if let Some(a) = self.activeceilings.iter_mut().find(|a| **a == NIL) {
                        *a = i;
                    }
                    moves = sector;
                    Sp::Ceiling(Ceiling {
                        typ,
                        sector,
                        bottomheight,
                        topheight,
                        speed,
                        crush,
                        direction,
                        tag,
                        olddirection,
                    })
                }
                1 => {
                    let typ = r.i();
                    let sector = r.sector(n);
                    let [topheight, speed, direction, topwait, topcountdown] = r.ints();
                    moves = sector;
                    Sp::Door(Door { typ, sector, topheight, speed, direction, topwait, topcountdown })
                }
                2 => {
                    let [typ, crush] = r.ints();
                    let sector = r.sector(n);
                    let [direction, newspecial] = r.ints();
                    let texture = r.s();
                    r.s();
                    let [dest, speed] = r.ints();
                    moves = sector;
                    Sp::Floor(Floor { typ, crush, sector, direction, newspecial, texture, dest, speed })
                }
                3 => {
                    let sector = r.sector(n);
                    let [speed, low, high, wait, count, status, oldstatus, crush, tag, typ] = r.ints();
                    if let Some(a) = self.activeplats.iter_mut().find(|a| **a == NIL) {
                        *a = i;
                    }
                    moves = sector;
                    Sp::Plat(Plat { sector, speed, low, high, wait, count, status, oldstatus, crush, tag, typ })
                }
                4 => {
                    let sector = r.sector(n);
                    let [count, maxlight, minlight, a, b] = r.ints();
                    Sp::Flash(Light { sector, count, maxlight, minlight, a, b })
                }
                5 => {
                    let sector = r.sector(n);
                    let [count, minlight, maxlight, a, b] = r.ints();
                    Sp::Strobe(Light { sector, count, maxlight, minlight, a, b })
                }
                6 => {
                    let sector = r.sector(n);
                    let [minlight, maxlight, b] = r.ints();
                    Sp::Glow(Light { sector, count: 0, maxlight, minlight, a: 0, b })
                }
                c => panic!("P_UnarchiveSpecials:Unknown tclass {c} in savegame"),
            };
            if moves != NIL {
                self.sectors[moves].specialdata = i;
            }
            self.sp.push(Special { removed: false, stasis: func == 0 && matches!(class, 0 | 3), sp });
            self.thinkers.push(Th::S(i));
        }
    }

    pub fn g_do_load_game(&mut self) {
        self.gameaction = GAction::Nothing;
        let data = match std::fs::read(&self.loadname) {
            Ok(d) => d,
            Err(e) => {
                eprintln!("{}: {e}", self.loadname);
                return;
            }
        };
        if data.len() < 51 || &data[24..24 + VERSION.len()] != VERSION || data[24 + VERSION.len()] != 0 {
            return;
        }
        let mut r = Reader(&data, 40);
        self.gameskill = r.b();
        let (ep, map) = (r.b(), r.b());
        self.playeringame = std::array::from_fn(|_| r.b() != 0);
        self.g_init_new(self.gameskill, ep, map);
        self.leveltime = r.b() << 16 | r.b() << 8 | r.b();
        self.unarchive_players(&mut r);
        self.unarchive_world(&mut r);
        self.unarchive_mobjs(&mut r);
        self.unarchive_specials(&mut r);
        if r.b() != 0x1D {
            panic!("Bad savegame");
        }
        self.menu.fillback = true;
    }
}
