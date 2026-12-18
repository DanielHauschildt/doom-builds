//! Cheats (01 §9, 10 §3.3, 15 §5).
use crate::defs::*;
use crate::game::*;
use crate::info::*;

#[derive(Clone, Default)]
pub struct CheatProgress {
    pub pos: Vec<usize>,
    pub args: Vec<Vec<u8>>,
}

impl Game {
    fn cheat_seq(&self, name: &str) -> (Vec<u8>, usize) {
        let orig = crate::dehacked::CHEAT_NAMES.iter().find(|c| c.0 == name).map(|c| c.1.len()).unwrap_or(0);
        let seq = self.cheat_codes.iter().find(|c| c.0 == name).map(|c| c.1.clone()).unwrap_or_default();
        (seq, orig)
    }

    /// Feeds one key to a cheat. Returns the arguments if it happens now.
    pub fn cheat_check(&mut self, name: &str, key: u8) -> Option<Vec<u8>> {
        let idx = self.cheat_codes.iter().position(|c| c.0 == name)?;
        let n = self.cheat_codes.len();
        if self.cheatprog.pos.len() != n { self.cheatprog.pos = vec![0; n]; self.cheatprog.args = vec![vec![]; n]; }
        let (seq, orig) = self.cheat_seq(name);
        let nargs = if name == "Change music" || name == "Level Warp" { 2 } else { 0 };
        if nargs > 0 && seq.len() < orig { return None; }
        let p = self.cheatprog.pos[idx];
        if p < seq.len() {
            if key == seq[p] {
                self.cheatprog.pos[idx] = p + 1;
                if p + 1 == seq.len() && nargs == 0 {
                    self.cheatprog.pos[idx] = 0;
                    return Some(vec![]);
                }
            } else {
                self.cheatprog.pos[idx] = 0;
            }
            return None;
        }
        if nargs == 0 { return Some(vec![]); }
        self.cheatprog.args[idx].push(key);
        if self.cheatprog.args[idx].len() == nargs {
            self.cheatprog.pos[idx] = 0;
            return Some(std::mem::take(&mut self.cheatprog.args[idx]));
        }
        None
    }

    fn cheat_msg(&mut self, t: usize) {
        let s = self.txt(t);
        let cp = self.consoleplayer;
        self.players[cp].message = Some(s);
    }

    /// A key going down in a level (01 §9).
    pub fn cheat_key(&mut self, sc: usize) {
        let key = crate::input::scan_to_ascii(sc);
        self.cheat_key_ascii(key);
    }

