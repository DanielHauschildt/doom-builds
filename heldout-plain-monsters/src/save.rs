//! Savegames (spec/12 §4).
use crate::fixed::*;
use crate::game::*;
use crate::menu::save_name;
use crate::spec::*;

#[derive(Default)]
struct Out(Vec<u8>);
impl Out {
    fn b(&mut self, v: u8) {
        self.0.push(v);
    }
    fn h(&mut self, v: i32) {
        self.0.extend((v as i16).to_le_bytes());
    }
    fn w(&mut self, v: i32) {
        self.0.extend(v.to_le_bytes());
    }
    fn ws(&mut self, v: &[i32]) {
        v.iter().for_each(|&v| self.w(v));
    }
    fn pad(&mut self) {
        while self.0.len() & 3 != 0 {
            self.b(0);
        }
    }
}
struct In<'a>(&'a [u8], usize);
impl In<'_> {
    fn take<const N: usize>(&mut self) -> [u8; N] {
        let Some(s) = self.0.get(self.1..self.1 + N) else { fatal("Bad savegame") };
        self.1 += N;
        s.try_into().unwrap()
    }
    fn b(&mut self) -> u8 {
        self.take::<1>()[0]
    }
    fn h(&mut self) -> i32 {
        i16::from_le_bytes(self.take()) as i32
    }
    fn w(&mut self) -> i32 {
        i32::from_le_bytes(self.take())
    }
    fn ws<const N: usize>(&mut self) -> [i32; N] {
        std::array::from_fn(|_| self.w())
    }
    fn bools<const N: usize>(&mut self) -> [bool; N] {
        std::array::from_fn(|_| self.w() != 0)
    }
    fn pad(&mut self) {
        self.1 = (self.1 + 3) & !3;
    }
}
fn version_string(v: u8) -> [u8; 16] {
    let mut r = [0; 16];
    let s = format!("version {v}");
    r[..s.len()].copy_from_slice(s.as_bytes());
    r
}
/// Looks up an enum value by its number.
fn pick<T: Copy>(all: &[T], i: i32) -> T {
    *all.get(i as usize).unwrap_or_else(|| fatal("Bad savegame"))
}
const DOORS: [DoorType; 8] = {
    use DoorType::*;
    [Normal, Close30ThenOpen, Close, Open, RaiseIn5Mins, BlazeRaise, BlazeOpen, BlazeClose]
};
const FLOORS: [FloorType; 13] = {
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
};
const CEILINGS: [CeilingType; 6] = {
    use CeilingType::*;
    [LowerToFloor, RaiseToHighest, LowerAndCrush, CrushAndRaise, FastCrushAndRaise, SilentCrushAndRaise]
};
const PLATS: [PlatType; 5] = {
    use PlatType::*;
    [PerpetualRaise, DownWaitUpStay, RaiseAndChange, RaiseToNearestAndChange, BlazeDWUS]
};

