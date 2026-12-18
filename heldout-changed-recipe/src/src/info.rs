// Runtime copies of the data tables, changed by patches (chapter 15) and fast monsters (06 §5.1).
use crate::tables::*;
use std::collections::HashMap;

pub struct Info {
    pub states: Vec<StateDef>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weaponinfo: Vec<WeaponInfo>,
    pub texts: HashMap<&'static str, String>,
    pub cheats: Vec<(String, Vec<u8>)>, // (name, sequence)
    pub bgflats: HashMap<String, String>,
    pub initial_health: i32,
    pub initial_bullets: i32,
}

pub const CHEAT_NAMES: [(&str, &str); 17] = [
    ("Change music", "idmus"),
    ("Chainsaw", "idchoppers"),
    ("God mode", "iddqd"),
    ("Ammo & Keys", "idkfa"),
    ("Ammo", "idfa"),
    ("No Clipping 1", "idspispopd"),
    ("No Clipping 2", "idclip"),
    ("Invincibility", "idbeholdv"),
    ("Berserk", "idbeholds"),
    ("Invisibility", "idbeholdi"),
    ("Radiation Suit", "idbeholdr"),
    ("Auto-map", "idbeholda"),
    ("Lite-Amp Goggles", "idbeholdl"),
    ("BEHOLD menu", "idbehold"),
    ("Level Warp", "idclev"),
    ("Player Position", "idmypos"),
    ("Map cheat", "iddt"),
];

impl Info {
    pub fn new() -> Info {
        let mut texts = HashMap::new();
        for (k, _p, t) in TEXTS.iter() {
            texts.insert(*k, t.to_string());
        }
        Info {
            states: STATES.to_vec(),
            mobjinfo: MOBJINFO.to_vec(),
            weaponinfo: WEAPONINFO.to_vec(),
            texts,
            cheats: CHEAT_NAMES.iter().map(|(n, c)| (n.to_string(), c.as_bytes().to_vec())).collect(),
            bgflats: HashMap::new(),
            initial_health: 100,
            initial_bullets: 50,
        }
    }
    pub fn text(&self, key: &str) -> &str {
        match self.texts.get(key) {
            Some(s) => s.as_str(),
            None => {
                eprintln!("missing text key {}", key);
                ""
            }
        }
    }
    pub fn cheat(&self, name: &str) -> &[u8] {
        for (n, c) in &self.cheats {
            if n == name {
                return c;
            }
        }
        &[]
    }
}
