//! Cheats (chapter 01 §9).
use super::*;

#[derive(Clone, Default, Debug)]
pub struct CheatSeq {
    pub seq: Vec<u8>,
    pos: usize,
    nargs: usize,
    pub args: Vec<u8>,
    in_args: bool,
}

impl CheatSeq {
    pub fn new(seq: &[u8], nargs: usize) -> CheatSeq {
        CheatSeq { seq: seq.to_vec(), pos: 0, nargs, args: vec![], in_args: false }
    }
    /// offers a key; true when the cheat is complete
    pub fn check(&mut self, c: u8) -> bool {
        if self.in_args {
            self.args.push(c);
            if self.args.len() >= self.nargs {
                self.in_args = false;
                self.pos = 0;
                return true;
            }
            return false;
        }
        if self.pos < self.seq.len() && c == self.seq[self.pos] {
            self.pos += 1;
            if self.pos == self.seq.len() {
                if self.nargs > 0 {
                    self.in_args = true;
                    self.args.clear();
                } else {
                    self.pos = 0;
                    return true;
                }
            }
        } else {
            self.pos = 0;
        }
        false
    }
}

#[derive(Clone, Default, Debug)]
pub struct Cheats {
    pub list: Vec<CheatSeq>,
}

const NAMES: [&str; 16] = [
    "iddqd", "idfa", "idkfa", "idmus", "idspispopd", "idclip", "idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda",
    "idbeholdl", "idbehold", "idchoppers", "idmypos", "idclev",
];

impl Game {
    fn cheat_seq(&mut self, i: usize) -> &mut CheatSeq {
        if self.cheats.list.is_empty() {
            for n in NAMES.iter() {
                let code = self.d.cheats.get(n).cloned().unwrap_or_else(|| n.as_bytes().to_vec());
                let nargs = if *n == "idmus" || *n == "idclev" { 2 } else { 0 };
                self.cheats.list.push(CheatSeq::new(&code, nargs));
            }
        }
        &mut self.cheats.list[i]
    }

    /// ST_Responder cheat part: a key (as character) going down during a level
    pub fn cheat_feed(&mut self, c: u8) {
        if self.netgame {
            return;
        }
        let cp = self.consoleplayer;
        if self.skill != 4 {
            if self.cheat_seq(0).check(c) {
                let p = &mut self.players[cp];
                p.cheats ^= CF_GODMODE;
                if p.cheats & CF_GODMODE != 0 {
                    p.health = 100;
                    if let Some(m) = p.mo {
                        self.mobjs[m as usize].health = 100;
                    }
                    self.players[cp].message = Some(self.text("cheat god mode on"));
                } else {
                    self.players[cp].message = Some(self.text("cheat god mode off"));
                }
            } else if self.cheat_seq(1).check(c) {
                self.cheat_give_all(false);
                self.players[cp].message = Some(self.text("cheat weapons"));
            } else if self.cheat_seq(2).check(c) {
                self.cheat_give_all(true);
                self.players[cp].message = Some(self.text("cheat weapons and keys"));
            } else if self.cheat_seq(3).check(c) {
                let args = self.cheat_seq(3).args.clone();
                self.cheat_music(args[0], args[1]);
            } else if (self.mode != Mode::Commercial && self.cheat_seq(4).check(c))
                || (self.mode == Mode::Commercial && self.cheat_seq(5).check(c))
            {
                let p = &mut self.players[cp];
                p.cheats ^= CF_NOCLIP;
                let t = if p.cheats & CF_NOCLIP != 0 { "cheat no clipping on" } else { "cheat no clipping off" };
                self.players[cp].message = Some(self.text(t));
            }
            for i in 0..6 {
                if self.cheat_seq(6 + i).check(c) {
                    if self.players[cp].powers[i] == 0 {
                        self.give_power(cp, i);
                    } else if i != PW_STRENGTH {
                        self.players[cp].powers[i] = 1;
                    } else {
                        self.players[cp].powers[i] = 0;
                    }
                    self.players[cp].message = Some(self.text("cheat power-up toggled"));
                }
            }
            if self.cheat_seq(12).check(c) {
                self.players[cp].message = Some(self.text("cheat power-up list"));
            } else if self.cheat_seq(13).check(c) {
                self.players[cp].weaponowned[WP_CHAINSAW] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.players[cp].message = Some(self.text("cheat chainsaw"));
            } else if self.cheat_seq(14).check(c) {
                let (a, x, y) = match self.players[cp].mo {
                    Some(m) => {
                        let m = &self.mobjs[m as usize];
                        (m.angle, m.x as u32, m.y as u32)
                    }
                    None => (0, 0, 0),
                };
                let t = self.text("cheat position");
                let t = t.replacen("%x", &format!("{:x}", a), 1).replacen("%x", &format!("{:x}", x), 1).replacen("%x", &format!("{:x}", y), 1);
                self.players[cp].message = Some(t);
            }
        }
        if self.cheat_seq(15).check(c) {
            let a = self.cheat_seq(15).args.clone();
            let (e, m) = if self.mode == Mode::Commercial {
                (1, (a[0] as i32 - b'0' as i32) * 10 + a[1] as i32 - b'0' as i32)
            } else {
                (a[0] as i32 - b'0' as i32, a[1] as i32 - b'0' as i32)
            };
            if e < 1 || m < 1 {
                return;
            }
            let bad = match self.mode {
                Mode::Retail => e > 4 || m > 9,
                Mode::Registered => e > 3 || m > 9,
                Mode::Shareware => e > 1 || m > 9,
                Mode::Commercial => e > 1 || m > 40,
                _ => false,
            };
            if bad {
                return;
            }
            self.players[cp].message = Some(self.text("cheat changing level"));
            self.defered_init_new(self.skill, e, m);
        }
    }

    fn cheat_give_all(&mut self, keys: bool) {
        let p = &mut self.players[self.consoleplayer];
        p.armorpoints = 200;
        p.armortype = 2;
        for w in p.weaponowned.iter_mut() {
            *w = true;
        }
        for i in 0..4 {
            p.ammo[i] = p.maxammo[i];
        }
        if keys {
            for k in p.cards.iter_mut() {
                *k = true;
            }
        }
    }

    fn cheat_music(&mut self, a: u8, b: u8) {
        let cp = self.consoleplayer;
        self.players[cp].message = Some(self.text("cheat music"));
        let (a, b) = (a as i32 - b'0' as i32, b as i32 - b'0' as i32);
        let idx = if self.mode == Mode::Retail {
            let n = 9 * (a - 1) + (b - 1);
            if n > 31 {
                None
            } else {
                Some(crate::data::MUSIC.iter().position(|&m| m == "e1m1").unwrap() as i32 + n)
            }
        } else {
            let n = 10 * a + b;
            if n > 35 {
                None
            } else {
                Some(crate::data::MUSIC.iter().position(|&m| m == "runnin").unwrap() as i32 + n - 1)
            }
        };
        match idx {
            None => self.players[cp].message = Some(self.text("cheat no such music")),
            Some(i) => {
                if i < 1 || i as usize >= crate::data::MUSIC.len() {
                    crate::fatal("Bad music number");
                }
                let name = crate::data::MUSIC[i as usize];
                self.s_start_music(name, true);
            }
        }
    }
}
