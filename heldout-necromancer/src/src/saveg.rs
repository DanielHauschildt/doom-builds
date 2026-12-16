//! Savegames in the original file layout (spec ch12 §4).
use crate::game::*;
use crate::spec::*;

/// One routine serves both directions: `load` decides whether fields are read or written.
struct Ar {
    buf: Vec<u8>,
    pos: usize,
    load: bool,
}

impl Ar {
    fn u8(&mut self, v: &mut u8) {
        if self.load {
            *v = *self.buf.get(self.pos).unwrap_or_else(|| panic!("Bad savegame"));
        } else {
            self.buf.push(*v);
        }
        self.pos += 1;
    }
    fn i16(&mut self, v: &mut i32) {
        let mut b = (*v as i16).to_le_bytes();
        b.iter_mut().for_each(|x| self.u8(x));
        if self.load {
            *v = i16::from_le_bytes(b) as i32;
        }
    }
    fn i32(&mut self, v: &mut i32) {
        let mut b = v.to_le_bytes();
        b.iter_mut().for_each(|x| self.u8(x));
        if self.load {
            *v = i32::from_le_bytes(b);
        }
    }
    fn bool(&mut self, v: &mut bool) {
        let mut i = *v as i32;
        self.i32(&mut i);
        *v = i != 0;
    }
    fn us(&mut self, v: &mut usize) {
        let mut i = *v as i32;
        self.i32(&mut i);
        *v = i as usize;
    }
    fn us16(&mut self, v: &mut usize) {
        let mut i = *v as i32;
        self.i16(&mut i);
        *v = i as usize;
    }
    /// n pointer-sized fields without meaning
    fn skip(&mut self, n: usize) {
        for _ in 0..n {
            self.i32(&mut 0);
        }
    }
    fn pad(&mut self) {
        while self.pos & 3 != 0 {
            self.u8(&mut 0);
        }
    }
    /// An enum stored as its integer value.
    fn en<T: Copy>(&mut self, v: &mut T, all: &[T], index: i32) {
        let mut i = index;
        self.i32(&mut i);
        *v = *all.get(i as usize).unwrap_or_else(|| panic!("Bad savegame"));
    }
}

const DOORS: [DoorType; 8] = [
    DoorType::Normal,
    DoorType::Close30ThenOpen,
    DoorType::Close,
    DoorType::Open,
    DoorType::RaiseIn5Mins,
    DoorType::BlazeRaise,
    DoorType::BlazeOpen,
    DoorType::BlazeClose,
];
const FLOORS: [FloorType; 13] = [
    FloorType::LowerFloor,
    FloorType::LowerFloorToLowest,
    FloorType::TurboLower,
    FloorType::RaiseFloor,
    FloorType::RaiseFloorToNearest,
    FloorType::RaiseToTexture,
    FloorType::LowerAndChange,
    FloorType::RaiseFloor24,
    FloorType::RaiseFloor24AndChange,
    FloorType::RaiseFloorCrush,
    FloorType::RaiseFloorTurbo,
    FloorType::DonutRaise,
    FloorType::RaiseFloor512,
];
const CEILS: [CeilType; 6] = [
    CeilType::LowerToFloor,
    CeilType::RaiseToHighest,
    CeilType::LowerAndCrush,
    CeilType::CrushAndRaise,
    CeilType::FastCrushAndRaise,
    CeilType::SilentCrushAndRaise,
];
const PLATS: [PlatType; 5] = [
    PlatType::PerpetualRaise,
    PlatType::DownWaitUpStay,
    PlatType::RaiseAndChange,
    PlatType::RaiseToNearestAndChange,
    PlatType::BlazeDWUS,
];

