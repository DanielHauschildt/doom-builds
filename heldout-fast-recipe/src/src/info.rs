// Mutable copies of the data tables, plus texts and cheats (patched by DEHACKED).
use crate::data::*;
use std::collections::HashMap;

pub struct Texts {
    pub map: HashMap<&'static str, String>, // key -> current text
    pub alias: HashMap<&'static str, &'static str>, // mnemonic -> key
}

impl Texts {
    pub fn new() -> Self {
        let mut map = HashMap::new();
        let mut alias = HashMap::new();
        for (k, t, m) in TEXTS.iter() {
            map.insert(*k, t.to_string());
            if !m.is_empty() {
                alias.insert(*m, *k);
            }
        }
        Texts { map, alias }
    }
    pub fn get(&self, key: &str) -> &str {
        match self.map.get(key) {
            Some(s) => s.as_str(),
            None => match self.alias.get(key) {
                Some(k) => self.map.get(k).map(|s| s.as_str()).unwrap_or(""),
                None => "",
            },
        }
    }
}

#[derive(Clone)]
pub struct CheatSeq {
    pub seq: Vec<u8>,
    pub pos: usize,
    pub args: usize, // number of extra chars (2 for idclev/idmus)
    pub argbuf: [u8; 2],
    pub argpos: usize,
    pub orig_len: usize,
}

impl CheatSeq {
    pub fn new(s: &str, args: usize) -> Self {
        CheatSeq { seq: s.as_bytes().to_vec(), pos: 0, args, argbuf: [0; 2], argpos: 0, orig_len: s.len() }
    }
    /// Feed a key. Returns true when the cheat completes.
    pub fn check(&mut self, key: u8) -> bool {
        if self.args > 0 && self.seq.len() < self.orig_len {
            return false;
        }
        if self.seq.is_empty() {
            return true;
        }
        if self.pos < self.seq.len() {
            if key == self.seq[self.pos] {
                self.pos += 1;
            } else {
                self.pos = 0;
                return false;
            }
            if self.pos < self.seq.len() {
                return false;
            }
            if self.args == 0 {
                self.pos = 0;
                return true;
            }
            self.argpos = 0;
            return false;
        }
        self.argbuf[self.argpos] = key;
        self.argpos += 1;
        if self.argpos >= self.args {
            self.pos = 0;
            self.argpos = 0;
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
    pub amap: CheatSeq,
}

impl Cheats {
    pub fn new() -> Self {
        Cheats {
            mus: CheatSeq::new("idmus", 2),
            god: CheatSeq::new("iddqd", 0),
            ammo: CheatSeq::new("idkfa", 0),
            ammonokey: CheatSeq::new("idfa", 0),
            noclip: CheatSeq::new("idspispopd", 0),
            commercial_noclip: CheatSeq::new("idclip", 0),
            powerup: [
                CheatSeq::new("idbeholdv", 0),
                CheatSeq::new("idbeholds", 0),
                CheatSeq::new("idbeholdi", 0),
                CheatSeq::new("idbeholdr", 0),
                CheatSeq::new("idbeholda", 0),
                CheatSeq::new("idbeholdl", 0),
                CheatSeq::new("idbehold", 0),
            ],
            choppers: CheatSeq::new("idchoppers", 0),
            clev: CheatSeq::new("idclev", 2),
            mypos: CheatSeq::new("idmypos", 0),
            amap: CheatSeq::new("iddt", 0),
        }
    }
}

pub struct Tables {
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: Texts,
    pub cheats: Cheats,
    pub bgflats: HashMap<String, String>,
    pub initial_health: i32,
    pub initial_bullets: i32,
}

impl Tables {
    pub fn new() -> Self {
        Tables {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO.to_vec(),
            texts: Texts::new(),
            cheats: Cheats::new(),
            bgflats: HashMap::new(),
            initial_health: 100,
            initial_bullets: 50,
        }
    }
}