    pub fn cheat_key_ascii(&mut self, key: u8) {
        if self.opts.netgame { return; }
        let cp = self.consoleplayer;
        if self.gameskill != 4 {
            // group 1, first only
            let noclip = if self.is_doom2() { "No Clipping 2" } else { "No Clipping 1" };
            for name in ["God mode", "Ammo", "Ammo & Keys", "Change music", noclip] {
                if let Some(args) = self.cheat_check(name, key) {
                    self.cheat_do(name, &args);
                    break;
                }
            }
            for (i, name) in ["Invincibility", "Berserk", "Invisibility", "Radiation Suit", "Auto-map", "Lite-Amp Goggles"].iter().enumerate() {
                if self.cheat_check(name, key).is_some() {
                    if self.players[cp].powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        self.players[cp].powers[i] = 1;
                    } else {
                        self.players[cp].powers[i] = 0;
                    }
                    self.cheat_msg(T_CHEAT_POWER_UP_TOGGLED);
                }
            }
            for name in ["BEHOLD menu", "Chainsaw", "Player Position"] {
                if let Some(args) = self.cheat_check(name, key) {
                    self.cheat_do(name, &args);
                    break;
                }
            }
        }
        if let Some(args) = self.cheat_check("Level Warp", key) { self.cheat_do("Level Warp", &args); }
    }

    fn cheat_do(&mut self, name: &str, args: &[u8]) {
        let cp = self.consoleplayer;
        match name {
            "God mode" => {
                self.players[cp].cheats ^= CF_GODMODE;
                if self.players[cp].cheats & CF_GODMODE != 0 {
                    if let Some(mo) = self.players[cp].mo { self.mobjs[mo].health = 100; }
                    self.players[cp].health = 100;
                    self.cheat_msg(T_CHEAT_GOD_MODE_ON);
                } else {
                    self.cheat_msg(T_CHEAT_GOD_MODE_OFF);
                }
            }
            "Ammo" | "Ammo & Keys" => {
                let p = &mut self.players[cp];
                p.armorpoints = 200;
                p.armortype = 2;
                for w in 0..NUMWEAPONS { p.weaponowned[w] = true; }
                for a in 0..NUMAMMO { p.ammo[a] = p.maxammo[a]; }
                if name == "Ammo & Keys" {
                    for k in 0..6 { p.cards[k] = true; }
                    self.cheat_msg(T_CHEAT_WEAPONS_AND_KEYS);
                } else {
                    self.cheat_msg(T_CHEAT_WEAPONS);
                }
            }
            "No Clipping 1" | "No Clipping 2" => {
                self.players[cp].cheats ^= CF_NOCLIP;
                if self.players[cp].cheats & CF_NOCLIP != 0 { self.cheat_msg(T_CHEAT_NO_CLIPPING_ON); } else { self.cheat_msg(T_CHEAT_NO_CLIPPING_OFF); }
            }
            "BEHOLD menu" => self.cheat_msg(T_CHEAT_POWER_UP_LIST),
            "Chainsaw" => {
                self.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.cheat_msg(T_CHEAT_CHAINSAW);
            }
            "Player Position" => {
                let (a, x, y) = self.players[cp].mo.map(|m| (self.mobjs[m].angle, self.mobjs[m].x, self.mobjs[m].y)).unwrap_or_default();
                let t = self.txt(T_CHEAT_POSITION);
                let s = fill_hex(&t, &[a as u32, x as u32, y as u32]);
                self.players[cp].message = Some(s);
            }
            "Change music" => {
                let a = args[0] as i32 - b'0' as i32;
                let b = args[1] as i32 - b'0' as i32;
                self.cheat_msg(T_CHEAT_MUSIC);
                let num = if self.is_doom2() || self.version < GameVersion::Ultimate {
                    let n = 10 * a + b;
                    if n > 35 { self.cheat_msg(T_CHEAT_NO_SUCH_MUSIC); return; }
                    MUS_RUNNIN + n - 1
                } else {
                    let n = 9 * (a - 1) + (b - 1);
                    if n > 31 { self.cheat_msg(T_CHEAT_NO_SUCH_MUSIC); return; }
                    MUS_E1M1 + n
                };
                if num < 1 { fatal(&format!("Bad music number {}", num)); }
                self.change_music(num, true);
            }
            "Level Warp" => {
                let a = args[0] as i32 - b'0' as i32;
                let b = args[1] as i32 - b'0' as i32;
                let (epsd, map) = if self.is_doom2() { (1, a * 10 + b) } else { (a, b) };
                if self.is_doom2() {
                    if map < 1 || map > 40 { return; }
                } else {
                    let maxep = if self.version >= GameVersion::Ultimate { 4 } else { 3 };
                    if epsd < 1 || epsd > maxep || map < 1 || map > 9 { return; }
                }
                self.cheat_msg(T_CHEAT_CHANGING_LEVEL);
                let sk = self.gameskill;
                self.defered_init_new(sk, epsd, map);
            }
            _ => {}
        }
    }
}

/// Fills `%x` placeholders with lower-case hexadecimal numbers.
pub fn fill_hex(t: &str, vals: &[u32]) -> String {
    let mut out = String::new();
    let mut it = vals.iter();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '%' && chars.peek() == Some(&'x') {
            chars.next();
            out.push_str(&format!("{:x}", it.next().copied().unwrap_or(0)));
        } else {
            out.push(c);
        }
    }
    out
}
