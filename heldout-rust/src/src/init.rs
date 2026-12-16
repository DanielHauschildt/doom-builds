// Startup: IWAD identification, version, tables (spec ch01 §3, ch16 §16.2)
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::wad::Wad;

pub const PARS: [[i32; 10]; 4] = [
    [0; 10],
    [0, 30, 75, 120, 90, 165, 180, 180, 30, 165],
    [0, 90, 90, 90, 120, 90, 360, 240, 30, 170],
    [0, 90, 45, 90, 150, 90, 90, 165, 30, 135],
];
pub const CPARS: [i32; 32] = [30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150,
    240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30];

pub fn version_from_arg(a: &str) -> Option<i32> {
    Some(match a {
        "1.2" => EXE_DOOM_1_2, "1.5" => EXE_DOOM_1_5, "1.666" => EXE_DOOM_1_666, "1.7" => EXE_DOOM_1_7,
        "1.8" => EXE_DOOM_1_8, "1.9" => EXE_DOOM_1_9, "hacx" => EXE_HACX, "ultimate" => EXE_ULTIMATE,
        "final" => EXE_FINAL, "final2" => EXE_FINAL2, "chex" => EXE_CHEX,
        _ => return None,
    })
}

impl Game {
    pub fn new_from_iwad(iwad: &str, files: &[String], gameversion_arg: Option<&str>, nodeh: bool) -> Game {
        let mut g = Game::default();
        let mut wad = Wad::new();
        if let Err(e) = wad.add_file(iwad) { crate::fatal(&format!("cannot open IWAD {}: {}", iwad, e)); }
        // mission from file name
        let base = std::path::Path::new(iwad).file_name().map(|s| s.to_string_lossy().to_ascii_lowercase()).unwrap_or_default();
        let mut mission = match base.as_str() {
            "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => GameMission::Doom2,
            "plutonia.wad" => GameMission::PackPlut,
            "tnt.wad" => GameMission::PackTnt,
            "doom.wad" | "doom1.wad" | "freedoom1.wad" => GameMission::Doom,
            "chex.wad" => GameMission::PackChex,
            "hacx.wad" => GameMission::PackHacx,
            _ => GameMission::None,
        };
        if mission == GameMission::None {
            for l in &wad.lumps {
                let n = crate::wad::name8(&l.name);
                if n == "MAP01" { mission = GameMission::Doom2; break; }
                if n == "E1M1" { mission = GameMission::Doom; break; }
            }
            if mission == GameMission::None { crate::fatal("Unknown or invalid IWAD file."); }
        }
        let logical = match mission { GameMission::PackChex => GameMission::Doom, GameMission::PackHacx => GameMission::Doom2, m => m };
        let mut mode = if logical == GameMission::Doom {
            if wad.check_num("E4M1") > 0 { GameMode::Retail }
            else if wad.check_num("E3M1") > 0 { GameMode::Registered }
            else { GameMode::Shareware }
        } else { GameMode::Commercial };
        let mut version;
        if let Some(a) = gameversion_arg {
            version = match version_from_arg(a) { Some(v) => v, None => crate::fatal(&format!("Unknown game version '{}'", a)) };
        } else if mission == GameMission::PackChex { version = EXE_CHEX; }
        else if mission == GameMission::PackHacx { version = EXE_HACX; }
        else if mode == GameMode::Shareware || mode == GameMode::Registered || (mode == GameMode::Commercial && mission == GameMission::Doom2) {
            version = EXE_DOOM_1_9;
            for i in 1..=3 {
                let n = wad.check_num(&format!("DEMO{}", i));
                if n > 0 {
                    let d = wad.lump(n as usize);
                    if d.is_empty() { continue; }
                    let v = d[0];
                    match v {
                        0..=4 => { version = EXE_DOOM_1_2; break; }
                        106 => { version = EXE_DOOM_1_666; break; }
                        107 => { version = EXE_DOOM_1_7; break; }
                        108 => { version = EXE_DOOM_1_8; break; }
                        109 => { version = EXE_DOOM_1_9; break; }
                        _ => {}
                    }
                }
            }
        } else if mode == GameMode::Retail { version = EXE_ULTIMATE; }
        else { version = EXE_FINAL; }
        if version < EXE_ULTIMATE && mode == GameMode::Retail { mode = GameMode::Registered; }
        if version < EXE_FINAL && mode == GameMode::Commercial && (mission == GameMission::PackTnt || mission == GameMission::PackPlut) {
            mission = GameMission::Doom2;
        }
        g.gamemode = mode;
        g.gamemission = mission;
        g.gameversion = version;
        g.states = STATES_INIT.to_vec();
        g.mobjinfo = MOBJINFO_INIT.to_vec();
        g.pars = PARS;
        g.cpars = CPARS;
        g.itemrespawnque = vec![MapThing::default(); ITEMQUESIZE];
        g.itemrespawntime = vec![0; ITEMQUESIZE];
        g.wipegamestate = GameState::DemoScreen as i32;
        g.viewactive = true;
        g.st = crate::st::StState::new();
        g.hu.show_messages = true;
        g.mn = crate::menu::MenuState::new(g.gamemode, 9, 0);
        // D_CheckNetGame (single node): player 0 is in the game
        g.playeringame[0] = true;
        g.consoleplayer = 0;
        g.displayplayer = 0;
        // IWAD dehacked
        if !nodeh {
            let n = wad.check_num("DEHACKED");
            if n >= 0 {
                let text: String = wad.lump(n as usize).iter().map(|&b| b as char).collect();
                g.apply_dehacked(&text);
            }
        }
        let mut modified = false;
        for f in files {
            if let Err(e) = wad.add_file(f) { crate::fatal(&format!("cannot open {}: {}", f, e)); }
            modified = true;
        }
        g.gfx = crate::gfx::Gfx::init(&wad, &SPRNAMES[..], modified);
        g.wad = wad;
        g.init_switch_list();
        g.init_pic_anims();
        g
    }
}
