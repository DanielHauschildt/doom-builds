//! Chapter 01 §9 cheats (codes changeable by the patch, chapter 15 §5).
use super::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cheat {
    Music,
    Chainsaw,
    God,
    AmmoKeys,
    Ammo,
    NoClip1,
    NoClip2,
    BeholdV,
    BeholdS,
    BeholdI,
    BeholdR,
    BeholdA,
    BeholdL,
    Behold,
    Clev,
    MyPos,
    Map,
}

pub const CHEAT_DEFS: [(Cheat, &str, &str); 17] = [
    (Cheat::Music, "Change music", "idmus"),
    (Cheat::Chainsaw, "Chainsaw", "idchoppers"),
    (Cheat::God, "God mode", "iddqd"),
    (Cheat::AmmoKeys, "Ammo & Keys", "idkfa"),
    (Cheat::Ammo, "Ammo", "idfa"),
    (Cheat::NoClip1, "No Clipping 1", "idspispopd"),
    (Cheat::NoClip2, "No Clipping 2", "idclip"),
    (Cheat::BeholdV, "Invincibility", "idbeholdv"),
    (Cheat::BeholdS, "Berserk", "idbeholds"),
    (Cheat::BeholdI, "Invisibility", "idbeholdi"),
    (Cheat::BeholdR, "Radiation Suit", "idbeholdr"),
    (Cheat::BeholdA, "Auto-map", "idbeholda"),
    (Cheat::BeholdL, "Lite-Amp Goggles", "idbeholdl"),
    (Cheat::Behold, "BEHOLD menu", "idbehold"),
    (Cheat::Clev, "Level Warp", "idclev"),
    (Cheat::MyPos, "Player Position", "idmypos"),
    (Cheat::Map, "Map cheat", "iddt"),
];

#[derive(Clone, Debug)]
pub struct CheatCodes {
    pub codes: Vec<(Cheat, Vec<u8>, bool)>,
}

impl Default for CheatCodes {
    fn default() -> Self {
        CheatCodes { codes: CHEAT_DEFS.iter().map(|&(c, _, s)| (c, s.as_bytes().to_vec(), true)).collect() }
    }
}

impl CheatCodes {
    pub fn get(&self, c: Cheat) -> &(Cheat, Vec<u8>, bool) {
        self.codes.iter().find(|x| x.0 == c).unwrap()
    }
    /// chapter 15 §5
    pub fn set_by_name(&mut self, name: &str, value: &[u8]) {
        let Some(&(c, _, orig)) = CHEAT_DEFS.iter().find(|d| d.1.eq_ignore_ascii_case(name)) else { return };
        let mut v: Vec<u8> = value.iter().copied().take_while(|&b| b != 255).collect();
        v.truncate(orig.len());
        let ok = !(matches!(c, Cheat::Music | Cheat::Clev) && v.len() < orig.len());
        let e = self.codes.iter_mut().find(|x| x.0 == c).unwrap();
        e.1 = v;
        e.2 = ok;
    }
}

#[derive(Clone, Debug, Default)]
pub struct CheatProgress {
    pub pos: Vec<usize>,
    /// keys after idmus / idclev
    pub args: Vec<Vec<u8>>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Step {
    None,
    Done,
}

impl Game {
    fn cheat_step(&mut self, i: usize, key: u8) -> Step {
        if self.cheat_progress.pos.len() < self.cheat_codes.codes.len() {
            self.cheat_progress.pos = vec![0; self.cheat_codes.codes.len()];
            self.cheat_progress.args = vec![Vec::new(); self.cheat_codes.codes.len()];
        }
        let (c, code, ok) = self.cheat_codes.codes[i].clone();
        if !ok {
            return Step::None;
        }
        let takes_args = matches!(c, Cheat::Music | Cheat::Clev);
        let pos = self.cheat_progress.pos[i];
        if pos >= code.len() && takes_args {
            self.cheat_progress.args[i].push(key);
            if self.cheat_progress.args[i].len() == 2 {
                self.cheat_progress.pos[i] = 0;
                return Step::Done;
            }
            return Step::None;
        }
        if pos < code.len() && code[pos] == key {
            self.cheat_progress.pos[i] += 1;
        } else {
            self.cheat_progress.pos[i] = 0;
            self.cheat_progress.args[i].clear();
        }
        if self.cheat_progress.pos[i] >= code.len() {
            if takes_args {
                self.cheat_progress.args[i].clear();
                return Step::None;
            }
            self.cheat_progress.pos[i] = 0;
            return Step::Done;
        }
        Step::None
    }

    fn cheat_index(&self, c: Cheat) -> usize {
        self.cheat_codes.codes.iter().position(|x| x.0 == c).unwrap()
    }

    /// A key that went down during a level. Returns true for the automap cheat (iddt).
    pub fn cheat_key(&mut self, key: u8) -> bool {
        if self.netgame || self.gamestate != GameState::Level {
            return false;
        }
        let key = key.to_ascii_lowercase();
        let nightmare = self.gameskill == 4;
        let noclip = if self.is_commercial() { Cheat::NoClip2 } else { Cheat::NoClip1 };
        let groups: [(&[Cheat], bool); 4] = [
            (&[Cheat::God, Cheat::Ammo, Cheat::AmmoKeys, Cheat::Music, noclip], true),
            (&[Cheat::BeholdV, Cheat::BeholdS, Cheat::BeholdI, Cheat::BeholdR, Cheat::BeholdA, Cheat::BeholdL], false),
            (&[Cheat::Behold, Cheat::Chainsaw, Cheat::MyPos], true),
            (&[Cheat::Clev], false),
        ];
        for (gi, (group, first_only)) in groups.iter().enumerate() {
            if nightmare && gi != 3 {
                continue;
            }
            for &c in group.iter() {
                let i = self.cheat_index(c);
                if self.cheat_step(i, key) == Step::Done {
                    self.do_cheat(c, i);
                    if *first_only {
                        break;
                    }
                }
            }
        }
        false
    }

