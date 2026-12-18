//! Data tables: states, object types, weapons, sprites, sounds, music, texts (chapter 00 §6), and the DEHACKED subset (chapter 15).
use super::json::Json;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    None,
    BfgSound, BfgSpray, BrainExplode, BrainDie, BrainExplodeAgain, BrainPain, BrainAwake,
    BspiAttack, VileAttack, VileChase, VileTarget, VileStart, BruisAttack, Fall, HeadAttack,
    CPosRefire, CPosAttack, Chase, BabyMetal, Hoof, Metal, CheckReload, CloseShotgun2, SpawnFly,
    SpawnSound, CyberAttack, Scream, SargAttack, Explode, FaceTarget, FireBfg, FireCGun, Fire,
    FireCrackle, FirePistol, FirePlasma, FireMissile, FireShotgun, StartFire, FireShotgun2,
    XScream, GunFlash, Tracer, TroopAttack, KeenDie, BossDeath, Light1, Light2, Light0,
    LoadShotgun2, Look, SkullAttack, Lower, FatRaise, FatAttack1, FatAttack2, FatAttack3,
    SpidRefire, OpenShotgun2, PainAttack, PainDie, Pain, PlayerScream, Punch, Raise, ReFire,
    SkelMissile, SkelFist, SkelWhoosh, Saw, SPosAttack, BrainSpit, WeaponReady, PosAttack,
}

fn action_from(s: &str) -> Action {
    use Action::*;
    match s {
        "BFG charge sound" => BfgSound,
        "BFG rays" => BfgSpray,
        "Icon death explosions" => BrainExplode,
        "Icon ends level" => BrainDie,
        "Icon explosion again" => BrainExplodeAgain,
        "Icon pain" => BrainPain,
        "Icon wakes" => BrainAwake,
        "arachnotron shot" => BspiAttack,
        "arch-vile blast" => VileAttack,
        "arch-vile chase" => VileChase,
        "arch-vile mark" => VileTarget,
        "arch-vile start" => VileStart,
        "baron attack" => BruisAttack,
        "become passable" => Fall,
        "cacodemon attack" => HeadAttack,
        "chaingunner keeps firing" => CPosRefire,
        "chaingunner shot" => CPosAttack,
        "chase" => Chase,
        "chase with arachnotron step" => BabyMetal,
        "chase with hoof step" => Hoof,
        "chase with metal step" => Metal,
        "check reload" => CheckReload,
        "close super shotgun" => CloseShotgun2,
        "cube flies" => SpawnFly,
        "cube flies with sound" => SpawnSound,
        "cyberdemon rocket" => CyberAttack,
        "death cry" => Scream,
        "demon bite" => SargAttack,
        "explode" => Explode,
        "face target" => FaceTarget,
        "fire BFG" => FireBfg,
        "fire chaingun" => FireCGun,
        "fire follows" => Fire,
        "fire follows with crackle" => FireCrackle,
        "fire pistol" => FirePistol,
        "fire plasma" => FirePlasma,
        "fire rocket" => FireMissile,
        "fire shotgun" => FireShotgun,
        "fire starts" => StartFire,
        "fire super shotgun" => FireShotgun2,
        "gib sound" => XScream,
        "gun flash" => GunFlash,
        "homing" => Tracer,
        "imp attack" => TroopAttack,
        "last Keen" => KeenDie,
        "last boss" => BossDeath,
        "light 1" => Light1,
        "light 2" => Light2,
        "light off" => Light0,
        "load super shotgun" => LoadShotgun2,
        "look for a target" => Look,
        "lost soul charge" => SkullAttack,
        "lower weapon" => Lower,
        "mancubus ready" => FatRaise,
        "mancubus volley 1" => FatAttack1,
        "mancubus volley 2" => FatAttack2,
        "mancubus volley 3" => FatAttack3,
        "mastermind keeps firing" => SpidRefire,
        "open super shotgun" => OpenShotgun2,
        "pain elemental attack" => PainAttack,
        "pain elemental death" => PainDie,
        "pain sound" => Pain,
        "player death cry" => PlayerScream,
        "punch" => Punch,
        "raise weapon" => Raise,
        "refire" => ReFire,
        "revenant launch" => SkelMissile,
        "revenant punch" => SkelFist,
        "revenant swing" => SkelWhoosh,
        "saw" => Saw,
        "shotgun guy shot" => SPosAttack,
        "spit cube" => BrainSpit,
        "weapon ready" => WeaponReady,
        "zombieman shot" => PosAttack,
        _ => panic!("unknown action {}", s),
    }
}

