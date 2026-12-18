//! Cheats (chapter 01 §9). Filled in by the UI side.
use super::*;

/// Progress of one cheat (chapter 01 §9.1).
#[derive(Debug, Default, Clone)]
pub struct CheatSeq {
    pub pos: usize,
    pub args: Vec<u8>,
}

impl CheatSeq {
    /// Feeds one key (without Shift). Returns the extra keys when the cheat happens.
    /// `nargs` keys follow the code (idmus, idclev).
    pub fn check(&mut self, code: &[u8], nargs: usize, key: u8) -> Option<Vec<u8>> {
        if code.is_empty() && nargs == 0 {
            return Some(Vec::new());
        }
        if self.pos < code.len() {
            if key == code[self.pos] {
                self.pos += 1;
            } else {
                self.pos = 0;
            }
            if self.pos == code.len() && nargs == 0 {
                self.pos = 0;
                return Some(Vec::new());
            }
            return None;
        }
        self.args.push(key);
        if self.args.len() >= nargs {
            self.pos = 0;
            return Some(std::mem::take(&mut self.args));
        }
        None
    }
}

/// Names (DEHACKED names of chapter 15 §5) of the cheats, with original length and number of extra keys.
pub const CHEATS: [(&str, usize, usize); 17] = [
    ("God mode", 5, 0),
    ("Ammo", 4, 0),
    ("Ammo & Keys", 5, 0),
    ("Change music", 5, 2),
    ("No Clipping 1", 10, 0),
    ("No Clipping 2", 6, 0),
    ("Invincibility", 9, 0),
    ("Berserk", 9, 0),
    ("Invisibility", 9, 0),
    ("Radiation Suit", 9, 0),
    ("Auto-map", 9, 0),
    ("Lite-Amp Goggles", 9, 0),
    ("BEHOLD menu", 8, 0),
    ("Chainsaw", 10, 0),
    ("Player Position", 7, 0),
    ("Level Warp", 6, 2),
    ("Map cheat", 4, 0),
];

const C_GOD: usize = 0;
const C_AMMO: usize = 1;
const C_KFA: usize = 2;
const C_MUS: usize = 3;
const C_NOCLIP1: usize = 4;
const C_NOCLIP2: usize = 5;
const C_POWER0: usize = 6;
const C_BEHOLD: usize = 12;
const C_CHOPPERS: usize = 13;
const C_MYPOS: usize = 14;
const C_CLEV: usize = 15;
const C_IDDT: usize = 16;

#[derive(Debug, Default, Clone)]
pub struct CheatState {
    pub seqs: [CheatSeq; 17],
}

impl Game {
    /// Feeds one key to cheat number `i`. None if it didn't happen.
    fn cheat_feed(&mut self, i: usize, key: u8) -> Option<Vec<u8>> {
        let (name, origlen, nargs) = CHEATS[i];
        let code = self.info.cheats.get(name).cloned().unwrap_or_default();
        // a code with extra keys that became shorter never works (chapter 15 §5)
        if nargs > 0 && code.len() < origlen {
            return None;
        }
        self.cheat_state.seqs[i].check(&code, nargs, key)
    }

    /// The automap cheat (`iddt`, chapter 10 §3.3): true when complete. The caller checks where it works.
    pub fn cheat_iddt_key(&mut self, key: u8) -> bool {
        self.cheat_feed(C_IDDT, key).is_some()
    }

