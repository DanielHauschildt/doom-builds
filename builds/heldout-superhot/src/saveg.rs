//! Chapter 12 §4: savegames. One pass description serves both directions.
use crate::game::*;
use crate::math::*;

/// Archive cursor: writes when `w`, reads otherwise.
struct Ar { d: Vec<u8>, p: usize, w: bool }
impl Ar {
    fn bytes(&mut self, b: &mut [u8]) {
        if self.w { self.d.extend_from_slice(b); }
        else {
            if self.p + b.len() > self.d.len() { fatal("Bad savegame"); }
            b.copy_from_slice(&self.d[self.p..self.p + b.len()]);
        }
        self.p += b.len();
    }
    fn i(&mut self, v: &mut i32) { let mut b = v.to_le_bytes(); self.bytes(&mut b); *v = i32::from_le_bytes(b); }
    fn s(&mut self, v: &mut i32) { let mut b = (*v as i16).to_le_bytes(); self.bytes(&mut b); *v = i16::from_le_bytes(b) as i32; }
    fn b(&mut self, v: &mut u8) { let mut b = [*v]; self.bytes(&mut b); *v = b[0]; }
    fn u(&mut self, v: &mut usize) { let mut x = *v as i32; self.i(&mut x); *v = x as usize; }
    fn f(&mut self, v: &mut bool) { let mut x = *v as i32; self.i(&mut x); *v = x != 0; }
    fn skip(&mut self, n: usize) { for _ in 0..n { self.i(&mut 0); } }
    fn pad(&mut self) { while self.p & 3 != 0 { self.b(&mut 0); } }
}
fn player(a: &mut Ar, p: &mut Player) {
    a.pad(); a.skip(1);
    a.i(&mut p.playerstate);
    let c = &mut p.cmd;
    let mut b = [c.forwardmove as u8, c.sidemove as u8, c.angleturn as u8, (c.angleturn >> 8) as u8, c.consistancy as u8, (c.consistancy >> 8) as u8, c.chatchar, c.buttons];
    a.bytes(&mut b);
    *c = TicCmd { forwardmove: b[0] as i8, sidemove: b[1] as i8, angleturn: i16::from_le_bytes([b[2], b[3]]), consistancy: i16::from_le_bytes([b[4], b[5]]), chatchar: b[6], buttons: b[7] };
    for v in [&mut p.viewz, &mut p.viewheight, &mut p.deltaviewheight, &mut p.bob, &mut p.health, &mut p.armorpoints, &mut p.armortype] { a.i(v); }
    for v in p.powers.iter_mut() { a.i(v); }
    for v in p.cards.iter_mut() { a.f(v); }
    a.f(&mut p.backpack);
    for v in p.frags.iter_mut() { a.i(v); }
    a.u(&mut p.readyweapon); a.u(&mut p.pendingweapon);
    for v in p.weaponowned.iter_mut() { a.f(v); }
    for v in p.ammo.iter_mut() { a.i(v); }
    for v in p.maxammo.iter_mut() { a.i(v); }
    a.f(&mut p.attackdown); a.f(&mut p.usedown);
    for v in [&mut p.cheats, &mut p.refire, &mut p.killcount, &mut p.itemcount, &mut p.secretcount] { a.i(v); }
    a.skip(1);
    a.i(&mut p.damagecount); a.i(&mut p.bonuscount);
    a.skip(1);
    for v in [&mut p.extralight, &mut p.fixedcolormap, &mut p.colormap] { a.i(v); }
    for s in p.psprites.iter_mut() { a.u(&mut s.state); a.i(&mut s.tics); a.i(&mut s.sx); a.i(&mut s.sy); }
    a.f(&mut p.didsecret);
    if !a.w { p.mo = NIL; p.message = None; p.attacker = NIL; }
}
fn mobj(a: &mut Ar, m: &mut Mobj) {
    a.pad(); a.skip(3);
    for v in [&mut m.x, &mut m.y, &mut m.z] { a.i(v); }
    a.skip(2);
    let mut an = m.angle as i32; a.i(&mut an); m.angle = an as u32;
    a.i(&mut m.sprite); a.i(&mut m.frame);
    a.skip(5);
    for v in [&mut m.radius, &mut m.height, &mut m.momx, &mut m.momy, &mut m.momz] { a.i(v); }
    a.skip(1); a.u(&mut m.typ); a.skip(1);
    a.i(&mut m.tics); a.u(&mut m.state);
    for v in [&mut m.flags, &mut m.health, &mut m.movedir, &mut m.movecount] { a.i(v); }
    a.skip(1);
    a.i(&mut m.reactiontime); a.i(&mut m.threshold);
    let mut p = if m.player == NIL { 0 } else { m.player as i32 + 1 };
    a.i(&mut p);
    m.player = if p == 0 { NIL } else { p as usize - 1 };
    a.i(&mut m.lastlook);
    let s = &mut m.spawnpoint;
    for v in [&mut s.x, &mut s.y, &mut s.angle, &mut s.typ, &mut s.options] { a.s(v); }
    a.s(&mut 0); a.skip(1);
}
/// The structure after the class byte; `active` is the stored function being non-zero.
fn special(a: &mut Ar, d: &mut ThData, active: &mut bool) {
    a.pad(); a.skip(2); a.f(active);
    macro_rules! ints { ($($e:expr),*) => { $( a.i(&mut $e); )* } }
    match d {
        ThData::Ceiling(c) => { ints!(c.typ); a.u(&mut c.sector); ints!(c.bottomheight, c.topheight, c.speed, c.crush, c.direction, c.tag, c.olddirection); }
        ThData::Door(c) => { ints!(c.typ); a.u(&mut c.sector); ints!(c.topheight, c.speed, c.direction, c.topwait, c.topcountdown); }
        ThData::Floor(c) => { ints!(c.typ, c.crush); a.u(&mut c.sector); ints!(c.direction, c.newspecial); a.s(&mut c.texture); a.s(&mut 0); ints!(c.dest, c.speed); }
        ThData::Plat(c) => { a.u(&mut c.sector); ints!(c.speed, c.low, c.high, c.wait, c.count, c.status, c.oldstatus, c.crush, c.tag, c.typ); }
        ThData::Flash(c) => { a.u(&mut c.sector); ints!(c.count, c.maxlight, c.minlight, c.maxtime, c.mintime); }
        ThData::Strobe(c) => { a.u(&mut c.sector); ints!(c.count, c.minlight, c.maxlight, c.darktime, c.brighttime); }
        ThData::Glow(c) => { a.u(&mut c.sector); ints!(c.minlight, c.maxlight, c.direction); }
        _ => {}
    }
}
fn version_bytes() -> [u8; 16] { let mut v = [0; 16]; v[..11].copy_from_slice(b"version 109"); v }