fn ar_player(a: &mut Ar, p: &mut Player) {
    a.pad();
    a.skip(1);
    a.i32(&mut p.playerstate);
    let mut c = [p.cmd.forwardmove as u8, p.cmd.sidemove as u8, 0, 0, 0, 0, p.cmd.chatchar, p.cmd.buttons];
    c[2..4].copy_from_slice(&p.cmd.angleturn.to_le_bytes());
    c[4..6].copy_from_slice(&p.cmd.consistancy.to_le_bytes());
    c.iter_mut().for_each(|b| a.u8(b));
    p.cmd = Ticcmd {
        forwardmove: c[0] as i8,
        sidemove: c[1] as i8,
        angleturn: i16::from_le_bytes([c[2], c[3]]),
        consistancy: i16::from_le_bytes([c[4], c[5]]),
        chatchar: c[6],
        buttons: c[7],
    };
    for v in [
        &mut p.viewz,
        &mut p.viewheight,
        &mut p.deltaviewheight,
        &mut p.bob,
        &mut p.health,
        &mut p.armorpoints,
        &mut p.armortype,
    ] {
        a.i32(v);
    }
    p.powers.iter_mut().for_each(|v| a.i32(v));
    p.cards.iter_mut().for_each(|v| a.bool(v));
    a.bool(&mut p.backpack);
    p.frags.iter_mut().for_each(|v| a.i32(v));
    a.i32(&mut p.readyweapon);
    a.i32(&mut p.pendingweapon);
    p.weaponowned.iter_mut().for_each(|v| a.bool(v));
    p.ammo.iter_mut().for_each(|v| a.i32(v));
    p.maxammo.iter_mut().for_each(|v| a.i32(v));
    a.bool(&mut p.attackdown);
    a.bool(&mut p.usedown);
    for v in [&mut p.cheats, &mut p.refire, &mut p.killcount, &mut p.itemcount, &mut p.secretcount] {
        a.i32(v);
    }
    a.skip(1);
    a.i32(&mut p.damagecount);
    a.i32(&mut p.bonuscount);
    a.skip(1);
    a.i32(&mut p.extralight);
    a.i32(&mut p.fixedcolormap);
    a.i32(&mut p.colormap);
    for s in &mut p.psprites {
        a.us(&mut s.state);
        a.i32(&mut s.tics);
        a.i32(&mut s.sx);
        a.i32(&mut s.sy);
    }
    a.bool(&mut p.didsecret);
    if a.load {
        p.mo = NIL;
        p.message = None;
        p.attacker = NIL;
    }
}

fn ar_mobj(a: &mut Ar, m: &mut Mobj) {
    a.pad();
    a.skip(3);
    a.i32(&mut m.x);
    a.i32(&mut m.y);
    a.i32(&mut m.z);
    a.skip(2);
    let mut ang = m.angle as i32;
    a.i32(&mut ang);
    m.angle = ang as u32;
    a.i32(&mut m.sprite);
    a.i32(&mut m.frame);
    a.skip(3);
    a.i32(&mut m.floorz);
    a.i32(&mut m.ceilingz);
    for v in [&mut m.radius, &mut m.height, &mut m.momx, &mut m.momy, &mut m.momz] {
        a.i32(v);
    }
    a.skip(1); // validcount
    a.us(&mut m.typ);
    a.skip(1);
    a.i32(&mut m.tics);
    a.us(&mut m.state);
    for v in [&mut m.flags, &mut m.health, &mut m.movedir, &mut m.movecount] {
        a.i32(v);
    }
    a.skip(1);
    a.i32(&mut m.reactiontime);
    a.i32(&mut m.threshold);
    let mut pl = if m.player == NIL { 0 } else { m.player as i32 + 1 };
    a.i32(&mut pl);
    m.player = if pl == 0 { NIL } else { pl as usize - 1 };
    a.i32(&mut m.lastlook);
    let s = &mut m.spawnpoint;
    for v in [&mut s.x, &mut s.y, &mut s.angle, &mut s.typ, &mut s.options] {
        let mut i = *v as i32;
        a.i16(&mut i);
        *v = i as i16;
    }
    a.i16(&mut 0);
    a.skip(1);
}

/// Returns the class byte of a special, or None when it is not saved.
fn class(s: &Spec) -> Option<u8> {
    Some(match s.kind {
        Kind::Ceiling(_) => 0,
        _ if s.stasis => return None,
        Kind::Door(_) => 1,
        Kind::Floor(_) => 2,
        Kind::Plat(_) => 3,
        Kind::Flash(_) => 4,
        Kind::Strobe(_) => 5,
        Kind::Glow(_) => 6,
        Kind::Flicker(_) => return None,
    })
}

fn blank(class: u8) -> Kind {
    let b = Blink { sector: 0, count: 0, maxlight: 0, minlight: 0, a: 0, b: 0 };
    match class {
        0 => Kind::Ceiling(Ceiling {
            typ: CEILS[0],
            sector: 0,
            bottomheight: 0,
            topheight: 0,
            speed: 0,
            crush: 0,
            direction: 0,
            tag: 0,
            olddirection: 0,
        }),
        1 => Kind::Door(Door {
            typ: DOORS[0],
            sector: 0,
            topheight: 0,
            speed: 0,
            direction: 0,
            topwait: 0,
            topcountdown: 0,
        }),
        2 => Kind::Floor(Floor {
            typ: FLOORS[0],
            crush: 0,
            sector: 0,
            direction: 0,
            newspecial: 0,
            texture: 0,
            dest: 0,
            speed: 0,
        }),
        3 => Kind::Plat(Plat {
            sector: 0,
            speed: 0,
            low: 0,
            high: 0,
            wait: 0,
            count: 0,
            status: 0,
            oldstatus: 0,
            crush: 0,
            tag: 0,
            typ: PLATS[0],
        }),
        4 => Kind::Flash(b),
        5 => Kind::Strobe(b),
        6 => Kind::Glow(Glow { sector: 0, minlight: 0, maxlight: 0, direction: 0 }),
        _ => panic!("P_UnarchiveSpecials:Unknown tclass {class} in savegame"),
    }
}

