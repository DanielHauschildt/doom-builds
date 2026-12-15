//! DOOM engine written from the chapter 00-17 specification (NECROMANCER variant).
#![allow(clippy::all, non_upper_case_globals, dead_code)]
#[cfg(test)]
mod uitest;
mod automap;
mod dehacked;
mod display;
mod finale;
mod g_game;
mod game;
mod gfx;
mod hash;
mod hud;
mod input;
mod math;
mod menu;
mod p_enemy;
mod p_inter;
mod p_map;
mod p_mobj;
mod p_pspr;
mod p_setup;
mod p_spec;
mod render;
mod save;
mod sound;
mod stbar;
mod strings;
mod tables;
mod wad;
mod wi;
#[cfg(feature = "window")]
mod window;

use game::*;
use std::fs::File;
use std::io::{BufWriter, Write};

struct Args(Vec<String>);
impl Args {
    fn has(&self, n: &str) -> bool { self.0.iter().any(|a| a.eq_ignore_ascii_case(n)) }
    fn vals(&self, n: &str, k: usize) -> Option<&[String]> {
        let i = self.0.iter().position(|a| a.eq_ignore_ascii_case(n))?;
        Some(self.0.get(i + 1..i + 1 + k).unwrap_or_else(|| fail(&format!("option {} needs {} argument(s)", n, k))))
    }
    fn val(&self, n: &str) -> Option<&str> { self.vals(n, 1).map(|v| v[0].as_str()) }
    fn int(&self, n: &str) -> Option<i32> { self.val(n).map(|v| v.parse().unwrap_or_else(|_| fail(&format!("option {}: bad number '{}'", n, v)))) }
}
fn fail(msg: &str) -> ! {
    eprintln!("doom-rs: {}", msg);
    std::process::exit(1);
}
fn create(path: &str) -> BufWriter<File> { BufWriter::with_capacity(1 << 20, File::create(path).unwrap_or_else(|e| fail(&format!("{}: {}", path, e)))) }

const USAGE: &str = "usage: doom-rs -iwad <file> [options]
  -playdemo <lump-or-file>    play a demo, then exit
  -nodraw                     no rendering and no audio
  -statehash <file>           one hash line per level tic
  -statedump <tic>            also write <statehash file>.<tic>.json
  -maxtics <n>                stop after n tics
  -framedump <tic> <file>     64000 palette indices + 768 palette bytes (repeatable)
  -videoout <file>            raw RGB24 320x200 frames, one per displayed tic
  -audioout <file.wav>        11025 Hz stereo s16, 315 sample frames per video frame
  -screenblocks <3..11> -detail <0|1> -gameversion <v> -nodeh
  -warp <map> | <ep> <map>  -skill <1..5>  -fast -respawn -nomonsters  -scale <n> -mouse";