#[derive(Clone, Debug)]
pub struct State {
    pub sprite: i32,
    pub frame: i32, // with 0x8000 full bright
    pub tics: i32,
    pub action: Action,
    pub next: i32,
    pub misc1: i32,
    pub misc2: i32,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct MobjInfo {
    pub label: String,
    pub doomednum: i32,
    pub spawnstate: i32,
    pub spawnhealth: i32,
    pub seestate: i32,
    pub seesound: i32,
    pub reactiontime: i32,
    pub attacksound: i32,
    pub painstate: i32,
    pub painchance: i32,
    pub painsound: i32,
    pub meleestate: i32,
    pub missilestate: i32,
    pub deathstate: i32,
    pub xdeathstate: i32,
    pub deathsound: i32,
    pub speed: i32,
    pub radius: i32,
    pub height: i32,
    pub mass: i32,
    pub damage: i32,
    pub activesound: i32,
    pub flags: i32,
    pub raisestate: i32,
}

#[derive(Clone, Debug)]
pub struct WeaponInfo {
    pub ammo: i32, // 0..3, 5 = none
    pub upstate: i32,
    pub downstate: i32,
    pub readystate: i32,
    pub atkstate: i32,
    pub flashstate: i32,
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
pub struct Text {
    pub text: String,
    pub patch: Option<String>,
}

#[derive(Clone, Debug)]
pub struct AnimDef {
    pub is_texture: bool,
    pub first: String,
    pub last: String,
}

pub struct Info {
    pub states: Vec<State>,
    pub mobjinfo: Vec<MobjInfo>,
    pub weapons: Vec<WeaponInfo>,
    pub sprnames: Vec<String>,
    pub sfx: Vec<SfxInfo>,
    pub music: Vec<String>,
    pub texts: HashMap<String, Text>,
    pub switches: Vec<(String, String, i32)>,
    pub anims: Vec<AnimDef>,
    pub cheats: HashMap<String, Vec<u8>>, // keyed by dehacked name
    pub bg_flats: HashMap<String, String>,
}

// Object type numbers (things.json order)
pub mod mt {
    pub const PLAYER: usize = 0;
    pub const POSSESSED: usize = 1;
    pub const SHOTGUY: usize = 2;
    pub const VILE: usize = 3;
    pub const FIRE: usize = 4;
    pub const UNDEAD: usize = 5;
    pub const TRACER: usize = 6;
    pub const SMOKE: usize = 7;
    pub const FATSO: usize = 8;
    pub const FATSHOT: usize = 9;
    pub const CHAINGUY: usize = 10;
    pub const TROOP: usize = 11;
    pub const SERGEANT: usize = 12;
    pub const SHADOWS: usize = 13;
    pub const HEAD: usize = 14;
    pub const BRUISER: usize = 15;
    pub const BRUISERSHOT: usize = 16;
    pub const KNIGHT: usize = 17;
    pub const SKULL: usize = 18;
    pub const SPIDER: usize = 19;
    pub const BABY: usize = 20;
    pub const CYBORG: usize = 21;
    pub const PAIN: usize = 22;
    pub const WOLFSS: usize = 23;
    pub const KEEN: usize = 24;
    pub const BOSSBRAIN: usize = 25;
    pub const BOSSSPIT: usize = 26;
    pub const BOSSTARGET: usize = 27;
    pub const SPAWNSHOT: usize = 28;
    pub const SPAWNFIRE: usize = 29;
    pub const BARREL: usize = 30;
    pub const TROOPSHOT: usize = 31;
    pub const HEADSHOT: usize = 32;
    pub const ROCKET: usize = 33;
    pub const PLASMA: usize = 34;
    pub const BFG: usize = 35;
    pub const ARACHPLAZ: usize = 36;
    pub const PUFF: usize = 37;
    pub const BLOOD: usize = 38;
    pub const TFOG: usize = 39;
    pub const IFOG: usize = 40;
    pub const TELEPORTMAN: usize = 41;
    pub const EXTRABFG: usize = 42;
    pub const GREENARMOR: usize = 43;
    pub const BLUEARMOR: usize = 44;
    pub const STIM: usize = 53;
    pub const MEDI: usize = 54;
    pub const SOULSPHERE: usize = 55;
    pub const INV: usize = 56;
    pub const INS: usize = 58;
    pub const CLIP: usize = 63;
    pub const AMMOBOX: usize = 64;
    pub const ROCKETAMMO: usize = 65;
    pub const ROCKETBOX: usize = 66;
    pub const CELL: usize = 67;
    pub const CELLPACK: usize = 68;
    pub const SHELL: usize = 69;
    pub const SHELLBOX: usize = 70;
    pub const CHAINGUN: usize = 73;
    pub const SHOTGUN: usize = 77;
}

// Flags (flags.json)
pub mod mf {
    pub const SPECIAL: i32 = 1;
    pub const SOLID: i32 = 2;
    pub const SHOOTABLE: i32 = 4;
    pub const NOSECTOR: i32 = 8;
    pub const NOBLOCKMAP: i32 = 16;
    pub const AMBUSH: i32 = 32;
    pub const JUSTHIT: i32 = 64;
    pub const JUSTATTACKED: i32 = 128;
    pub const SPAWNCEILING: i32 = 256;
    pub const NOGRAVITY: i32 = 512;
    pub const DROPOFF: i32 = 1024;
    pub const PICKUP: i32 = 2048;
    pub const NOCLIP: i32 = 4096;
    pub const SLIDE: i32 = 8192;
    pub const FLOAT: i32 = 16384;
    pub const TELEPORT: i32 = 32768;
    pub const MISSILE: i32 = 65536;
    pub const DROPPED: i32 = 131072;
    pub const SHADOW: i32 = 262144;
    pub const NOBLOOD: i32 = 524288;
    pub const CORPSE: i32 = 1048576;
    pub const INFLOAT: i32 = 2097152;
    pub const COUNTKILL: i32 = 4194304;
    pub const COUNTITEM: i32 = 8388608;
    pub const SKULLFLY: i32 = 16777216;
    pub const NOTDMATCH: i32 = 33554432;
    pub const TRANSLATION: i32 = 201326592;
    pub const TRANSSHIFT: i32 = 26;
}

impl Info {
    pub fn load() -> Info {
        let sj = Json::parse(include_str!("../../data/sprites.json"));
        let sprnames: Vec<String> = sj.get("data").arr().iter().map(|v| v.s().to_string()).collect();
        let sfxj = Json::parse(include_str!("../../data/sounds.json"));
        let mut sfx: Vec<SfxInfo> = Vec::new();
        for v in sfxj.get("data").arr() {
            sfx.push(SfxInfo {
                name: v.get("name").s().to_string(),
                priority: v.get("priority").i() as i32,
                link: None,
                pitch: v.get("pitch").i() as i32,
                volume: v.get("volume change").i() as i32,
            });
        }
        let names: Vec<String> = sfx.iter().map(|s| s.name.clone()).collect();
        for (i, v) in sfxj.get("data").arr().iter().enumerate() {
            if let Some(l) = v.get("plays instead").opt_s() {
                sfx[i].link = names.iter().position(|n| n == l);
            }
        }
        let sound_num = |v: &Json| -> i32 {
            match v.opt_s() {
                Some(n) => names.iter().position(|x| x == n).expect("sound") as i32,
                None => 0,
            }
        };
        let stj = Json::parse(include_str!("../../data/states.json"));
        let states: Vec<State> = stj
            .get("data")
            .arr()
            .iter()
            .map(|v| State {
                sprite: v.get("sprite number").i() as i32,
                frame: v.get("frame").i() as i32 | if v.get("full bright").b() { 0x8000 } else { 0 },
                tics: v.get("duration").i() as i32,
                action: v.get("action").opt_s().map(action_from).unwrap_or(Action::None),
                next: v.get("next").i() as i32,
                misc1: v.get("x offset").i() as i32,
                misc2: v.get("y offset").i() as i32,
                label: v.get("label").s().to_string(),
            })
            .collect();
        let st = |v: &Json| -> i32 {
            if v.is_null() {
                0
            } else {
                v.get("state").i() as i32
            }
        };
        let tj = Json::parse(include_str!("../../data/things.json"));
        let mobjinfo: Vec<MobjInfo> = tj
            .get("data")
            .arr()
            .iter()
            .map(|v| MobjInfo {
                label: v.get("label").s().to_string(),
                doomednum: v.get("thing number").opt_i().unwrap_or(-1) as i32,
                spawnstate: st(v.get("first state")),
                spawnhealth: v.get("health").i() as i32,
                seestate: st(v.get("see state")),
                seesound: sound_num(v.get("see sound")),
                reactiontime: v.get("reaction time").i() as i32,
                attacksound: sound_num(v.get("attack sound")),
                painstate: st(v.get("pain state")),
                painchance: v.get("pain chance").i() as i32,
                painsound: sound_num(v.get("pain sound")),
                meleestate: st(v.get("melee state")),
                missilestate: st(v.get("missile state")),
                deathstate: st(v.get("death state")),
                xdeathstate: st(v.get("gib state")),
                deathsound: sound_num(v.get("death sound")),
                speed: v.get("speed").i() as i32,
                radius: v.get("radius").i() as i32,
                height: v.get("height").i() as i32,
                mass: v.get("mass").i() as i32,
                damage: v.get("damage").i() as i32,
                activesound: sound_num(v.get("active sound")),
                flags: v.get("flags").i() as i32,
                raisestate: st(v.get("raise state")),
            })
            .collect();
        let wj = Json::parse(include_str!("../../data/weapons.json"));
        let weapons = wj
            .get("data")
            .arr()
            .iter()
            .map(|v| WeaponInfo {
                ammo: v.get("ammo number").i() as i32,
                upstate: st(v.get("raise state")),
                downstate: st(v.get("lower state")),
                readystate: st(v.get("ready state")),
                atkstate: st(v.get("fire state")),
                flashstate: st(v.get("flash state")),
            })
            .collect();
        let mj = Json::parse(include_str!("../../data/music.json"));
        let music = mj.get("data").arr().iter().map(|v| v.get("name").s().to_string()).collect();
        let xj = Json::parse(include_str!("../../data/texts.json"));
        let mut texts = HashMap::new();
        for (k, v) in xj.get("data").obj() {
            texts.insert(
                k.clone(),
                Text { text: v.get("text").s().to_string(), patch: v.get("patch name").opt_s().map(|s| s.to_string()) },
            );
        }
        let swj = Json::parse(include_str!("../../data/switches.json"));
        let switches = swj
            .get("data")
            .arr()
            .iter()
            .map(|v| (v.get("off").s().to_string(), v.get("on").s().to_string(), v.get("game").i() as i32))
            .collect();
        let aj = Json::parse(include_str!("../../data/animations.json"));
        let anims = aj
            .get("data")
            .arr()
            .iter()
            .map(|v| AnimDef {
                is_texture: v.get("kind").s() != "flat",
                first: v.get("first").s().to_string(),
                last: v.get("last").s().to_string(),
            })
            .collect();
        let mut cheats = HashMap::new();
        for (n, c) in [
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
        ] {
            cheats.insert(n.to_string(), c.as_bytes().to_vec());
        }
        Info { states, mobjinfo, weapons, sprnames, sfx, music, texts, switches, anims, cheats, bg_flats: HashMap::new() }
    }