impl Game {
    pub fn g_do_save_game(&mut self) {
        let mut o = Out::default();
        let mut desc: Vec<u8> = self.savedescription.bytes().take(23).collect();
        desc.resize(24, 0);
        o.0.extend(&desc);
        o.0.extend(version_string(self.vanilla_version_code()));
        o.0.extend([self.gameskill as u8, self.gameepisode as u8, self.gamemap as u8]);
        o.0.extend(self.playeringame.map(|b| b as u8));
        o.0.extend([(self.leveltime >> 16) as u8, (self.leveltime >> 8) as u8, self.leveltime as u8]);
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let p = &self.players[i];
            o.pad();
            o.ws(&[0, p.playerstate]);
            o.b(p.cmd.forwardmove as u8);
            o.b(p.cmd.sidemove as u8);
            o.h(p.cmd.angleturn as i32);
            o.h(p.cmd.consistancy as i32);
            o.b(p.cmd.chatchar);
            o.b(p.cmd.buttons);
            o.ws(&[p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype]);
            o.ws(&p.powers);
            o.ws(&p.cards.map(|b| b as i32));
            o.w(p.backpack as i32);
            o.ws(&p.frags);
            o.ws(&[p.readyweapon, p.pendingweapon]);
            o.ws(&p.weaponowned.map(|b| b as i32));
            o.ws(&p.ammo);
            o.ws(&p.maxammo);
            o.ws(&[p.attackdown as i32, p.usedown as i32, p.cheats, p.refire, p.killcount, p.itemcount, p.secretcount]);
            o.ws(&[0, p.damagecount, p.bonuscount, 0, p.extralight, p.fixedcolormap, 0]);
            for s in &p.psprites {
                o.ws(&[s.state.unwrap_or(0), s.tics, s.sx, s.sy]);
            }
            o.w(p.didsecret as i32);
        }
        for s in &self.sectors {
            for v in [s.floorheight >> 16, s.ceilingheight >> 16, s.floorpic, s.ceilingpic, s.lightlevel, s.special, s.tag] {
                o.h(v);
            }
        }
        for l in &self.lines {
            [l.flags, l.special, l.tag].into_iter().for_each(|v| o.h(v));
            for n in l.sidenum.into_iter().filter(|&n| n >= 0) {
                let s = &self.sides[n as usize];
                for v in [s.textureoffset >> 16, s.rowoffset >> 16, s.toptexture, s.bottomtexture, s.midtexture] {
                    o.h(v);
                }
            }
        }
        for mo in self.live_mobjs().collect::<Vec<_>>() {
            let m = &self.mobjs[mo];
            o.b(1);
            o.pad();
            o.ws(&[0, 0, 1, m.x, m.y, m.z, 0, 0, m.angle as i32, m.sprite, m.frame, 0, 0, 0, m.floorz, m.ceilingz]);
            o.ws(&[m.radius, m.height, m.momx, m.momy, m.momz, 0, m.typ, 0, m.tics, m.state, m.flags, m.health]);
            o.ws(&[m.movedir, m.movecount, 0, m.reactiontime, m.threshold, m.player.map_or(0, |p| p as i32 + 1), m.lastlook]);
            let s = &m.spawnpoint;
            [s.x, s.y, s.angle, s.typ, s.options, 0].into_iter().for_each(|v| o.h(v as i32));
            o.w(0);
        }
        o.b(0);
        for t in &self.thinkers {
            let Thinker::Spec(id) = *t else { continue };
            let s = &self.specs[id];
            let run = (s.state == SpecState::Active) as i32;
            let (class, f): (u8, Vec<i32>) = match s.kind {
                _ if s.state == SpecState::Removed => continue,
                Kind::Ceiling(c) => (
                    0,
                    vec![
                        c.typ as i32,
                        c.sector as i32,
                        c.bottomheight,
                        c.topheight,
                        c.speed,
                        c.crush,
                        c.direction,
                        c.tag,
                        c.olddirection,
                    ],
                ),
                _ if run == 0 => continue,
                Kind::Door(d) => {
                    (1, vec![d.typ as i32, d.sector as i32, d.topheight, d.speed, d.direction, d.topwait, d.topcountdown])
                }
                Kind::Floor(f) => (
                    2,
                    vec![
                        f.typ as i32,
                        f.crush,
                        f.sector as i32,
                        f.direction,
                        f.newspecial,
                        f.texture,
                        f.floordestheight,
                        f.speed,
                    ],
                ),
                Kind::Plat(p) => (
                    3,
                    vec![
                        p.sector as i32,
                        p.speed,
                        p.low,
                        p.high,
                        p.wait,
                        p.count,
                        p.status,
                        p.oldstatus,
                        p.crush,
                        p.tag,
                        p.typ as i32,
                    ],
                ),
                Kind::Flash { sector, count, maxlight, minlight, maxtime, mintime } => {
                    (4, vec![sector as i32, count, maxlight, minlight, maxtime, mintime])
                }
                Kind::Strobe { sector, count, minlight, maxlight, darktime, brighttime } => {
                    (5, vec![sector as i32, count, minlight, maxlight, darktime, brighttime])
                }
                Kind::Glow { sector, minlight, maxlight, direction } => {
                    (6, vec![sector as i32, minlight, maxlight, direction])
                }
                Kind::Flicker { .. } => continue,
            };
            o.b(class);
            o.pad();
            o.ws(&[0, 0, run]);
            o.ws(&f);
        }
        o.b(7);
        o.b(0x1d);
        if o.0.len() > 0x2C000 {
            fatal("Savegame buffer overrun");
        }
        let name = save_name(self.savegameslot as usize);
        if let Err(e) = std::fs::write(&name, &o.0) {
            eprintln!("cannot write {name}: {e}");
        }
        self.gameaction = GameAction::Nothing;
        self.savedescription.clear();
        self.players[self.consoleplayer].message = Some(self.string("GGSAVED"));
        self.fill_back_screen();
    }

    pub fn g_do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let data = std::fs::read(&self.loadname)
            .unwrap_or_else(|e| fatal(&format!("Couldn't read file {}: {e}", self.loadname)));
        let mut i = In(&data, 24);
        if i.take::<16>() != version_string(self.vanilla_version_code()) {
            return;
        }
        let [sk, ep, map] = i.take::<3>().map(|b| b as i32);
        self.gameskill = sk;
        self.playeringame = i.take::<4>().map(|b| b != 0);
        self.g_init_new(sk, ep, map);
        let t = i.take::<3>().map(|b| b as i32);
        self.leveltime = t[0] << 16 | t[1] << 8 | t[2];
        for n in 0..4 {
            if !self.playeringame[n] {
                continue;
            }
            i.pad();
            let mut p = Player::default();
            i.w();
            p.playerstate = i.w();
            p.cmd = TicCmd {
                forwardmove: i.b() as i8,
                sidemove: i.b() as i8,
                angleturn: i.h() as i16,
                consistancy: i.h() as i16,
                chatchar: i.b(),
                buttons: i.b(),
            };
            [p.viewz, p.viewheight, p.deltaviewheight, p.bob, p.health, p.armorpoints, p.armortype] = i.ws();
            p.powers = i.ws();
            p.cards = i.bools();
            p.backpack = i.w() != 0;
            p.frags = i.ws();
            [p.readyweapon, p.pendingweapon] = i.ws();
            p.weaponowned = i.bools();
            p.ammo = i.ws();
            p.maxammo = i.ws();
            [p.attackdown, p.usedown] = i.bools();
            [p.cheats, p.refire, p.killcount, p.itemcount, p.secretcount] = i.ws();
            [_, p.damagecount, p.bonuscount, _, p.extralight, p.fixedcolormap, _] = i.ws();
            for s in &mut p.psprites {
                let [st, tics, sx, sy] = i.ws();
                *s = PspDef { state: (st != 0).then_some(st), tics, sx, sy };
            }
            p.didsecret = i.w() != 0;
            self.players[n] = p;
        }
        for s in &mut self.sectors {
            s.floorheight = i.h() << 16;
            s.ceilingheight = i.h() << 16;
            [s.floorpic, s.ceilingpic, s.lightlevel, s.special, s.tag] = std::array::from_fn(|_| i.h());
            s.specialdata = None;
            s.soundtarget = None;
        }
        for l in &mut self.lines {
            [l.flags, l.special, l.tag] = std::array::from_fn(|_| i.h());
            for n in l.sidenum.into_iter().filter(|&n| n >= 0) {
                let s = &mut self.sides[n as usize];
                s.textureoffset = i.h() << 16;
                s.rowoffset = i.h() << 16;
                [s.toptexture, s.bottomtexture, s.midtexture] = std::array::from_fn(|_| i.h());
            }
        }
        for mo in self.live_mobjs().collect::<Vec<_>>() {
            self.p_remove_mobj(mo);
        }
        self.thinkers.clear();
        self.specs.clear();
        loop {
            match i.b() {
                0 => break,
                1 => {}
                n => fatal(&format!("Unknown tclass {n} in savegame")),
            }
            i.pad();
            let a: [i32; 35] = i.ws();
            let s: [i16; 6] = std::array::from_fn(|_| i.h() as i16);
            i.w();
            let m = Mobj {
                x: a[3],
                y: a[4],
                z: a[5],
                angle: a[8] as u32,
                sprite: a[9],
                frame: a[10],
                radius: a[16],
                height: a[17],
                momx: a[18],
                momy: a[19],
                momz: a[20],
                typ: a[22],
                tics: a[24],
                state: a[25],
                flags: a[26],
                health: a[27],
                movedir: a[28],
                movecount: a[29],
                reactiontime: a[31],
                threshold: a[32],
                player: (a[33] != 0).then_some((a[33] - 1) as usize),
                lastlook: a[34],
                spawnpoint: MapThing { x: s[0], y: s[1], angle: s[2], typ: s[3], options: s[4] },
                ..Default::default()
            };
            let player = m.player;
            self.mobjs.push(m);
            let mo = self.mobjs.len() - 1;
            if let Some(p) = player {
                self.players[p].mo = Some(mo);
            }
            self.p_set_thing_position(mo);
            let sec = self.mo_sector(mo);
            self.mobjs[mo].floorz = self.sectors[sec].floorheight;
            self.mobjs[mo].ceilingz = self.sectors[sec].ceilingheight;
            self.thinkers.push(Thinker::Mobj(mo));
        }
        loop {
            let class = i.b();
            if class == 7 {
                break;
            }
            i.pad();
            let [_, _, run] = i.ws::<3>();
            let sec = |n: i32| n as usize;
            let (kind, s, mover) = match class {
                0 => {
                    let [t, s, bottomheight, topheight, speed, crush, direction, tag, olddirection] = i.ws();
                    let typ = pick(&CEILINGS, t);
                    let c = Ceiling { typ, sector: sec(s), bottomheight, topheight, speed, crush, direction, tag, olddirection };
                    (Kind::Ceiling(c), s, true)
                }
                1 => {
                    let [t, s, topheight, speed, direction, topwait, topcountdown] = i.ws();
                    let d = Door { typ: pick(&DOORS, t), sector: sec(s), topheight, speed, direction, topwait, topcountdown };
                    (Kind::Door(d), s, true)
                }
                2 => {
                    let [t, crush, s, direction, newspecial, tex, floordestheight, speed] = i.ws();
                    let typ = pick(&FLOORS, t);
                    let texture = tex as i16 as i32;
                    let f = Floor { typ, crush, sector: sec(s), direction, newspecial, texture, floordestheight, speed };
                    (Kind::Floor(f), s, true)
                }
                3 => {
                    let [s, speed, low, high, wait, count, status, oldstatus, crush, tag, t] = i.ws();
                    let typ = pick(&PLATS, t);
                    (Kind::Plat(Plat { sector: sec(s), speed, low, high, wait, count, status, oldstatus, crush, tag, typ }), s, true)
                }
                4 => {
                    let [s, count, maxlight, minlight, maxtime, mintime] = i.ws();
                    (Kind::Flash { sector: sec(s), count, maxlight, minlight, maxtime, mintime }, s, false)
                }
                5 => {
                    let [s, count, minlight, maxlight, darktime, brighttime] = i.ws();
                    (Kind::Strobe { sector: sec(s), count, minlight, maxlight, darktime, brighttime }, s, false)
                }
                6 => {
                    let [s, minlight, maxlight, direction] = i.ws();
                    (Kind::Glow { sector: sec(s), minlight, maxlight, direction }, s, false)
                }
                n => fatal(&format!("P_UnarchiveSpecials:Unknown tclass {n} in savegame")),
            };
            if sec(s) >= self.sectors.len() {
                fatal("Bad savegame");
            }
            let id = self.specs.len();
            let stasis = class == 0 && run == 0;
            self.specs.push(Spec { state: if stasis { SpecState::Stasis } else { SpecState::Active }, kind });
            self.thinkers.push(Thinker::Spec(id));
            if mover {
                self.sectors[sec(s)].specialdata = Some(id);
            }
            let list = match class {
                0 => &mut self.sp.ceilings,
                3 => &mut self.sp.plats,
                _ => continue,
            };
            if let Some(slot) = list.iter_mut().find(|x| x.is_none()) {
                *slot = Some(id);
            }
        }
        if i.b() != 0x1d {
            fatal("Bad savegame");
        }
        self.r.setsizeneeded = true;
    }
}
