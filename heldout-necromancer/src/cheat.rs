//! Cheat sequence matching and dispatch (spec ch10 §10.1.11, ch01 §12).
use crate::game::*;
use crate::tables::*;

/// Letters, then `params` free characters.
#[derive(Default)]
pub struct Cheat {
    seq: &'static [u8],
    params: usize,
    pos: usize,
    got: Vec<u8>,
}

impl Cheat {
    const fn new(seq: &'static [u8], params: usize) -> Cheat {
        Cheat { seq, params, pos: 0, got: Vec::new() }
    }
    /// cht_CheckCheat: a mismatch restarts without re-testing the key.
    pub fn check(&mut self, key: u8) -> bool {
        if self.pos < self.seq.len() {
            if key == self.seq[self.pos] {
                self.pos += 1;
                if self.pos == 1 {
                    self.got.clear();
                }
            } else {
                self.pos = 0;
            }
        } else {
            self.got.push(key);
            self.pos += 1;
        }
        if self.pos == self.seq.len() + self.params {
            self.pos = 0;
            return true;
        }
        false
    }
}

pub struct Cheats {
    god: Cheat,
    ammo: Cheat,
    keys: Cheat,
    mus: Cheat,
    noclip: [Cheat; 2],
    power: [Cheat; 6],
    behold: Cheat,
    choppers: Cheat,
    mypos: Cheat,
    clev: Cheat,
    pub amap: Cheat,
}

impl Default for Cheats {
    fn default() -> Self {
        Cheats {
            god: Cheat::new(b"iddqd", 0),
            ammo: Cheat::new(b"idfa", 0),
            keys: Cheat::new(b"idkfa", 0),
            mus: Cheat::new(b"idmus", 2),
            noclip: [Cheat::new(b"idspispopd", 0), Cheat::new(b"idclip", 0)],
            power: [
                Cheat::new(b"idbeholdv", 0),
                Cheat::new(b"idbeholds", 0),
                Cheat::new(b"idbeholdi", 0),
                Cheat::new(b"idbeholdr", 0),
                Cheat::new(b"idbeholda", 0),
                Cheat::new(b"idbeholdl", 0),
            ],
            behold: Cheat::new(b"idbehold", 0),
            choppers: Cheat::new(b"idchoppers", 0),
            mypos: Cheat::new(b"idmypos", 0),
            clev: Cheat::new(b"idclev", 2),
            amap: Cheat::new(b"iddt", 0),
        }
    }
}

impl Game {
    fn cheat_msg(&mut self, name: &str) {
        let s = self.s(name);
        self.players[self.consoleplayer].message = Some(s);
    }

    /// ST_Responder for key presses; never eats the key.
    pub fn st_key(&mut self, key: u8) {
        let mut c = std::mem::take(&mut self.st.cheats);
        if !self.netgame {
            self.st_cheats(&mut c, key);
        }
        if c.clev.check(key) {
            let (a, b) = (c.clev.got[0] as i32 - 48, c.clev.got[1] as i32 - 48);
            let (ep, map) = if self.commercial() { (1, a * 10 + b) } else { (a, b) };
            let maxep = match self.gamemode {
                SHAREWARE => 1,
                RETAIL if self.ult() => 4,
                _ => 3,
            };
            let ok = if self.commercial() { (1..=40).contains(&map) } else { (1..=maxep).contains(&ep) && (1..=9).contains(&map) };
            let lump = if self.commercial() { format!("MAP{map:02}") } else { format!("E{ep}M{map}") };
            if ok && self.wad.check(&lump).is_some() {
                self.cheat_msg("STSTR_CLEV");
                self.defered_init_new(self.gameskill, ep, map);
            }
        }
        self.st.cheats = c;
    }

    fn st_cheats(&mut self, c: &mut Cheats, key: u8) {
        let me = self.consoleplayer;
        if c.god.check(key) {
            let p = &mut self.players[me];
            p.cheats ^= CF_GODMODE;
            if p.cheats & CF_GODMODE != 0 {
                p.health = 100;
                let mo = p.mo;
                if mo != NIL {
                    self.mo[mo].health = 100;
                }
                self.cheat_msg("STSTR_DQDON");
            } else {
                self.cheat_msg("STSTR_DQDOFF");
            }
        } else if c.ammo.check(key) {
            self.give_all(false);
            self.cheat_msg("STSTR_FAADDED");
        } else if c.keys.check(key) {
            self.give_all(true);
            self.cheat_msg("STSTR_KFAADDED");
        } else if c.mus.check(key) {
            let (x, y) = (c.mus.got[0] as i32 - 48, c.mus.got[1] as i32 - 48);
            let (n, m) = if self.commercial() || !self.ult() {
                (x * 10 + y, mus_runnin as i32 + x * 10 + y - 1)
            } else {
                ((x - 1) * 9 + y - 1, mus_e1m1 as i32 + (x - 1) * 9 + y - 1)
            };
            if n > 35 || m < 1 || m >= MUSIC.len() as i32 {
                self.cheat_msg("STSTR_NOMUS");
            } else {
                self.cheat_msg("STSTR_MUS");
                self.s_change_music(m as usize, true);
            }
        } else if c.noclip[0].check(key) || c.noclip[1].check(key) {
            self.players[me].cheats ^= CF_NOCLIP;
            let on = self.players[me].cheats & CF_NOCLIP != 0;
            self.cheat_msg(if on { "STSTR_NCON" } else { "STSTR_NCOFF" });
        }
        for i in 0..6 {
            if c.power[i].check(key) {
                if self.players[me].powers[i] == 0 {
                    self.give_power(me, i);
                } else {
                    self.players[me].powers[i] = (i != PW_STRENGTH) as i32;
                }
                self.cheat_msg("STSTR_BEHOLDX");
            }
        }
        if c.behold.check(key) {
            self.cheat_msg("STSTR_BEHOLD");
        } else if c.choppers.check(key) {
            self.players[me].weaponowned[WP_CHAINSAW as usize] = true;
            self.players[me].powers[PW_INVULNERABILITY] = 1;
            self.cheat_msg("STSTR_CHOPPERS");
        } else if c.mypos.check(key) {
            let m = &self.mo[self.players[me].mo];
            self.players[me].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y));
        }
    }

    fn give_all(&mut self, keys: bool) {
        let p = &mut self.players[self.consoleplayer];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; 9];
        p.ammo = p.maxammo;
        if keys {
            p.cards = [true; 6];
        }
    }
}
