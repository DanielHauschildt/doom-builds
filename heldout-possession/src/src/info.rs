//! Game tables from data/*.json (chapter 00 §6). Patches (chapter 15) may change them, so they live in `Info`.
use crate::action::Action;
use crate::json::{self, Json};

#[derive(Clone, Debug)]
pub struct State {
    pub sprite: i32,
    pub frame: i32, // picture number, full-bright as 32768 added
    pub tics: i32,
    pub action: Action,
    pub next: usize,
    pub misc1: i32,
    pub misc2: i32,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct MobjInfo {
    pub label: String,
    pub doomednum: i32, // -1 for none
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
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: usize,
    pub flags: u32,
    pub raisestate: usize,
}

#[derive(Clone, Debug)]
pub struct WeaponInfo {
    pub ammo: usize, // 0 bullets,1 shells,2 cells,3 rockets,5 none
    pub upstate: usize,
    pub downstate: usize,
    pub readystate: usize,
    pub atkstate: usize,
    pub flashstate: usize,
}

#[derive(Clone, Debug)]
pub struct SfxInfo {
    pub name: String,
    pub priority: i32,
    pub link: Option<usize>,
    pub pitch: i32,
    pub volume: i32,
}

#[derive(Clone, Debug)]
pub struct Switch {
    pub off: String,
    pub on: String,
    pub game: i32,
}

#[derive(Clone, Debug)]
pub struct AnimDef {
    pub is_texture: bool,
    pub first: String,
    pub last: String,
    pub speed: i32,
}

#[derive(Clone, Debug)]
pub struct Text {
    pub key: String,
    pub text: String,
    pub patch_name: Option<String>,
}

#[derive(Clone)]
pub struct Info {
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponInfo>,
    pub sfx: Vec<SfxInfo>,
    pub sprnames: Vec<String>,
    pub music: Vec<String>,
    pub texts: Vec<Text>,
    pub switches: Vec<Switch>,
    pub anims: Vec<AnimDef>,
    /// Starting health and bullets (patchable, ch15)
    pub initial_health: i32,
    pub initial_bullets: i32,
    /// Cheat sequences (patchable), by name: "iddqd" ...
    pub cheats: Vec<(String, String)>,
}

// Flags (flags.json)
pub const MF_SPECIAL: u32 = 1;
pub const MF_SOLID: u32 = 2;
pub const MF_SHOOTABLE: u32 = 4;
pub const MF_NOSECTOR: u32 = 8;
pub const MF_NOBLOCKMAP: u32 = 16;
pub const MF_AMBUSH: u32 = 32;
pub const MF_JUSTHIT: u32 = 64;
pub const MF_JUSTATTACKED: u32 = 128;
pub const MF_SPAWNCEILING: u32 = 256;
pub const MF_NOGRAVITY: u32 = 512;
pub const MF_DROPOFF: u32 = 1024;
pub const MF_PICKUP: u32 = 2048;
pub const MF_NOCLIP: u32 = 4096;
pub const MF_SLIDE: u32 = 8192;
pub const MF_FLOAT: u32 = 16384;
pub const MF_TELEPORT: u32 = 32768;
pub const MF_MISSILE: u32 = 65536;
pub const MF_DROPPED: u32 = 131072;
pub const MF_SHADOW: u32 = 262144;
pub const MF_NOBLOOD: u32 = 524288;
pub const MF_CORPSE: u32 = 1048576;
pub const MF_INFLOAT: u32 = 2097152;
pub const MF_COUNTKILL: u32 = 4194304;
pub const MF_COUNTITEM: u32 = 8388608;
pub const MF_SKULLFLY: u32 = 16777216;
pub const MF_NOTDMATCH: u32 = 33554432;
pub const MF_TRANSLATION: u32 = 201326592;
pub const MF_TRANSSHIFT: u32 = 26;

pub const FF_FULLBRIGHT: i32 = 32768;
pub const FF_FRAMEMASK: i32 = 32767;

fn st(j: &Json) -> usize {
    if j.is_null() { 0 } else { j.get("state").i() as usize }
}

impl Info {
    pub fn load() -> Info {
        let states_j = json::parse(include_str!("../data/states.json"));
        let things_j = json::parse(include_str!("../data/things.json"));
        let weapons_j = json::parse(include_str!("../data/weapons.json"));
        let sounds_j = json::parse(include_str!("../data/sounds.json"));
        let sprites_j = json::parse(include_str!("../data/sprites.json"));
        let music_j = json::parse(include_str!("../data/music.json"));
        let texts_j = json::parse(include_str!("../data/texts.json"));
        let switches_j = json::parse(include_str!("../data/switches.json"));
        let anims_j = json::parse(include_str!("../data/animations.json"));

        let sfx: Vec<SfxInfo> = sounds_j
            .get("data")
            .arr()
            .iter()
            .map(|s| SfxInfo {
                name: s.get("name").s().unwrap_or("").to_string(),
                priority: s.get("priority").i() as i32,
                link: None,
                pitch: s.get("pitch").i() as i32,
                volume: s.get("volume change").i() as i32,
            })
            .collect();
        let mut sfx = sfx;
        for (i, s) in sounds_j.get("data").arr().iter().enumerate() {
            if let Some(n) = s.get("plays instead").s() {
                sfx[i].link = sfx.iter().position(|x| x.name == n);
            }
        }
        let sound_num = |j: &Json| -> usize {
            match j.s() {
                None => 0,
                Some(n) => sfx.iter().position(|x| x.name == n).unwrap_or_else(|| panic!("sound {n}")),
            }
        };

        let states = states_j
            .get("data")
            .arr()
            .iter()
            .map(|s| {
                let fb = if s.get("full bright").b() { FF_FULLBRIGHT } else { 0 };
                State {
                    sprite: s.get("sprite number").i() as i32,
                    frame: s.get("frame").i() as i32 | fb,
                    tics: s.get("duration").i() as i32,
                    action: match s.get("action").s() {
                        Some(a) => Action::from_label(a),
                        None => Action::None,
                    },
                    next: s.get("next").i() as usize,
                    misc1: s.get("x offset").i() as i32,
                    misc2: s.get("y offset").i() as i32,
                    label: s.get("label").s().unwrap_or("").to_string(),
                }
            })
            .collect();

        let mobjinfo = things_j
            .get("data")
            .arr()
            .iter()
            .map(|t| MobjInfo {
                label: t.get("label").s().unwrap_or("").to_string(),
                doomednum: t.get("thing number").opt_i().unwrap_or(-1) as i32,
                spawnstate: st(t.get("first state")),
                spawnhealth: t.get("health").i() as i32,
                seestate: st(t.get("see state")),
                seesound: sound_num(t.get("see sound")),
                reactiontime: t.get("reaction time").i() as i32,
                attacksound: sound_num(t.get("attack sound")),
                painstate: st(t.get("pain state")),
                painchance: t.get("pain chance").i() as i32,
                painsound: sound_num(t.get("pain sound")),
                meleestate: st(t.get("melee state")),
                missilestate: st(t.get("missile state")),
                deathstate: st(t.get("death state")),
                xdeathstate: st(t.get("gib state")),
                deathsound: sound_num(t.get("death sound")),
                speed: t.get("speed").i() as i32,
                radius: t.get("radius").i() as i32,
                height: t.get("height").i() as i32,
                mass: t.get("mass").i() as i32,
                damage: t.get("damage").i() as i32,
                activesound: sound_num(t.get("active sound")),
                flags: t.get("flags").i() as u32,
                raisestate: st(t.get("raise state")),
            })
            .collect();

        let weapons = weapons_j
            .get("data")
            .arr()
            .iter()
            .map(|w| WeaponInfo {
                ammo: w.get("ammo number").i() as usize,
                upstate: st(w.get("raise state")),
                downstate: st(w.get("lower state")),
                readystate: st(w.get("ready state")),
                atkstate: st(w.get("fire state")),
                flashstate: st(w.get("flash state")),
            })
            .collect();

        let sprnames = sprites_j.get("data").arr().iter().map(|s| s.s().unwrap().to_string()).collect();
        let music = music_j.get("data").arr().iter().map(|m| m.get("name").s().unwrap().to_string()).collect();
        let texts = texts_j
            .get("data")
            .obj()
            .iter()
            .map(|(k, v)| Text {
                key: k.clone(),
                text: v.get("text").s().unwrap_or("").to_string(),
                patch_name: v.get("patch name").s().map(|s| s.to_string()),
            })
            .collect();
        let switches = switches_j
            .get("data")
            .arr()
            .iter()
            .map(|s| Switch {
                off: s.get("off").s().unwrap().to_string(),
                on: s.get("on").s().unwrap().to_string(),
                game: s.get("game").i() as i32,
            })
            .collect();
        let anims = anims_j
            .get("data")
            .arr()
            .iter()
            .map(|a| AnimDef {
                is_texture: a.get("kind").s() != Some("flat"),
                first: a.get("first").s().unwrap().to_string(),
                last: a.get("last").s().unwrap().to_string(),
                speed: a.get("tics per picture").i() as i32,
            })
            .collect();
        Info {
            states,
            mobjinfo,
            weapons,
            sfx,
            sprnames,
            music,
            texts,
            switches,
            anims,
            initial_health: 100,
            initial_bullets: 50,
            cheats: Vec::new(),
        }
    }

    /// Text by its key in texts.json (after patches).
    pub fn text(&self, key: &str) -> &str {
        self.texts
            .iter()
            .find(|t| t.key == key)
            .map(|t| t.text.as_str())
            .unwrap_or_else(|| panic!("missing text key {key}"))
    }

    pub fn sfx_num(&self, name: &str) -> usize {
        self.sfx.iter().position(|s| s.name == name).unwrap_or_else(|| panic!("sound {name}"))
    }
    pub fn music_num(&self, name: &str) -> usize {
        self.music.iter().position(|s| s == name).unwrap_or_else(|| panic!("music {name}"))
    }
    pub fn state_num(&self, label: &str) -> usize {
        self.states.iter().position(|s| s.label == label).unwrap_or_else(|| panic!("state {label}"))
    }
    pub fn type_num(&self, label: &str) -> usize {
        self.mobjinfo.iter().position(|s| s.label == label).unwrap_or_else(|| panic!("type {label}"))
    }
}
