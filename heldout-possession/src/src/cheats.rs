//! Cheats (chapter 01 §9). Keys typed during a level are offered here (after chat, before the automap).
use crate::game::*;

#[derive(Clone, Debug, Default)]
pub struct CheatSeq {
    pub code: Vec<u8>,
    pub pos: usize,
    /// collected parameter keys (idclev, idmus)
    pub args: Vec<u8>,
    pub needs_args: bool,
}

impl CheatSeq {
    fn new(code: &str, args: bool) -> CheatSeq {
        CheatSeq { code: code.as_bytes().to_vec(), pos: 0, args: Vec::new(), needs_args: args }
    }
    /// Offer a key; returns true when the cheat completes.
    fn check(&mut self, key: u8) -> bool {
        if self.pos < self.code.len() {
            if key == self.code[self.pos] {
                self.pos += 1;
            } else {
                self.pos = 0;
                self.args.clear();
                return false;
            }
            if self.pos == self.code.len() && !self.needs_args {
                self.pos = 0;
                return true;
            }
            return false;
        }
        // collecting arguments
        self.args.push(key);
        if self.args.len() == 2 {
            self.pos = 0;
            return true;
        }
        false
    }
}

pub struct Cheats {
    pub mus: CheatSeq,
    pub god: CheatSeq,
    pub ammo: CheatSeq,
    pub ammonokey: CheatSeq,
    pub noclip: CheatSeq,
    pub commercial_noclip: CheatSeq,
    pub powerup: [CheatSeq; 7],
    pub choppers: CheatSeq,
    pub clev: CheatSeq,
    pub mypos: CheatSeq,
}

/// What a cheat asks the game loop to do.
pub enum CheatResult {
    None,
    NewGame { episode: i32, map: i32 },
    Music(String),
}

fn code(info: &crate::info::Info, orig: &str) -> String {
    info.cheats.iter().find(|(o, _)| o == orig).map(|(_, c)| c.clone()).unwrap_or_else(|| orig.to_string())
}

impl Cheats {
    pub fn new(info: &crate::info::Info) -> Cheats {
        let c = |o: &str| CheatSeq::new(&code(info, o), false);
        let a = |o: &str| {
            let s = code(info, o);
            // a code with two digits that became shorter never works
            let mut cs = CheatSeq::new(&s, true);
            if s.len() < o.len() {
                cs.code = vec![0xff; 64];
            }
            cs
        };
        Cheats {
            mus: a("idmus"),
            god: c("iddqd"),
            ammo: c("idkfa"),
            ammonokey: c("idfa"),
            noclip: c("idspispopd"),
            commercial_noclip: c("idclip"),
            powerup: [c("idbeholdv"), c("idbeholds"), c("idbeholdi"), c("idbeholdr"), c("idbeholda"), c("idbeholdl"), c("idbehold")],
            choppers: c("idchoppers"),
            clev: a("idclev"),
            mypos: c("idmypos"),
        }
    }

