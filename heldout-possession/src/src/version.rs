//! Choosing game, edition and version (chapter 16 §16.2).
use crate::game::*;
use crate::wad::{fatal, Wad};

pub fn detect(wad: &Wad, iwad_path: &str, args: &crate::gameloop::Args) -> (GameMission, GameMode, GameVersion) {
    let base = std::path::Path::new(iwad_path).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
    let mut mission = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => GameMission::Doom2,
        "plutonia.wad" => GameMission::Plutonia,
        "tnt.wad" => GameMission::Tnt,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => GameMission::Doom,
        "chex.wad" => GameMission::Chex,
        "hacx.wad" => GameMission::Hacx,
        _ => {
            let mut m = None;
            for l in &wad.lumps {
                let n = l.name();
                if n == "MAP01" {
                    m = Some(GameMission::Doom2);
                    break;
                }
                if n == "E1M1" {
                    m = Some(GameMission::Doom);
                    break;
                }
            }
            m.unwrap_or_else(|| fatal("Unknown or invalid IWAD file."))
        }
    };
    // edition: a lump that is the very first in the file doesn't count
    let has_not_first = |name: &str| wad.check_num(name).map(|i| i != 0).unwrap_or(false);
    let mut mode = match mission {
        GameMission::Doom | GameMission::Chex => {
            if has_not_first("E4M1") {
                GameMode::Retail
            } else if has_not_first("E3M1") {
                GameMode::Registered
            } else {
                GameMode::Shareware
            }
        }
        _ => {
            if let Some(p) = args.value("-pack") {
                mission = match p.to_ascii_lowercase().as_str() {
                    "doom2" => GameMission::Doom2,
                    "tnt" => GameMission::Tnt,
                    "plutonia" => GameMission::Plutonia,
                    _ => fatal("Invalid parameter for -pack"),
                };
            }
            GameMode::Commercial
        }
    };
    let version = if let Some(v) = args.value("-gameversion") {
        match v.as_str() {
            "1.2" => GameVersion::V1_2,
            "1.5" => GameVersion::V1_5,
            "1.666" => GameVersion::V1_666,
            "1.7" => GameVersion::V1_7,
            "1.8" => GameVersion::V1_8,
            "1.9" => GameVersion::V1_9,
            "hacx" => GameVersion::Hacx,
            "ultimate" => GameVersion::Ultimate,
            "final" => GameVersion::Final,
            "final2" => GameVersion::Final2,
            "chex" => GameVersion::Chex,
            _ => {
                eprintln!("Supported game versions: 1.2 1.5 1.666 1.7 1.8 1.9 hacx ultimate final final2 chex");
                fatal(&format!("Unknown game version '{v}'"))
            }
        }
    } else {
        match (mission, mode) {
            (GameMission::Chex, _) => GameVersion::Chex,
            (GameMission::Hacx, _) => GameVersion::Hacx,
            (GameMission::Doom, GameMode::Retail) => GameVersion::Ultimate,
            (GameMission::Tnt, _) | (GameMission::Plutonia, _) => GameVersion::Final,
            _ => {
                let mut v = GameVersion::V1_9;
                for d in ["DEMO1", "DEMO2", "DEMO3"] {
                    let Some(i) = wad.check_num(d) else { continue };
                    if i == 0 {
                        continue;
                    }
                    let b = wad.lump(i);
                    if b.is_empty() {
                        continue;
                    }
                    let found = match b[0] {
                        0..=4 => Some(GameVersion::V1_2),
                        106 => Some(GameVersion::V1_666),
                        107 => Some(GameVersion::V1_7),
                        108 => Some(GameVersion::V1_8),
                        109 => Some(GameVersion::V1_9),
                        _ => None,
                    };
                    if let Some(f) = found {
                        v = f;
                        break;
                    }
                }
                v
            }
        }
    };
    if version < GameVersion::Ultimate && mode == GameMode::Retail {
        mode = GameMode::Registered;
    }
    if version < GameVersion::Final && matches!(mission, GameMission::Tnt | GameMission::Plutonia) {
        mission = GameMission::Doom2;
    }
    (mission, mode, version)
}
