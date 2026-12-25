//! Thing, state, sprite and sound tables of the base game (DOOM v1.9 layout), modifiable by DEHACKED.
use std::collections::HashMap;

pub const SPRNAMES: [&str; 138] = [
    "TROO", "SHTG", "PUNG", "PISG", "PISF", "SHTF", "SHT2", "CHGG", "CHGF", "MISG", "MISF", "SAWG", "PLSG", "PLSF", "BFGG", "BFGF",
    "BLUD", "PUFF", "BAL1", "BAL2", "PLSS", "PLSE", "MISL", "BFS1", "BFE1", "BFE2", "TFOG", "IFOG", "PLAY", "POSS", "SPOS", "VILE",
    "FIRE", "FATB", "FBXP", "SKEL", "MANF", "FATT", "CPOS", "SARG", "HEAD", "BAL7", "BOSS", "BOS2", "SKUL", "SPID", "BSPI", "APLS",
    "APBX", "CYBR", "PAIN", "SSWV", "KEEN", "BBRN", "BOSF", "ARM1", "ARM2", "BAR1", "BEXP", "FCAN", "BON1", "BON2", "BKEY", "RKEY",
    "YKEY", "BSKU", "RSKU", "YSKU", "STIM", "MEDI", "SOUL", "PINV", "PSTR", "PINS", "MEGA", "SUIT", "PMAP", "PVIS", "CLIP", "AMMO",
    "ROCK", "BROK", "CELL", "CELP", "SHEL", "SBOX", "BPAK", "BFUG", "MGUN", "CSAW", "LAUN", "PLAS", "SHOT", "SGN2", "COLU", "SMT2",
    "GOR1", "POL2", "POL5", "POL4", "POL3", "POL1", "POL6", "GOR2", "GOR3", "GOR4", "GOR5", "SMIT", "COL1", "COL2", "COL3", "COL4",
    "CAND", "CBRA", "COL6", "TRE1", "TRE2", "ELEC", "CEYE", "FSKU", "COL5", "TBLU", "TGRN", "TRED", "SMBT", "SMGT", "SMRT", "HDB1",
    "HDB2", "HDB3", "HDB4", "HDB5", "HDB6", "POB1", "POB2", "BRS1", "TLMP", "TLP2",
];

pub const SFXNAMES: [&str; 109] = [
    "none", "pistol", "shotgn", "sgcock", "dshtgn", "dbopn", "dbcls", "dbload", "plasma", "bfg", "sawup", "sawidl", "sawful",
    "sawhit", "rlaunc", "rxplod", "firsht", "firxpl", "pstart", "pstop", "doropn", "dorcls", "stnmov", "swtchn", "swtchx",
    "plpain", "dmpain", "popain", "vipain", "mnpain", "pepain", "slop", "itemup", "wpnup", "oof", "telept", "posit1", "posit2",
    "posit3", "bgsit1", "bgsit2", "sgtsit", "cacsit", "brssit", "cybsit", "spisit", "bspsit", "kntsit", "vilsit", "mansit",
    "pesit", "sklatk", "sgtatk", "skepch", "vilatk", "claw", "skeswg", "pldeth", "pdiehi", "podth1", "podth2", "podth3",
    "bgdth1", "bgdth2", "sgtdth", "cacdth", "skldth", "brsdth", "cybdth", "spidth", "bspdth", "vildth", "kntdth", "pedth",
    "skedth", "posact", "bgact", "dmact", "bspact", "bspwlk", "vilact", "noway", "barexp", "punch", "hoof", "metal", "chgun",
    "tink", "bdopn", "bdcls", "itmbk", "flame", "flamst", "getpow", "bospit", "boscub", "bossit", "bospn", "bosdth", "manatk",
    "mandth", "sssit", "ssdth", "keenpn", "keendt", "skeact", "skesit", "skeatk", "radio",
];

pub fn sfx_num(name: &str) -> usize {
    SFXNAMES.iter().position(|s| *s == name).unwrap_or_else(|| panic!("unknown sound {}", name))
}

