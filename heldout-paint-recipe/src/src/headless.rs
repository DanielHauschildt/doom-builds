//! Running the game without a window: demo playback, timing, checks.
use crate::game::*;

pub fn load_game(args: &[String]) -> Game {
    let mut wad = wad::Wad::new();
    let iwad = arg_value(args, "-iwad").unwrap_or_else(|| "doom.wad".to_string());
    if let Err(e) = wad.add_file(&iwad, true) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
    let mut file_added = false;
    for f in arg_values(args, "-file") {
        if let Err(e) = wad.add_file(&f, false) {
            eprintln!("{}", e);
            std::process::exit(1);
        }
        file_added = true;
    }
    for opt in ["-playdemo", "-timedemo"] {
        if let Some(name) = arg_value(args, opt) {
            let fname = if name.to_ascii_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            if std::path::Path::new(&fname).exists() {
                let _ = wad.add_file(&fname, false);
            }
        }
    }
    let use_deh = wad.check_num("FREEDOOM").is_some() && !has_arg(args, "-nodeh");
    let deh = if use_deh { wad.check_num("DEHACKED").map(|l| wad.lump(l).to_vec()) } else { None };
    let mut g = Game::new(wad, file_added);
    if let Some(d) = &deh {
        if let Err(e) = g.apply_dehacked(d, !has_arg(args, "-nocheats")) {
            eprintln!("DEHACKED: {}", e);
        }
    }
    if has_arg(args, "-novariant") {
        g.variant_on = false;
    }
    g
}

pub fn has_arg(args: &[String], a: &str) -> bool {
    args.iter().any(|x| x.eq_ignore_ascii_case(a))
}
pub fn arg_value(args: &[String], a: &str) -> Option<String> {
    let i = args.iter().position(|x| x.eq_ignore_ascii_case(a))?;
    args.get(i + 1).filter(|v| !v.starts_with('-')).cloned()
}
pub fn arg_values(args: &[String], a: &str) -> Vec<String> {
    let Some(i) = args.iter().position(|x| x.eq_ignore_ascii_case(a)) else { return vec![] };
    args[i + 1..].iter().take_while(|v| !v.starts_with('-')).cloned().collect()
}

pub fn demo_lump_name(name: &str) -> String {
    let base = std::path::Path::new(name).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let stem = match base.rfind('.') {
        Some(i) if base[i..].eq_ignore_ascii_case(".lmp") => base[..i].to_string(),
        _ => base,
    };
    stem.to_ascii_uppercase()
}

/// Plays a recording without picture. Returns the exit code.
pub fn run_headless(args: &[String]) -> i32 {
    let mut g = load_game(args);
    let name = arg_value(args, "-timedemo").or_else(|| arg_value(args, "-playdemo"));
    let Some(name) = name else {
        eprintln!("headless: need -playdemo or -timedemo");
        return 1;
    };
    g.demo.singledemo = true;
    g.demo.timedemo = has_arg(args, "-timedemo");
    g.defer_play_demo(&demo_lump_name(&name));
    let trace = has_arg(args, "-tracetics");
    let cmds = [TicCmd::default(); 4];
    let mut last_state = None;
    let mut last_ps = PlayerState::Live;
    loop {
        if last_state != Some(g.gamestate) {
            println!("tic {}: state {:?} map E{}M{}", g.gametic, g.gamestate, g.gameepisode, g.gamemap);
            last_state = Some(g.gamestate);
        }
        if g.players[g.consoleplayer].playerstate != last_ps {
            last_ps = g.players[g.consoleplayer].playerstate;
            println!("tic {}: player {:?} lt {}", g.gametic, last_ps, g.leveltime);
        }
        g.ticker(&cmds);
        if trace && g.gamestate == GameState::Level {
            let p = &g.players[0];
            if let Some(mo) = p.mo {
                let m = &g.mobjs[mo as usize];
                println!("tic {} lt {} map {} x {} y {} z {} a {:08x} hp {} rnd {} st {:?}", g.gametic, g.leveltime, g.gamemap, m.x, m.y, m.z, m.angle, p.health, g.rng.prndindex, g.gamestate);
            }
        }
        for e in g.events.drain(..) {
            if let GameEvent::Quit(msg) = e {
                if !msg.is_empty() {
                    println!("{}", msg);
                }
            }
        }
        if g.game_exit_requested {
            break;
        }
    }
    println!("end: gametic {} gamestate {:?} map E{}M{} leveltime {} kills {}/{} rnd {}", g.gametic, g.gamestate, g.gameepisode, g.gamemap, g.leveltime, g.players[0].killcount, g.totalkills, g.rng.prndindex);
    0
}