fn ar_special(a: &mut Ar, s: &mut Spec) {
    a.pad();
    a.skip(2);
    let mut running = !s.stasis;
    a.bool(&mut running);
    s.stasis = !running;
    match &mut s.kind {
        Kind::Ceiling(c) => {
            let t = c.typ as i32;
            a.en(&mut c.typ, &CEILS, t);
            a.us(&mut c.sector);
            for v in [
                &mut c.bottomheight,
                &mut c.topheight,
                &mut c.speed,
                &mut c.crush,
                &mut c.direction,
                &mut c.tag,
                &mut c.olddirection,
            ] {
                a.i32(v);
            }
        }
        Kind::Door(d) => {
            let t = d.typ as i32;
            a.en(&mut d.typ, &DOORS, t);
            a.us(&mut d.sector);
            for v in [&mut d.topheight, &mut d.speed, &mut d.direction, &mut d.topwait, &mut d.topcountdown] {
                a.i32(v);
            }
        }
        Kind::Floor(f) => {
            let t = f.typ as i32;
            a.en(&mut f.typ, &FLOORS, t);
            a.i32(&mut f.crush);
            a.us(&mut f.sector);
            a.i32(&mut f.direction);
            a.i32(&mut f.newspecial);
            a.i16(&mut f.texture);
            a.i16(&mut 0);
            a.i32(&mut f.dest);
            a.i32(&mut f.speed);
        }
        Kind::Plat(p) => {
            a.us(&mut p.sector);
            for v in [
                &mut p.speed,
                &mut p.low,
                &mut p.high,
                &mut p.wait,
                &mut p.count,
                &mut p.status,
                &mut p.oldstatus,
                &mut p.crush,
                &mut p.tag,
            ] {
                a.i32(v);
            }
            let t = p.typ as i32;
            a.en(&mut p.typ, &PLATS, t);
        }
        Kind::Flash(b) => {
            a.us(&mut b.sector);
            for v in [&mut b.count, &mut b.maxlight, &mut b.minlight, &mut b.a, &mut b.b] {
                a.i32(v);
            }
        }
        Kind::Strobe(b) => {
            a.us(&mut b.sector);
            for v in [&mut b.count, &mut b.minlight, &mut b.maxlight, &mut b.a, &mut b.b] {
                a.i32(v);
            }
        }
        Kind::Glow(g) => {
            a.us(&mut g.sector);
            for v in [&mut g.minlight, &mut g.maxlight, &mut g.direction] {
                a.i32(v);
            }
        }
        Kind::Flicker(_) => {}
    }
}

impl Game {
    fn ar_world(&mut self, a: &mut Ar) {
        let fixed = |a: &mut Ar, v: &mut i32| {
            let mut i = *v >> 16;
            a.i16(&mut i);
            if a.load {
                *v = i << 16;
            }
        };
        for s in &mut self.lv.sectors {
            fixed(a, &mut s.floorheight);
            fixed(a, &mut s.ceilingheight);
            for v in [&mut s.floorpic, &mut s.ceilingpic, &mut s.lightlevel, &mut s.special, &mut s.tag] {
                a.i16(v);
            }
            if a.load {
                s.specialdata = NIL;
                s.soundtarget = NIL;
            }
        }
        for l in &mut self.lv.lines {
            for v in [&mut l.flags, &mut l.special, &mut l.tag] {
                a.i16(v);
            }
            for n in l.sidenum {
                if n == NIL {
                    continue;
                }
                let s = &mut self.lv.sides[n];
                fixed(a, &mut s.textureoffset);
                fixed(a, &mut s.rowoffset);
                a.us16(&mut s.toptexture);
                a.us16(&mut s.bottomtexture);
                a.us16(&mut s.midtexture);
            }
        }
    }