/// Thing flags (mobjflag_t bits).
pub mod mf {
    pub const SPECIAL: u32 = 1;
    pub const SOLID: u32 = 2;
    pub const SHOOTABLE: u32 = 4;
    pub const NOSECTOR: u32 = 8;
    pub const NOBLOCKMAP: u32 = 16;
    pub const AMBUSH: u32 = 32;
    pub const JUSTHIT: u32 = 64;
    pub const JUSTATTACKED: u32 = 128;
    pub const SPAWNCEILING: u32 = 256;
    pub const NOGRAVITY: u32 = 512;
    pub const DROPOFF: u32 = 0x400;
    pub const PICKUP: u32 = 0x800;
    pub const NOCLIP: u32 = 0x1000;
    pub const SLIDE: u32 = 0x2000;
    pub const FLOAT: u32 = 0x4000;
    pub const TELEPORT: u32 = 0x8000;
    pub const MISSILE: u32 = 0x10000;
    pub const DROPPED: u32 = 0x20000;
    pub const SHADOW: u32 = 0x40000;
    pub const NOBLOOD: u32 = 0x80000;
    pub const CORPSE: u32 = 0x100000;
    pub const INFLOAT: u32 = 0x200000;
    pub const COUNTKILL: u32 = 0x400000;
    pub const COUNTITEM: u32 = 0x800000;
    pub const SKULLFLY: u32 = 0x1000000;
    pub const NOTDMATCH: u32 = 0x2000000;
    pub const TRANSLATION: u32 = 0xc000000;
    pub const NAMES: [(&str, u32); 27] = [
        ("SPECIAL", SPECIAL), ("SOLID", SOLID), ("SHOOTABLE", SHOOTABLE), ("NOSECTOR", NOSECTOR),
        ("NOBLOCKMAP", NOBLOCKMAP), ("AMBUSH", AMBUSH), ("JUSTHIT", JUSTHIT), ("JUSTATTACKED", JUSTATTACKED),
        ("SPAWNCEILING", SPAWNCEILING), ("NOGRAVITY", NOGRAVITY), ("DROPOFF", DROPOFF), ("PICKUP", PICKUP),
        ("NOCLIP", NOCLIP), ("SLIDE", SLIDE), ("FLOAT", FLOAT), ("TELEPORT", TELEPORT), ("MISSILE", MISSILE),
        ("DROPPED", DROPPED), ("SHADOW", SHADOW), ("NOBLOOD", NOBLOOD), ("CORPSE", CORPSE), ("INFLOAT", INFLOAT),
        ("COUNTKILL", COUNTKILL), ("COUNTITEM", COUNTITEM), ("SKULLFLY", SKULLFLY), ("NOTDMATCH", NOTDMATCH),
        ("TRANSLATION", 0x4000000),
    ];
}

#[derive(Clone, Debug)]
pub struct State {
    pub sprite: usize,
    pub frame: u32, // low bits frame, 0x8000 = fullbright
    pub tics: i32,
    pub action: String,
    pub next: usize,
    pub misc1: i32,
    pub misc2: i32,
}

#[derive(Clone, Debug)]
pub struct MobjInfo {
    pub name: String,
    pub doomednum: i32,
    pub spawnstate: usize,
    pub spawnhealth: i32,
    pub seestate: usize,
    pub seesound: usize,
    pub reactiontime: i32,
    pub attacksound: usize,
    pub painstate: usize,
    pub painchance: i32,
    pub painsound: usize,
    pub meleestate: usize,
    pub missilestate: usize,
    pub deathstate: usize,
    pub xdeathstate: usize,
    pub deathsound: usize,
    pub speed: i32,
    pub radius: i32, // map units (DEHACKED stores fixed point)
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: usize,
    pub flags: u32,
    pub raisestate: usize,
}

/// All modifiable tables. One instance per game, after DEHACKED.
#[derive(Clone)]
pub struct Info {
    pub states: Vec<State>,
    pub state_names: Vec<String>,
    pub mobjs: Vec<MobjInfo>,
    pub sprnames: Vec<String>,
    pub sfxnames: Vec<String>,
    pub strings: HashMap<String, String>,
    pub pars: HashMap<(i32, i32), i32>, // (episode, map) -> seconds; doom2 uses (0, map)
    pub misc: HashMap<String, i32>,
}