    pub fn text(&self, key: &str) -> &str {
        match self.texts.get(key) {
            Some(t) => &t.text,
            None => panic!("no text {}", key),
        }
    }

    pub fn sfx_num(&self, name: &str) -> usize {
        self.sfx.iter().position(|s| s.name == name).unwrap_or_else(|| panic!("no sfx {}", name))
    }

    /// Apply a DEHACKED patch (chapter 15). `nocheats` ignores cheat blocks.
    pub fn apply_dehacked(&mut self, data: &[u8], nocheats: bool) {
        // join lines: handle backslashes
        let raw: Vec<u8> = data.iter().cloned().filter(|&b| b != 0).collect();
        let text = String::from_utf8_lossy(&raw).into_owned();
        let mut lines: Vec<String> = text.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l).to_string()).collect();
        if lines.is_empty() {
            return;
        }
        let first = lines.remove(0);
        if first != "Patch File for DeHackEd v3.0" && first != "Patch File for DeHackEd v2.3" {
            return;
        }
        // Backslash processing: done before lines are looked at.
        let mut joined: Vec<String> = Vec::new();
        let mut i = 0;
        while i < lines.len() {
            let mut cur = String::new();
            let mut line = lines[i].clone();
            i += 1;
            loop {
                let bytes: Vec<char> = line.chars().collect();
                let mut out = String::new();
                let mut k = 0;
                let mut cont = false;
                while k < bytes.len() {
                    if bytes[k] == '\\' {
                        if k + 1 == bytes.len() {
                            cont = true;
                            k += 1;
                        } else if bytes[k + 1] == 'n' {
                            out.push('\n');
                            k += 2;
                        } else {
                            out.push(bytes[k + 1]);
                            k += 2;
                        }
                    } else {
                        out.push(bytes[k]);
                        k += 1;
                    }
                }
                cur.push_str(&out);
                if cont && i < lines.len() {
                    line = lines[i].trim_start().to_string();
                    i += 1;
                } else {
                    break;
                }
            }
            joined.push(cur);
        }
        #[derive(PartialEq)]
        enum Blk {
            None,
            Frame(Option<usize>),
            Strings,
            Cheat,
            Skip,
        }
        let mut blk = Blk::None;
        let mut allow_ext = false;
        for line in joined {
            let l = line.trim_start_matches(|c: char| c == ' ' || c == '\t');
            if l.starts_with('#') {
                if l.contains("*allow-extended-strings*") {
                    allow_ext = true;
                }
                continue;
            }
            if l.trim().is_empty() {
                blk = Blk::None;
                continue;
            }
            if blk == Blk::None {
                let mut words = l.split_whitespace();
                let w0 = words.next().unwrap_or("");
                let wl = w0.to_ascii_lowercase();
                if wl == "frame" {
                    let num = words.next().and_then(|n| n.parse::<i64>().ok());
                    let ok = w0 == "Frame" && matches!(num, Some(n) if (0..=966).contains(&n));
                    blk = Blk::Frame(if ok { Some(num.unwrap() as usize) } else { None });
                } else if wl == "[strings]" && allow_ext {
                    blk = Blk::Strings;
                } else if wl == "cheat" {
                    blk = Blk::Cheat;
                } else if ["thing", "weapon", "ammo", "misc", "sound", "text", "pointer"].contains(&wl.as_str()) {
                    blk = Blk::Skip;
                }
                continue;
            }
            let Some(eq) = l.find('=') else { continue };
            let name = l[..eq].trim();
            let value = l[eq + 1..].trim();
            match &blk {
                Blk::Frame(Some(n)) => {
                    let n = *n;
                    let v = parse_int(value);
                    let nl = name.to_ascii_lowercase();
                    if n == 966 {
                        let w = &mut self.weapons[0];
                        match nl.as_str() {
                            "duration" => w.ammo = v,
                            "codep frame" => w.upstate = v,
                            "next frame" => w.downstate = v,
                            "unknown 1" => w.readystate = v,
                            "unknown 2" => w.atkstate = v,
                            _ => return,
                        }
                        continue;
                    }
                    let s = &mut self.states[n];
                    match nl.as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                Blk::Strings => {
                    if name.starts_with("BGFLAT") || name == "BGCASTCALL" {
                        self.bg_flats.insert(name.to_string(), value.to_string());
                        continue;
                    }
                    if name == "EMPTYSTRING" || name.starts_with("HUSTR_CHATMACRO") {
                        continue;
                    }
                    let mut orig: Option<String> = None;
                    let mut key_found: Option<String> = None;
                    for (k, t) in self.texts.iter() {
                        if t.patch.as_deref() == Some(name) {
                            orig = Some(t.text.clone());
                            key_found = Some(k.clone());
                        }
                    }
                    let (Some(orig), Some(key)) = (orig, key_found) else { continue };
                    if key == "startup CD-ROM" {
                        continue;
                    }
                    let mut value = value.to_string();
                    if key == "ask quicksave" || key == "ask quickload" {
                        let cnt_s = value.matches("%s").count();
                        let cnt_pct = value.matches('%').count();
                        if cnt_s > 1 || cnt_pct != cnt_s {
                            continue;
                        }
                        if cnt_s == 0 {
                            value = value.clone();
                        }
                    }
                    for (k, t) in self.texts.iter_mut() {
                        if t.text == orig && k != "empty slot" && !k.starts_with("chat macro") && k != "startup CD-ROM" {
                            t.text = value.clone();
                        }
                    }
                }
                Blk::Cheat => {
                    if nocheats {
                        continue;
                    }
                    let key = self.cheats.keys().find(|k| k.eq_ignore_ascii_case(name)).cloned();
                    if let Some(k) = key {
                        let origlen = self.cheats[&k].len();
                        let mut code: Vec<u8> = value.bytes().take_while(|&b| b != 255).collect();
                        code.truncate(origlen);
                        self.cheats.insert(k, code);
                    }
                }
                _ => {}
            }
        }
    }
}

fn parse_int(s: &str) -> i32 {
    let b = s.as_bytes();
    let mut i = 0;
    let mut neg = false;
    if i < b.len() && (b[i] == b'-' || b[i] == b'+') {
        neg = b[i] == b'-';
        i += 1;
    }
    let mut v: i64 = 0;
    while i < b.len() && b[i].is_ascii_digit() {
        v = v * 10 + (b[i] - b'0') as i64;
        i += 1;
    }
    (if neg { -v } else { v }) as i32
}
