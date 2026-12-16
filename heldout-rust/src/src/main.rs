mod defs;
mod info;
mod wad;
mod strings;
mod game;
mod gfx;
mod setup;
mod maputl;
mod map;
mod sight;
mod mobj;
mod user;
mod pspr;
mod inter;
mod enemy;
mod spec;
mod g_game;
mod wi;
mod finale;
mod st;
mod hu;
mod am;
mod sound;
mod dehacked;
mod hash;
mod init;
mod r_main;
mod v_video;
mod display;
mod ui_draw;
mod menu;
mod input;
#[cfg(feature = "sdl")]
mod sdl_main;

use std::io::Write;

pub fn fatal(msg: &str) -> ! {
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

pub struct Args { pub v: Vec<String> }
impl Args {
    pub fn check(&self, name: &str) -> Option<usize> {
        self.v.iter().position(|a| a.eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool { self.check(name).is_some() }
    pub fn val(&self, name: &str) -> Option<String> {
        self.check(name).and_then(|i| self.v.get(i + 1).cloned())
    }
    pub fn vals(&self, name: &str, n: usize) -> Option<Vec<String>> {
        let i = self.check(name)?;
        if i + n < self.v.len() { Some(self.v[i + 1..=i + n].to_vec()) } else { None }
    }
}

fn main() {
    let args = Args { v: std::env::args().collect() };
    let iwad = args.val("-iwad").unwrap_or_else(|| "doom2.wad".to_string());
    let mut files: Vec<String> = Vec::new();
    if let Some(i) = args.check("-file") {
        for a in &args.v[i + 1..] { if a.starts_with('-') { break; } files.push(a.clone()); }
    }
    let playdemo = args.val("-playdemo");
    if let Some(d) = &playdemo {
        if std::path::Path::new(&format!("{}.lmp", d)).exists() { files.push(format!("{}.lmp", d)); }
        else if d.to_ascii_lowercase().ends_with(".lmp") && std::path::Path::new(d).exists() { files.push(d.clone()); }
    }
    let gv = args.val("-gameversion");
    let mut g = game::Game::new_from_iwad(&iwad, &files, gv.as_deref(), args.has("-nodeh"));
    g.nomonsters = args.has("-nomonsters");
    g.respawnparm = args.has("-respawn");
    g.fastparm = args.has("-fast");
    if args.has("-altdeath") { g.deathmatch = 2; } else if args.has("-deathmatch") { g.deathmatch = 1; }
    if g.gameversion <= defs::EXE_DOOM_1_2 && g.deathmatch == 2 { g.deathmatch = 1; }
    g.avg_parm = args.has("-avg");
    g.timer_parm = args.val("-timer").and_then(|s| s.parse().ok());
    g.nodrawers = args.has("-nodraw");

    let mut hashout: Option<std::io::BufWriter<std::fs::File>> = args.val("-statehash").map(|f| {
        std::io::BufWriter::new(std::fs::File::create(&f).unwrap_or_else(|e| fatal(&format!("cannot create {}: {}", f, e))))
    });
    let statedump: Option<i32> = args.val("-statedump").and_then(|s| s.parse().ok());
    let dumpbase = args.val("-statehash").unwrap_or_else(|| "statedump".to_string());
    let maxtics: Option<i64> = args.val("-maxtics").and_then(|s| s.parse().ok());
    let framedump: Option<(i32, String)> = args.vals("-framedump", 2).and_then(|v| v[0].parse().ok().map(|t| (t, v[1].clone())));
    let mut videoout: Option<std::io::BufWriter<std::fs::File>> = args.val("-videoout").map(|f| {
        std::io::BufWriter::new(std::fs::File::create(&f).unwrap_or_else(|e| fatal(&format!("cannot create {}: {}", f, e))))
    });
    let audioout = args.val("-audioout");
    let mut audio: Vec<i16> = Vec::new();
    let blocks: i32 = args.val("-screenblocks").and_then(|s| s.parse().ok()).unwrap_or(9).clamp(3, 11);
    let detail: i32 = args.val("-detail").and_then(|s| s.parse().ok()).unwrap_or(0).clamp(0, 1);
    // debugging aid: -snapshot <gametic> <file> dumps the frame after that tic in any game state
    let snapshot: Option<(i32, String)> = args.vals("-snapshot", 2).and_then(|v| v[0].parse().ok().map(|t| (t, v[1].clone())));
    g.mn.screenblocks = blocks; g.mn.screen_size = blocks - 3; g.mn.detail_level = detail;
    let headless = g.nodrawers || hashout.is_some() || framedump.is_some() || videoout.is_some() || audioout.is_some()
        || snapshot.is_some() || maxtics.is_some() || args.has("-headless");
    let drawing = !g.nodrawers && (framedump.is_some() || videoout.is_some() || audioout.is_some() || snapshot.is_some());
    let mut disp = if drawing { Some(display::Display::new(&g, blocks, detail)) } else { None };

    // start
    let mut startskill = defs::SK_MEDIUM;
    let mut startepisode = 1;
    let mut startmap = 1;
    let mut autostart = false;
    if let Some(s) = args.val("-skill") { startskill = s.as_bytes()[0] as i32 - b'1' as i32; autostart = true; }
    if let Some(s) = args.val("-episode") { startepisode = s.as_bytes()[0] as i32 - b'0' as i32; startmap = 1; autostart = true; }
    if let Some(i) = args.check("-warp") {
        if g.gamemode == defs::GameMode::Commercial {
            startmap = args.v.get(i + 1).and_then(|s| s.parse().ok()).unwrap_or(1);
        } else {
            startepisode = args.v.get(i + 1).map(|s| s.as_bytes()[0] as i32 - b'0' as i32).unwrap_or(1);
            startmap = args.v.get(i + 2).map(|s| s.as_bytes()[0] as i32 - b'0' as i32).unwrap_or(1);
        }
        autostart = true;
    }
    if let Some(d) = &playdemo {
        g.singledemo = true;
        let name = std::path::Path::new(d).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or(d.clone());
        g.g_defered_play_demo(&name);
    } else if autostart {
        g.g_init_new(startskill, startepisode, startmap);
    } else {
        g.d_start_title();
    }

    #[cfg(feature = "sdl")]
    if !headless {
        let d = display::Display::new(&g, blocks, detail);
        sdl_main::run(g, d);
        return;
    }
    #[cfg(not(feature = "sdl"))]
    let _ = headless;
    // testing aid: -inject "tic:d|u:key,..." posts key events before the given tic and builds local ticcmds
    let inject: Option<Vec<(i32, bool, i32)>> = args.val("-inject").map(|v| v.split(',').filter_map(|e| {
        let p: Vec<&str> = e.split(':').collect();
        if p.len() != 3 { return None; }
        Some((p[0].parse().ok()?, p[1] == "d", p[2].parse().ok()?))
    }).collect());
    let mut tics: i64 = 0;
    let trace = std::env::var("DOOM_TRACE").is_ok();
    loop {
        if let Some(m) = maxtics { if tics >= m { break; } }
        if trace { eprintln!("L {} st={:?} ga={:?} menu={}", g.gametic, g.gamestate, g.gameaction, g.menuactive); }
        if g.advancedemo { g.d_do_advance_demo(); }
        g.m_ticker();
        if let Some(ev) = &inject {
            for &(t, down, key) in ev.iter() {
                if t == g.gametic {
                    g.process_event(input::Event { ty: if down { input::EvType::KeyDown } else { input::EvType::KeyUp }, data1: key, data2: 0, data3: 0 });
                }
            }
            let cp = g.consoleplayer;
            g.netcmds[cp] = g.g_build_ticcmd();
        }
        g.g_ticker();
        if g.quit || g.mn.quit_requested { break; }
        if g.gamestate == defs::GameState::Level {
            let dump = statedump == Some(g.gametic);
            if hashout.is_some() || dump {
                let r = g.state_hash(dump);
                if let Some(h) = &mut hashout { writeln!(h, "{}", r.line).unwrap(); }
                if let Some(j) = r.json {
                    let _ = std::fs::write(format!("{}.{}.json", dumpbase, g.gametic), j);
                }
            }
        }
        if trace && g.gamestate == defs::GameState::Level {
            let p = &g.players[g.consoleplayer];
            if let Some(m) = p.mo {
                let o = &g.mobjs[m];
                eprintln!("T {} lt={} x={} y={} z={} a={:08x} hp={} k={} rnd={} st={} w={} ammo={:?}", g.gametic, g.leveltime, o.x >> 16, o.y >> 16, o.z >> 16, o.angle, p.health, p.killcount, g.prndindex, p.playerstate, p.readyweapon, p.ammo);
            }
        }
        let hashed_tic = if g.gamestate == defs::GameState::Level { Some(g.gametic) } else { None };
        let first_tic = g.leveltime == 1;
        g.gametic += 1;
        tics += 1;
        if let Some(d) = &mut disp {
            d.display(&mut g);
            g.s_update_sounds();
            let mut chunk = Vec::with_capacity(630);
            g.mix_audio(315, &mut chunk);
            if let Some((st, file)) = &snapshot {
                if *st == g.gametic - 1 {
                    let mut buf = d.r.screens[0].clone();
                    buf.extend_from_slice(&d.palette_rgb(&g));
                    std::fs::write(file, buf).unwrap();
                }
            }
            if let Some(t) = hashed_tic {
                if let Some((ft, file)) = &framedump {
                    if *ft == t {
                        let mut buf = d.r.screens[0].clone();
                        buf.extend_from_slice(&d.palette_rgb(&g));
                        std::fs::write(file, buf).unwrap_or_else(|e| fatal(&format!("cannot write {}: {}", file, e)));
                    }
                }
                if !first_tic {
                    if let Some(v) = &mut videoout {
                        let pal = d.palette_rgb(&g);
                        let mut rgb = Vec::with_capacity(64000 * 3);
                        for &p in d.r.screens[0].iter() {
                            let i = p as usize * 3;
                            rgb.extend_from_slice(&pal[i..i + 3]);
                        }
                        v.write_all(&rgb).unwrap();
                    }
                    if audioout.is_some() { audio.extend_from_slice(&chunk); }
                }
            }
        }
        if playdemo.is_none() && maxtics.is_none() && tics > 35 * 60 * 60 { break; }
    }
    if let Some(h) = &mut hashout { h.flush().unwrap(); }
    if let Some(v) = &mut videoout { v.flush().unwrap(); }
    if let Some(f) = &audioout {
        write_wav(f, &audio);
    }
}

fn write_wav(path: &str, samples: &[i16]) {
    let data_len = (samples.len() * 2) as u32;
    let mut b: Vec<u8> = Vec::with_capacity(44 + data_len as usize);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data_len).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&11025u32.to_le_bytes());
    b.extend_from_slice(&(11025u32 * 4).to_le_bytes());
    b.extend_from_slice(&4u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data_len.to_le_bytes());
    for s in samples { b.extend_from_slice(&s.to_le_bytes()); }
    std::fs::write(path, b).unwrap_or_else(|e| fatal(&format!("cannot write {}: {}", path, e)));
}