pub fn parse_flags(s: &str) -> u32 {
    if let Ok(v) = s.parse::<i64>() {
        return v as u32;
    }
    let mut f = 0;
    for part in s.split(|c| c == '|' || c == '+' || c == ',' || c == ' ') {
        let p = part.trim().to_ascii_uppercase();
        if p.is_empty() || p == "0" {
            continue;
        }
        if let Some((_, v)) = mf::NAMES.iter().find(|(n, _)| *n == p) {
            f |= v;
        }
    }
    f
}

impl Info {
    pub fn new() -> Info {
        let mut states = Vec::new();
        let mut names = Vec::new();
        let mut raw = Vec::new();
        for line in include_str!("states.txt").lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split_whitespace().collect();
            names.push(f[0].to_string());
            raw.push(f);
        }
        let idx: HashMap<&str, usize> = names.iter().enumerate().map(|(i, n)| (n.as_str(), i)).collect();
        for f in &raw {
            let sprite = SPRNAMES.iter().position(|s| *s == f[1]).expect("sprite");
            let fb = f[2].as_bytes();
            let mut frame = (fb[0] - b'A') as u32;
            if fb.len() > 1 && fb[1] == b'!' {
                frame |= 0x8000;
            }
            states.push(State {
                sprite,
                frame,
                tics: f[3].parse().unwrap(),
                action: if f[4] == "-" { String::new() } else { f[4].to_string() },
                next: idx[f[5]],
                misc1: 0,
                misc2: 0,
            });
        }
        let st = |s: &str| *idx.get(s).unwrap_or_else(|| panic!("state {}", s));
        let snd = |s: &str| sfx_num(s);
        let mut mobjs = Vec::new();
        for line in include_str!("mobjs.txt").lines() {
            if line.starts_with('#') || line.trim().is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split_whitespace().collect();
            mobjs.push(MobjInfo {
                name: f[0].to_string(),
                doomednum: f[1].parse().unwrap(),
                spawnstate: st(f[2]),
                spawnhealth: f[3].parse().unwrap(),
                seestate: st(f[4]),
                seesound: snd(f[5]),
                reactiontime: f[6].parse().unwrap(),
                attacksound: snd(f[7]),
                painstate: st(f[8]),
                painchance: f[9].parse().unwrap(),
                painsound: snd(f[10]),
                meleestate: st(f[11]),
                missilestate: st(f[12]),
                deathstate: st(f[13]),
                xdeathstate: st(f[14]),
                deathsound: snd(f[15]),
                speed: f[16].parse().unwrap(),
                radius: f[17].parse().unwrap(),
                height: f[18].parse().unwrap(),
                mass: f[19].parse().unwrap(),
                damage: f[20].parse().unwrap(),
                activesound: snd(f[21]),
                flags: parse_flags(f[22]),
                raisestate: st(f[23]),
            });
        }
        assert_eq!(states.len(), 967);
        assert_eq!(mobjs.len(), 137);
        let mut misc = HashMap::new();
        misc.insert("Initial Health".to_string(), 100);
        Info {
            states,
            state_names: names,
            mobjs,
            sprnames: SPRNAMES.iter().map(|s| s.to_string()).collect(),
            sfxnames: SFXNAMES.iter().map(|s| s.to_string()).collect(),
            strings: HashMap::new(),
            pars: HashMap::new(),
            misc,
        }
    }

    pub fn state(&self, name: &str) -> usize {
        self.state_names.iter().position(|n| n == name).unwrap_or_else(|| panic!("state {}", name))
    }
    pub fn mobj(&self, name: &str) -> usize {
        self.mobjs.iter().position(|m| m.name == name).unwrap_or_else(|| panic!("mobj {}", name))
    }
    pub fn by_doomednum(&self, n: i32) -> Option<usize> {
        self.mobjs.iter().position(|m| m.doomednum == n)
    }
    pub fn string<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.strings.get(key).map(|s| s.as_str()).unwrap_or(default)
    }
}