    fn msg(&mut self, key: &str) {
        let t = self.text(key);
        self.players[self.consoleplayer].message = Some(t);
    }

    fn do_cheat(&mut self, c: Cheat, i: usize) {
        let p = self.consoleplayer;
        match c {
            Cheat::God => {
                self.players[p].cheats ^= CF_GODMODE;
                if self.players[p].cheats & CF_GODMODE != 0 {
                    self.players[p].health = 100;
                    if let Some(mo) = self.players[p].mo {
                        self.mobjs[mo as usize].health = 100;
                    }
                    self.msg("cheat god mode on");
                } else {
                    self.msg("cheat god mode off");
                }
            }
            Cheat::Ammo | Cheat::AmmoKeys => {
                let pl = &mut self.players[p];
                pl.armorpoints = 200;
                pl.armortype = 2;
                pl.weaponowned = [true; 9];
                pl.ammo = pl.maxammo;
                if c == Cheat::AmmoKeys {
                    pl.cards = [true; 6];
                    self.msg("cheat weapons and keys");
                } else {
                    self.msg("cheat weapons");
                }
            }
            Cheat::NoClip1 | Cheat::NoClip2 => {
                self.players[p].cheats ^= CF_NOCLIP;
                if self.players[p].cheats & CF_NOCLIP != 0 { self.msg("cheat no clipping on") } else { self.msg("cheat no clipping off") }
            }
            Cheat::BeholdV | Cheat::BeholdS | Cheat::BeholdI | Cheat::BeholdR | Cheat::BeholdA | Cheat::BeholdL => {
                let (k, dur) = match c {
                    Cheat::BeholdV => (PW_INVULNERABILITY, 30 * 35),
                    Cheat::BeholdS => (PW_STRENGTH, 1),
                    Cheat::BeholdI => (PW_INVISIBILITY, 60 * 35),
                    Cheat::BeholdR => (PW_IRONFEET, 60 * 35),
                    Cheat::BeholdA => (PW_ALLMAP, 1),
                    _ => (PW_INFRARED, 120 * 35),
                };
                if self.players[p].powers[k] == 0 {
                    self.players[p].powers[k] = dur;
                    if k == PW_INVISIBILITY {
                        if let Some(mo) = self.players[p].mo {
                            self.mobjs[mo as usize].flags |= mf::SHADOWED;
                        }
                    }
                    if k == PW_STRENGTH && self.players[p].health < 100 {
                        self.players[p].health = 100;
                    }
                } else if k == PW_STRENGTH {
                    self.players[p].powers[k] = 0;
                } else {
                    self.players[p].powers[k] = 1;
                }
                self.msg("cheat power-up toggled");
            }
            Cheat::Behold => self.msg("cheat power-up list"),
            Cheat::Chainsaw => {
                self.players[p].weaponowned[7] = true;
                self.players[p].powers[PW_INVULNERABILITY] = 1;
                self.msg("cheat chainsaw");
            }
            Cheat::MyPos => {
                if let Some(mo) = self.players[p].mo {
                    let m = &self.mobjs[mo as usize];
                    let s = format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32);
                    self.players[p].message = Some(s);
                }
            }
            Cheat::Music => {
                let a = self.cheat_progress.args[i].first().copied().unwrap_or(b'0') as i32 - b'0' as i32;
                let b = self.cheat_progress.args[i].get(1).copied().unwrap_or(b'0') as i32 - b'0' as i32;
                self.cheat_progress.args[i].clear();
                let (n, max, base) = if self.is_commercial() || self.gameversion < GameVersion::Ultimate {
                    (10 * a + b - 1, 34, flow::music_num("runnin") as i32)
                } else {
                    (9 * (a - 1) + (b - 1), 31, flow::music_num("e1m1") as i32)
                };
                if n > max {
                    self.msg("cheat no such music");
                } else {
                    let idx = base + n;
                    if idx < 1 || idx > 67 {
                        crate::fatal("Bad music number");
                    }
                    self.msg("cheat music");
                    self.change_music(idx as usize, true);
                }
            }
            Cheat::Clev => {
                let a = self.cheat_progress.args[i].first().copied().unwrap_or(b'0') as i32 - b'0' as i32;
                let b = self.cheat_progress.args[i].get(1).copied().unwrap_or(b'0') as i32 - b'0' as i32;
                self.cheat_progress.args[i].clear();
                let (ep, map) = if self.is_commercial() {
                    let m = a * 10 + b;
                    if !(1..=40).contains(&m) {
                        return;
                    }
                    (1, m)
                } else {
                    let maxep = if self.gameversion >= GameVersion::Ultimate { 4 } else { 3 };
                    if !(1..=maxep).contains(&a) || !(1..=9).contains(&b) {
                        return;
                    }
                    (a, b)
                };
                let name = self.map_name(ep, map);
                if self.wad.check_num(&name).is_none() {
                    crate::fatal(&format!("W_GetNumForName: {} not found!", name));
                }
                self.msg("cheat changing level");
                self.defer_init_new(self.gameskill, ep, map);
            }
            Cheat::Map => {}
        }
    }
}