fn main() {
    std::panic::set_hook(Box::new(|i| {
        let m = i.payload();
        let s = m.downcast_ref::<String>().cloned().or_else(|| m.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        eprintln!("Error: {}{}", s, i.location().map(|l| format!(" [{}:{}]", l.file(), l.line())).unwrap_or_default());
    }));
    let args = Args(std::env::args().skip(1).collect());
    if args.has("-help") || args.has("--help") || args.0.is_empty() { println!("{}", USAGE); return; }
    let Some(iwad) = args.val("-iwad").map(str::to_string) else { fail("-iwad <file> is required") };
    let mut wad = wad::Wad::new();
    if let Err(e) = wad.add_file(&iwad) { fail(&e); }

    // The version is chosen from the IWAD alone, so a demo file is added afterwards.
    let mut demo = args.val("-playdemo").map(str::to_string);
    let mut demo_file = None;
    if let Some(d) = &demo {
        let path = [d.clone(), format!("{}.lmp", d)].into_iter().find(|p| std::path::Path::new(p).is_file());
        if let Some(p) = path { demo_file = std::fs::read(&p).ok(); } else if wad.check_num(d).is_none() { fail(&format!("demo {} not found", d)); }
    }
    let mut g = Box::new(Game::new(wad, &iwad, args.val("-gameversion"), args.has("-nodeh")));
    if let Some(d) = demo_file { g.wad.add_lump("\u{1}DEMO", d); demo = Some("\u{1}DEMO".into()); }

    if let Some(b) = args.int("-screenblocks") { g.disp.screenblocks = b.clamp(3, 11); }
    if let Some(d) = args.int("-detail") { g.disp.detail = (d != 0) as i32; }
    g.fastparm = args.has("-fast");
    g.respawnparm = args.has("-respawn");
    g.nomonsters = args.has("-nomonsters");

    let nodraw = args.has("-nodraw");
    let hash_path = args.val("-statehash").map(str::to_string);
    let dumps: Vec<(i32, String)> = args.0.iter().enumerate().filter(|(_, a)| a.eq_ignore_ascii_case("-framedump")).map(|(i, _)| {
        match (args.0.get(i + 1).and_then(|s| s.parse().ok()), args.0.get(i + 2)) { (Some(t), Some(f)) => (t, f.clone()), _ => fail("-framedump needs <tic> <file>") }
    }).collect();
    let statedump = args.int("-statedump");
    let video = args.val("-videoout").map(str::to_string);
    let audio = args.val("-audioout").map(str::to_string);
    let headless = nodraw || hash_path.is_some() || statedump.is_some() || !dumps.is_empty() || video.is_some() || audio.is_some();

    if let Some(d) = demo {
        g.singledemo = true;
        g.defered_play_demo(&d);
    } else if args.has("-warp") || args.has("-skill") {
        let skill = args.int("-skill").unwrap_or(3) - 1;
        let (e, m) = match args.vals("-warp", 1) {
            None => (1, 1),
            Some(_) if g.gamemode == COMMERCIAL => (1, args.int("-warp").unwrap()),
            Some(_) => { let v = args.vals("-warp", 2).unwrap(); (v[0].parse().unwrap_or(1), v[1].parse().unwrap_or(1)) }
        };
        g.init_new(skill, e, m);
    } else {
        g.start_title();
    }

    if !headless {
        #[cfg(feature = "window")]
        {
            let r = window::run(&mut g, args.int("-scale").unwrap_or(3).clamp(1, 8) as u32, args.has("-mouse"));
            if let Err(e) = r { fail(&format!("cannot open a window: {}", e)); }
            return;
        }
        #[cfg(not(feature = "window"))]
        fail("built without window support; use -playdemo with -nodraw, -statehash, -framedump or -videoout");
    }

    let maxtics = args.int("-maxtics").unwrap_or(i32::MAX);
    let mut hash = hash_path.as_ref().map(|p| create(p));
    let mut video = video.map(|p| create(&p));
    let mut pcm: Vec<i16> = vec![];
    g.snd.enabled = audio.is_some() && !nodraw;
    let draw = !nodraw && (video.is_some() || !dumps.is_empty() || audio.is_some());
    let last_dump = if video.is_none() && audio.is_none() { dumps.iter().map(|d| d.0).max() } else { None };

    // Errors of the emulated game (I_Error) must not lose the output written so far.
    let run = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        while g.gametic < maxtics && !g.quit {
            g.run_tic();
            if g.demo_ended { break; }
            let level = g.gamestate == GS_LEVEL;
            #[cfg(feature = "base-game")]
            if g.gametic % std::env::var("TR").map_or(175, |s| s.parse().unwrap()) == 0 { eprintln!("{}", g.trace()); }
            if level {
                if let Some(h) = &mut hash { h.write_all(g.hash_line().as_bytes()).unwrap_or_else(|e| fail(&format!("-statehash: {}", e))); }
                if statedump == Some(g.gametic) {
                    let p = format!("{}.{}.json", hash_path.as_deref().unwrap_or("statedump"), g.gametic);
                    if let Err(e) = std::fs::write(&p, g.dump_json()) { fail(&format!("{}: {}", p, e)); }
                }
            }
            // The first tic of the program is never displayed.
            if draw && g.gametic > 0 {
                g.update_sounds();
                g.display();
                g.disp.melt = None;
                let mut buf = [0i16; 2 * sound::FRAMES_PER_TIC];
                let gr = &mut *g;
                gr.snd.mix(&gr.wad, &mut buf);
                if level {
                    if audio.is_some() { pcm.extend_from_slice(&buf); }
                    if let Some(v) = &mut video {
                        let pal = g.gfx.rgb_palette();
                        let mut out = Vec::with_capacity(192000);
                        for &p in &g.gfx.screens[0] { out.extend_from_slice(&pal[p as usize * 3..p as usize * 3 + 3]); }
                        v.write_all(&out).unwrap_or_else(|e| fail(&format!("-videoout: {}", e)));
                    }
                    for (t, f) in &dumps {
                        if *t != g.gametic { continue; }
                        let mut out = g.gfx.screens[0].clone();
                        out.extend_from_slice(&g.gfx.rgb_palette());
                        if let Err(e) = std::fs::write(f, out) { fail(&format!("{}: {}", f, e)); }
                    }
                }
            }
            let t = g.gametic;
            g.gametic += 1;
            if hash.is_none() && statedump.is_none() && last_dump.map_or(false, |l| t >= l) { break; }
        }
    }));
    for w in [&mut hash, &mut video].into_iter().flatten() { if let Err(e) = w.flush() { fail(&format!("write error: {}", e)); } }
    if let Some(p) = audio {
        if let Err(e) = write_wav(&p, &pcm) { fail(&format!("{}: {}", p, e)); }
    }
    if run.is_err() { std::process::exit(1); }
}

fn write_wav(path: &str, pcm: &[i16]) -> std::io::Result<()> {
    let mut w = BufWriter::new(File::create(path)?);
    let n = pcm.len() as u32 * 2;
    w.write_all(b"RIFF")?;
    w.write_all(&(36 + n).to_le_bytes())?;
    w.write_all(b"WAVEfmt ")?;
    for v in [16u32, 1 | 2 << 16, 11025, 11025 * 4, 4 | 16 << 16] { w.write_all(&v.to_le_bytes())?; }
    w.write_all(b"data")?;
    w.write_all(&n.to_le_bytes())?;
    for s in pcm { w.write_all(&s.to_le_bytes())?; }
    w.flush()
}