impl Game {
    fn arch_players_world(&mut self, a: &mut Ar) {
        for i in 0..4 { if self.playeringame[i] { player(a, &mut self.players[i]); } }
        let hi = |a: &mut Ar, v: &mut i32| { let mut x = *v >> 16; a.s(&mut x); *v = x << 16; };
        for s in self.sectors.iter_mut() {
            hi(a, &mut s.floorheight); hi(a, &mut s.ceilingheight);
            for v in [&mut s.floorpic, &mut s.ceilingpic, &mut s.lightlevel, &mut s.special, &mut s.tag] { a.s(v); }
        }
        for l in self.lines.iter_mut() {
            a.s(&mut l.flags); a.s(&mut l.special); a.s(&mut l.tag);
            for &n in &l.sidenum {
                if n == -1 { continue; }
                let s = &mut self.sides[n as usize];
                hi(a, &mut s.textureoffset); hi(a, &mut s.rowoffset);
                a.s(&mut s.top); a.s(&mut s.bottom); a.s(&mut s.mid);
            }
        }
    }
    pub fn do_save_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let mut a = Ar { d: Vec::new(), p: 0, w: true };
        let mut desc = [0u8; 24];
        for (d, b) in desc.iter_mut().take(23).zip(self.savedescription.bytes()) { *d = b; }
        a.bytes(&mut desc);
        a.bytes(&mut version_bytes());
        let t = self.leveltime;
        for v in [self.gameskill, self.gameepisode, self.gamemap] { a.b(&mut (v as u8)); }
        for p in self.playeringame { a.b(&mut (p as u8)); }
        for s in [16, 8, 0] { a.b(&mut ((t >> s) as u8)); }
        let keep = (self.sectors.clone(), self.sides.clone());
        self.arch_players_world(&mut a);
        (self.sectors, self.sides) = keep; // the fractions are lost only in the file
        for m in self.live_mobjs() { a.b(&mut 1); let mut mo = self.mobjs[m]; mobj(&mut a, &mut mo); }
        a.b(&mut 0);
        let mut t = self.thinkers[0].next;
        while t != 0 {
            let th = self.thinkers[t];
            let mut act = th.func == Func::Active;
            let class = match th.data {
                ThData::Ceiling(_) if act || self.activeceilings.contains(&t) => 0,
                ThData::Door(_) if act => 1, ThData::Floor(_) if act => 2, ThData::Plat(_) if act => 3,
                ThData::Flash(_) if act => 4, ThData::Strobe(_) if act => 5, ThData::Glow(_) if act => 6, _ => 255,
            };
            if class != 255 && th.func != Func::Removed { a.b(&mut { class }); special(&mut a, &mut { th.data }, &mut act); }
            t = th.next;
        }
        a.b(&mut 7); a.b(&mut 0x1D);
        if a.d.len() > 0x2C000 { fatal("Savegame buffer overrun"); }
        let name = format!("doomsav{}.dsg", self.savegameslot);
        // not while replaying demos headless: a recorded save command would litter the directory
        if !self.demoplayback {
            if let Err(e) = std::fs::write(&name, &a.d) { eprintln!("{name}: {e}"); }
        }
        self.savedescription.clear();
        self.set_message(self.consoleplayer, "GGSAVED");
    }
    pub fn load_game(&mut self, name: &str) { self.savename = name.to_string(); self.gameaction = GameAction::LoadGame; }
    pub fn do_load_game(&mut self) {
        self.gameaction = GameAction::Nothing;
        let Ok(d) = std::fs::read(&self.savename) else { fatal(&format!("Couldn't read file {}", self.savename)) };
        if d.len() < 50 || d[24..40] != version_bytes() { return; }
        self.gameskill = d[40] as i32;
        let (e, m) = (d[41] as i32, d[42] as i32);
        for i in 0..4 { self.playeringame[i] = d[43 + i] != 0; }
        self.init_new(self.gameskill, e, m);
        self.leveltime = (d[47] as i32) << 16 | (d[48] as i32) << 8 | d[49] as i32;
        let mut a = Ar { d, p: 50, w: false };
        self.arch_players_world(&mut a);
        for s in self.sectors.iter_mut() { s.specialdata = NIL; s.soundtarget = NIL; }
        for m in self.live_mobjs() { self.remove_mobj(m); }
        self.init_thinkers();
        loop {
            let mut c = 0;
            a.b(&mut c);
            if c == 0 { break; }
            if c != 1 { fatal(&format!("Unknown tclass {c} in savegame")); }
            let mut mo = ZERO_MOBJ;
            mobj(&mut a, &mut mo);
            if mo.typ >= self.mobjinfo.len() || mo.state >= self.states.len() || (mo.player != NIL && mo.player > 3) { fatal("Bad savegame"); }
            let i = self.mobjs.len();
            self.mobjs.push(mo);
            if mo.player != NIL { self.players[mo.player].mo = i; }
            self.set_thing_position(i);
            let s = self.mobj_sector(i);
            self.mobjs[i].floorz = self.sectors[s].floorheight;
            self.mobjs[i].ceilingz = self.sectors[s].ceilingheight;
            self.mobjs[i].th = self.add_thinker(ThData::Mobj(i));
        }
        loop {
            let (mut c, mut act) = (0, false);
            a.b(&mut c);
            let mut d = match c {
                0 => ThData::Ceiling(Ceiling::default()), 1 => ThData::Door(Door::default()), 2 => ThData::Floor(Floor::default()), 3 => ThData::Plat(Plat::default()),
                4 => ThData::Flash(Flash::default()), 5 => ThData::Strobe(Strobe::default()), 6 => ThData::Glow(Glow::default()), 7 => break,
                _ => fatal(&format!("P_UnarchiveSpecials:Unknown tclass {c} in savegame")),
            };
            special(&mut a, &mut d, &mut act);
            let t = self.add_thinker(d);
            let (sec, active) = match d {
                ThData::Ceiling(c) => (c.sector, Some(&mut self.activeceilings)), ThData::Plat(c) => (c.sector, Some(&mut self.activeplats)),
                ThData::Door(c) => (c.sector, None), ThData::Floor(c) => (c.sector, None), _ => continue,
            };
            if sec >= self.sectors.len() { fatal("Bad savegame"); }
            self.sectors[sec].specialdata = t;
            if let Some(list) = active {
                if let Some(i) = list.iter().position(|&x| x == NIL) { list[i] = t; }
                if !act { self.thinkers[t].func = Func::Null; }
            }
        }
        let mut m = 0;
        a.b(&mut m);
        if m != 0x1D { fatal("Bad savegame"); }
        self.set_sky();
        self.rend.setsizeneeded = true;
        self.ui.st = crate::st::St::default();
        self.st_start();
    }
}
/// Description of a save slot, or None when the slot is empty.
pub fn slot_name(i: usize) -> Option<String> {
    let d = std::fs::read(format!("doomsav{i}.dsg")).ok()?;
    Some(d.iter().take(24).take_while(|&&c| c != 0).map(|&c| c as char).collect())
}