    /// Offer a key that went down in a level (ch01 §9). Never keeps the key.
    pub fn responder(&mut self, w: &mut World, key: i32) -> CheatResult {
        if w.opts.netgame {
            return CheatResult::None;
        }
        let key = if (b'A' as i32..=b'Z' as i32).contains(&key) { key + 32 } else { key };
        let k = (key & 0xff) as u8;
        let p = w.opts.consoleplayer;
        let nightmare = w.opts.skill == 4;
        let msg = |w: &mut World, key: &str| {
            let t = w.info.text(key).to_string();
            w.players[p].message = Some(t);
        };
        let mut result = CheatResult::None;
        if !nightmare {
            // group 1: first only
            if self.god.check(k) {
                w.players[p].cheats ^= CF_GODMODE;
                if w.players[p].cheats & CF_GODMODE != 0 {
                    if let Some(mo) = w.players[p].mo {
                        w.mobjs[mo].health = 100;
                    }
                    w.players[p].health = 100;
                    msg(w, "cheat god mode on");
                } else {
                    msg(w, "cheat god mode off");
                }
            } else if self.ammonokey.check(k) {
                give_all(w, p, false);
                msg(w, "cheat weapons");
            } else if self.ammo.check(k) {
                give_all(w, p, true);
                msg(w, "cheat weapons and keys");
            } else if self.mus.check(k) {
                let a = self.mus.args[0] as i32 - b'0' as i32;
                let b = self.mus.args[1] as i32 - b'0' as i32;
                self.mus.args.clear();
                let commercial = w.opts.mode == GameMode::Commercial;
                let numbering_d2 = commercial || w.opts.version < GameVersion::Ultimate;
                let (n, ok, base) = if numbering_d2 {
                    let n = a * 10 + b;
                    (n - 1, n <= 35 || w.opts.version < GameVersion::V1_8, "runnin")
                } else {
                    let n = 9 * (a - 1) + (b - 1);
                    (n, n <= 31, "e1m1")
                };
                if !ok {
                    msg(w, "cheat no such music");
                } else {
                    msg(w, "cheat music");
                    let idx = w.info.music_num(base) as i32 + n;
                    if idx < 1 || idx as usize >= w.info.music.len() {
                        crate::wad::fatal("Bad music number");
                    }
                    result = CheatResult::Music(w.info.music[idx as usize].clone());
                }
            } else if (w.opts.mode != GameMode::Commercial && self.noclip.check(k))
                || (w.opts.mode == GameMode::Commercial && self.commercial_noclip.check(k))
            {
                w.players[p].cheats ^= CF_NOCLIP;
                if w.players[p].cheats & CF_NOCLIP != 0 {
                    msg(w, "cheat no clipping on");
                } else {
                    msg(w, "cheat no clipping off");
                }
            }
            // group 2: all six
            for i in 0..6 {
                if self.powerup[i].check(k) {
                    if w.players[p].powers[i] == 0 {
                        inter::give_power(w, p, i);
                    } else if i != PW_STRENGTH {
                        w.players[p].powers[i] = 1;
                    } else {
                        w.players[p].powers[i] = 0;
                    }
                    msg(w, "cheat power-up toggled");
                }
            }
            // group 3: first only
            if self.powerup[6].check(k) {
                msg(w, "cheat power-up list");
            } else if self.choppers.check(k) {
                w.players[p].weaponowned[WP_CHAINSAW] = true;
                w.players[p].powers[PW_INVULNERABILITY] = 1;
                msg(w, "cheat chainsaw");
            } else if self.mypos.check(k) {
                if let Some(mo) = w.players[p].mo {
                    let m = &w.mobjs[mo];
                    let t = w.info.text("cheat position").to_string();
                    let s = format_hex3(&t, m.angle, m.x as u32, m.y as u32);
                    w.players[p].message = Some(s);
                }
            }
        }
        // group 4: idclev (also on nightmare)
        if self.clev.check(k) {
            let a = self.clev.args[0] as i32 - b'0' as i32;
            let b = self.clev.args[1] as i32 - b'0' as i32;
            self.clev.args.clear();
            let (epsd, map) = if w.opts.mode == GameMode::Commercial { (0, a * 10 + b) } else { (a, b) };
            let ok = if w.opts.mode == GameMode::Commercial {
                (1..=40).contains(&map)
            } else {
                let maxep = if w.opts.version >= GameVersion::Ultimate { 4 } else { 3 };
                (1..=maxep).contains(&epsd) && (1..=9).contains(&map)
                    && !(w.opts.mode == GameMode::Shareware && epsd > 1)
                    && !(w.opts.mode == GameMode::Registered && epsd > 3)
            };
            if ok {
                msg(w, "cheat changing level");
                result = CheatResult::NewGame { episode: epsd, map };
            }
        }
        result
    }
}

fn format_hex3(t: &str, a: u32, b: u32, c: u32) -> String {
    let mut out = String::new();
    let mut vals = [a, b, c].into_iter();
    let mut chars = t.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '%' && chars.peek() == Some(&'x') {
            chars.next();
            out += &format!("{:x}", vals.next().unwrap_or(0));
        } else {
            out.push(ch);
        }
    }
    out
}

fn give_all(w: &mut World, p: usize, keys: bool) {
    let pl = &mut w.players[p];
    pl.armorpoints = 200;
    pl.armortype = 2;
    for i in 0..NUMWEAPONS {
        pl.weaponowned[i] = true;
    }
    for i in 0..NUMAMMO {
        pl.ammo[i] = pl.maxammo[i];
    }
    if keys {
        for i in 0..NUMCARDS {
            pl.cards[i] = true;
        }
    }
}