    /// A key going down in a level that the chat didn't take (chapter 01 §9). `key` is the character
    /// without Shift (0 for keys without one, and for the automap closing). Never keeps the key.
    pub fn cheat_key(&mut self, key: u8) {
        if self.netgame {
            return;
        }
        let pn = self.consoleplayer;
        if self.gameskill != 4 {
            // 1. first only
            if self.cheat_feed(C_GOD, key).is_some() {
                self.players[pn].cheats ^= CF_GODMODE;
                if self.players[pn].cheats & CF_GODMODE != 0 {
                    if let Some(mo) = self.players[pn].mo {
                        self.lvl.mobjs[mo].health = 100;
                    }
                    self.players[pn].health = 100;
                    self.cheat_msg("cheat god mode on");
                } else {
                    self.cheat_msg("cheat god mode off");
                }
            } else if self.cheat_feed(C_AMMO, key).is_some() {
                self.cheat_give_all(false);
                self.cheat_msg("cheat weapons");
            } else if self.cheat_feed(C_KFA, key).is_some() {
                self.cheat_give_all(true);
                self.cheat_msg("cheat weapons and keys");
            } else if let Some(a) = self.cheat_feed(C_MUS, key) {
                self.cheat_music(a[0], a[1]);
            } else if self.cheat_feed(if self.is_doom2() { C_NOCLIP2 } else { C_NOCLIP1 }, key).is_some() {
                self.players[pn].cheats ^= CF_NOCLIP;
                if self.players[pn].cheats & CF_NOCLIP != 0 {
                    self.cheat_msg("cheat no clipping on");
                } else {
                    self.cheat_msg("cheat no clipping off");
                }
            }
            // 2. all six
            for i in 0..6 {
                if self.cheat_feed(C_POWER0 + i, key).is_some() {
                    if self.players[pn].powers[i] == 0 {
                        self.give_power(pn, i);
                    } else if i != PW_STRENGTH {
                        self.players[pn].powers[i] = 1;
                    } else {
                        self.players[pn].powers[i] = 0;
                    }
                    self.cheat_msg("cheat power-up toggled");
                }
            }
            // 3. first only
            if self.cheat_feed(C_BEHOLD, key).is_some() {
                self.cheat_msg("cheat power-up list");
            } else if self.cheat_feed(C_CHOPPERS, key).is_some() {
                self.players[pn].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[pn].powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg("cheat chainsaw");
            } else if self.cheat_feed(C_MYPOS, key).is_some() {
                let (a, x, y) = match self.players[pn].mo {
                    Some(m) => {
                        let mo = &self.lvl.mobjs[m];
                        (mo.angle as u32, mo.x as u32, mo.y as u32)
                    }
                    None => (0, 0, 0),
                };
                let mut t = self.text("cheat position");
                for v in [a, x, y] {
                    if let Some(p) = t.find("%x") {
                        t.replace_range(p..p + 2, &format!("{:x}", v));
                    }
                }
                self.players[pn].message = Some(t);
            }
        }
        // 4.
        if let Some(a) = self.cheat_feed(C_CLEV, key) {
            self.cheat_level(a[0], a[1]);
        }
    }

    fn cheat_msg(&mut self, key: &str) {
        let pn = self.consoleplayer;
        self.players[pn].message = Some(self.text(key));
    }

    fn cheat_give_all(&mut self, keys: bool) {
        let pn = self.consoleplayer;
        let p = &mut self.players[pn];
        p.armorpoints = 200;
        p.armortype = 2;
        p.weaponowned = [true; 9];
        p.ammo = p.maxammo;
        if keys {
            p.cards = [true; 6];
        }
    }

    /// Chapter 01 §9.5.
    fn cheat_music(&mut self, a: u8, b: u8) {
        let a = a as i32 - b'0' as i32;
        let b = b as i32 - b'0' as i32;
        self.cheat_msg("cheat music");
        let (base, n, max) = if self.is_doom2() || self.version < Version::Ultimate {
            ("runnin", 10 * a + b - 1, 35 - 1)
        } else {
            ("e1m1", 9 * (a - 1) + (b - 1), 31)
        };
        let checked = self.is_doom2() || self.version < Version::Ultimate;
        if n > max && (!checked || self.version >= Version::V18) {
            self.cheat_msg("cheat no such music");
            return;
        }
        let start = self.info.music.iter().position(|m| m == base).unwrap_or(0) as i32;
        let idx = start + n;
        let name = if idx >= 0 { self.info.music.get(idx as usize).cloned() } else { None };
        match name {
            Some(m) if self.wad.find(&format!("D_{}", m.to_ascii_uppercase())).is_some() => self.s_change_music(&m, true),
            Some(m) => self.fatal(&format!("W_GetNumForName: D_{} not found!", m.to_ascii_uppercase())),
            None => self.fatal("Bad music number"),
        }
    }

    /// Chapter 01 §9.6.
    fn cheat_level(&mut self, a: u8, b: u8) {
        let (mut epsd, mut map);
        if self.is_doom2() {
            epsd = 0;
            map = (a as i32 - b'0' as i32) * 10 + b as i32 - b'0' as i32;
            if !(1..=40).contains(&map) {
                return;
            }
        } else {
            epsd = a as i32 - b'0' as i32;
            map = b as i32 - b'0' as i32;
            if self.version == Version::Chex {
                epsd = epsd.min(1);
                map = map.min(5);
            }
            let maxep = if self.version >= Version::Ultimate { 4 } else { 3 };
            if epsd < 1 || epsd > maxep || !(1..=9).contains(&map) {
                return;
            }
        }
        self.cheat_msg("cheat changing level");
        self.g_defered_init_new(self.gameskill, epsd, map);
    }
}