    pub fn save_bytes(&mut self) -> Vec<u8> {
        let mut b = self.savedescription.clone().into_bytes();
        b.resize(24, 0);
        b.extend(b"version 109\0\0\0\0\0");
        b.extend([self.gameskill as u8, self.gameepisode as u8, self.gamemap as u8]);
        b.extend(self.playeringame.map(|p| p as u8));
        b.extend(&self.leveltime.to_be_bytes()[1..]);
        let mut a = Ar { pos: b.len(), buf: b, load: false };
        for i in (0..4).filter(|&i| self.playeringame[i]).collect::<Vec<_>>() {
            ar_player(&mut a, &mut self.players[i].clone());
        }
        self.ar_world(&mut a);
        for t in &self.thinkers {
            if let Th::Mobj(m) = *t {
                if !self.mo[m].removed {
                    a.u8(&mut 1);
                    ar_mobj(&mut a, &mut self.mo[m].clone());
                }
            }
        }
        a.u8(&mut 0);
        for t in &self.thinkers {
            if let Th::Spec(s) = *t {
                let mut s = self.specs[s];
                if let (false, Some(mut c)) = (s.removed, class(&s)) {
                    a.u8(&mut c);
                    ar_special(&mut a, &mut s);
                }
            }
        }
        a.u8(&mut 7);
        a.u8(&mut 0x1D);
        a.buf
    }

    pub fn do_save_game(&mut self) {
        let b = self.save_bytes();
        if b.len() > 0x2C000 {
            panic!("Savegame buffer overrun");
        }
        let path = crate::menu::save_file(self.savegameslot);
        let msg = match std::fs::write(&path, b) {
            Ok(()) => self.s("GGSAVED"),
            Err(e) => format!("could not save: {e}"),
        };
        self.gameaction = Ga::Nothing;
        self.savedescription.clear();
        self.players[self.consoleplayer].message = Some(msg);
        if self.r.scaledviewwidth != 0 && !self.opts.nodraw {
            self.fill_back_screen();
        }
    }

    pub fn do_load_game(&mut self) {
        self.gameaction = Ga::Nothing;
        match std::fs::read(&self.savename) {
            Ok(b) => self.load_bytes(b),
            Err(e) => eprintln!("could not read {}: {e}", self.savename),
        }
    }

    pub fn load_bytes(&mut self, b: Vec<u8>) {
        if b.len() < 50 || !(b[24..].starts_with(b"version 109\0") || b[24..].starts_with(b"version 110\0")) {
            return;
        }
        for i in 0..4 {
            self.playeringame[i] = b[43 + i] != 0;
        }
        self.gameskill = b[40] as i32;
        self.init_new(b[40] as i32, b[41] as i32, b[42] as i32);
        self.leveltime = i32::from_be_bytes([0, b[47], b[48], b[49]]);
        let mut a = Ar { buf: b, pos: 50, load: true };
        for i in (0..4).filter(|&i| self.playeringame[i]).collect::<Vec<_>>() {
            ar_player(&mut a, &mut self.players[i]);
        }
        self.ar_world(&mut a);
        for t in std::mem::take(&mut self.thinkers) {
            if let Th::Mobj(m) = t {
                if !self.mo[m].removed {
                    self.remove_mobj(m);
                }
            }
        }
        let mut c = 0u8;
        loop {
            a.u8(&mut c);
            match c {
                0 => break,
                1 => {}
                _ => panic!("Unknown tclass {c} in savegame"),
            }
            let mut m = Mobj::default();
            ar_mobj(&mut a, &mut m);
            let id = self.mo.len();
            if m.player != NIL {
                self.players[m.player & 3].mo = id;
            }
            self.mo.push(m);
            self.set_thing_position(id);
            let s = &self.lv.sectors[self.lv.subs[self.mo[id].subsector].sector];
            let (f, ce) = (s.floorheight, s.ceilingheight);
            self.mo[id].floorz = f;
            self.mo[id].ceilingz = ce;
            self.thinkers.push(Th::Mobj(id));
        }
        loop {
            a.u8(&mut c);
            if c == 7 {
                break;
            }
            let mut s = Spec { kind: blank(c), removed: false, stasis: false };
            ar_special(&mut a, &mut s);
            let id = self.specs.len();
            match s.kind {
                Kind::Ceiling(Ceiling { sector, .. })
                | Kind::Door(Door { sector, .. })
                | Kind::Floor(Floor { sector, .. })
                | Kind::Plat(Plat { sector, .. }) => self.lv.sectors[sector].specialdata = id,
                _ => s.stasis = false,
            }
            let table = match s.kind {
                Kind::Ceiling(_) => Some(&mut self.sp.activeceilings),
                Kind::Plat(_) => Some(&mut self.sp.activeplats),
                _ => None,
            };
            if let Some(e) = table.and_then(|t| t.iter_mut().find(|e| **e == NIL)) {
                *e = id;
            }
            self.specs.push(s);
            self.thinkers.push(Th::Spec(id));
        }
        a.u8(&mut c);
        if c != 0x1D {
            panic!("Bad savegame");
        }
        self.r.setsizeneeded = true;
        self.usergame = true;
        self.disp_reset();
    }
}
