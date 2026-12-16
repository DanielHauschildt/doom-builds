mod dump;
mod gpu;
mod json;
mod layout;
mod wadload;
use gpu::{Gpu, Pass};
use std::io::Write;

#[derive(Default)]
struct Opts {
    iwad: Option<String>, files: Vec<String>, playdemo: Option<String>, nodraw: bool, statehash: Option<String>, statedump: Vec<i32>,
    maxtics: Option<i32>, framedump: Vec<(i32, String)>, videoout: Option<String>, audioout: Option<String>,
    screenblocks: i32, detail: i32, gameversion: Option<String>, nodeh: bool,
    skill: i32, episode: i32, map: i32, warp: bool, nomonsters: bool, respawn: bool, fast: bool, timer: i32, batch: u32, verbose: bool, rdump: Option<String>,
}
fn usage() -> ! {
    eprintln!("usage: doom-wgpu -iwad <file> [-playdemo <lump-or-file>] [-nodraw] [-statehash <file>] [-statedump <tic>]\n\
        [-maxtics <n>] [-framedump <tic> <file>] [-videoout <file>] [-audioout <file.wav>] [-screenblocks N] [-detail 0|1]\n\
        [-gameversion v] [-nodeh] [-file pwad...] [-skill 1-5] [-episode n] [-warp <map> | <ep> <map>] [-nomonsters] [-respawn] [-fast]");
    std::process::exit(2)
}
fn parse() -> Opts {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let mut o = Opts { screenblocks: 9, skill: 2, episode: 1, map: 1, batch: 64, ..Default::default() };
    let mut i = 0;
    let next = |i: &mut usize| -> String { *i += 1; a.get(*i).cloned().unwrap_or_else(|| usage()) };
    fn num(s: String) -> i32 { s.parse().unwrap_or_else(|_| usage()) }
    while i < a.len() {
        match a[i].as_str() {
            "-iwad" => o.iwad = Some(next(&mut i)),
            "-file" => while i + 1 < a.len() && !a[i + 1].starts_with('-') { o.files.push(next(&mut i)); },
            "-playdemo" => o.playdemo = Some(next(&mut i)),
            "-nodraw" => o.nodraw = true, "-nodeh" => o.nodeh = true, "-verbose" => o.verbose = true,
            "-statehash" => o.statehash = Some(next(&mut i)),
            "-statedump" => o.statedump.push(num(next(&mut i))),
            "-maxtics" => o.maxtics = Some(num(next(&mut i))),
            "-framedump" => { let t = num(next(&mut i)); o.framedump.push((t, next(&mut i))); }
            "-videoout" => o.videoout = Some(next(&mut i)),
            "-audioout" => o.audioout = Some(next(&mut i)),
            "-screenblocks" => o.screenblocks = num(next(&mut i)).clamp(3, 11), "-detail" => o.detail = num(next(&mut i)).clamp(0, 1),
            "-gameversion" => o.gameversion = Some(next(&mut i)),
            "-skill" => { o.skill = num(next(&mut i)) - 1; o.warp = true; }
            "-episode" => { o.episode = num(next(&mut i)); o.warp = true; }
            "-warp" => { o.map = num(next(&mut i)); if a.get(i + 1).map(|s| s.parse::<i32>().is_ok()).unwrap_or(false) { o.episode = o.map; o.map = num(next(&mut i)); } o.warp = true; }
            "-nomonsters" => o.nomonsters = true, "-respawn" => o.respawn = true, "-fast" => o.fast = true,
            "-timer" => o.timer = num(next(&mut i)), "-batch" => o.batch = num(next(&mut i)).max(1) as u32,
            "-rdump" => o.rdump = Some(next(&mut i)),        // debugging: <prefix>: raw buffers after the run
            x => { eprintln!("unknown option {x}"); usage() }
        }
        i += 1;
    }
    o
}

fn main() { if let Err(e) = run(parse()) { eprintln!("Error: {e}"); std::process::exit(1); } }

const VIDOUT: u64 = 2048; const AUDOUT: u64 = 4_000_000;   // word offsets in `out`, see 00_types.wgsl
const ERRS: &[(i32, &str)] = &[(1, "step limit exceeded"), (2, "stack overflow"), (3, "P_SpawnMapThing: Unknown type"), (4, "Only %i deathmatch spots, 4 required"),
    (6, "P_SpecialThing: Unknown gettable thing"), (7, "Sector with more than 22 adjoining sectors"), (8, "P_RemoveActivePlat: can't find plat!"), (9, "Too many scrolling wall linedefs"),
    (10, "P_StartButton: no button slots left!"), (11, "P_AddActivePlat: no more plats!"), (12, "P_PlayerInSpecialSector: unknown special"),
    (20, "R_TextureNumForName: not found"), (21, "R_FlatNumForName: not found"), (22, "map lump not found"), (40, "too many columns"), (41, "R_FindPlane: no more visplanes"), (42, "R_DrawPlanes: visplane overflow"), (43, "too many spans"), (44, "R_DrawPlanes: opening overflow"), (45, "R_ProjectSprite: invalid sprite frame"), (30, "Demo is from a different game version!")];

/// Writes what the browser page needs: shaders, WAD buffer, tables and the buffer layout.
fn export(dir: &str, game: &wadload::Game, lay: &layout::Layout) -> Result<(), String> {
    let put = |n: &str, d: &[u8]| std::fs::write(format!("{dir}/{n}"), d).map_err(|e| e.to_string());
    put("wad.bin", &game.wad)?; put("tables.bin", bytemuck::cast_slice(&game.tables))?;
    put("sim.wgsl", include_bytes!(concat!(env!("OUT_DIR"), "/sim.wgsl")))?; put("post.wgsl", include_bytes!(concat!(env!("OUT_DIR"), "/post.wgsl")))?;
    put("render.wgsl", include_bytes!(concat!(env!("OUT_DIR"), "/render.wgsl")))?; put("ui.wgsl", include_bytes!(concat!(env!("OUT_DIR"), "/ui.wgsl")))?;
    put("hash.wgsl", include_bytes!(concat!(env!("OUT_DIR"), "/hash.wgsl")))?;
    let w = |s: &str| lay.words(s) * 4;
    let sizes = [w("Globals"), 8192 * w("Mobj"), 12288 * w("Thinker"), 4096 * w("Special"), w("World"), w("Tables"), 4 * w("Player"), game.wad.len(), gpu::OUTBYTES as usize, w("Render")];
    let names = ["err", "errarg", "done", "gametic", "gamestate", "leveltime", "gameepisode", "gamemap", "nhash", "nframes", "gamemode", "in_fwd", "menuactive", "gamma", "opt_audio", "gameaction"];
    let ofs: Vec<String> = names.iter().map(|n| format!("\"{n}\":{}", lay.ofs("Globals", n))).collect();
    let demos: Vec<String> = (1..=4).filter_map(|i| game.find(&format!("DEMO{i}")).map(|l| format!("[{},{}]", game.lumps[l].ofs, game.lumps[l].ofs + game.lumps[l].len))).collect();
    put("meta.json", format!("{{\"sizes\":{sizes:?},\"ofs\":{{{}}},\"gamemode\":{},\"gameversion\":{},\"demos\":[{}]}}", ofs.join(","), game.gamemode, game.gameversion, demos.join(",")).as_bytes())
}

fn run(mut o: Opts) -> Result<(), String> {
    let iwad = o.iwad.clone().unwrap_or_else(|| usage());
    let mut demo_lump = o.playdemo.clone();
    if let Some(d) = &o.playdemo {
        // -playdemo X: lump X, or file X / X.lmp added as a single-lump file
        for f in [d.clone(), format!("{d}.lmp")] {
            if std::path::Path::new(&f).is_file() {
                demo_lump = Some(std::path::Path::new(&f).file_stem().unwrap().to_string_lossy().into_owned());
                o.files.push(f); break;
            }
        }
    }
    let lay = layout::Layout::parse(include_str!("../wgsl/00_types.wgsl"));
    let game = wadload::load(&iwad, &o.files, o.gameversion.as_deref(), o.nodeh, &lay)?;
    if let Ok(dir) = std::env::var("DOOM_EXPORT") { return export(&dir, &game, &lay); }
    let interactive = demo_lump.is_none() && o.maxtics.is_none();
    let draw = !o.nodraw && (interactive || o.videoout.is_some() || !o.framedump.is_empty() || o.audioout.is_some());
    let t0 = std::time::Instant::now();
    let g = Gpu::new(&game.wad, &game.tables)?;
    let sim_m = g.module(include_str!(concat!(env!("OUT_DIR"), "/sim.wgsl")));
    let hash_m = g.module(include_str!(concat!(env!("OUT_DIR"), "/hash.wgsl")));
    let sim = g.pipe(&sim_m, "sim_main");
    let he = g.pipe(&hash_m, "hash_enum"); let hm = g.pipe(&hash_m, "hash_main"); let hf = g.pipe(&hash_m, "hash_fin"); let te = g.pipe(&hash_m, "tic_end");
    let mut draw_pipes = vec![]; let mut post = None; let mut rinit = None;
    if draw {
        let pm = g.module(include_str!(concat!(env!("OUT_DIR"), "/post.wgsl"))); let rm = g.module(include_str!(concat!(env!("OUT_DIR"), "/render.wgsl")));
        let um = g.module(include_str!(concat!(env!("OUT_DIR"), "/ui.wgsl")));
        post = Some(g.pipe(&pm, "post_main")); rinit = Some(g.pipe(&rm, "r_init"));
        if interactive || o.videoout.is_some() || !o.framedump.is_empty() {
            for (e, n) in [("r_bsp", 1), ("r_colsA", 40), ("r_spans", 25), ("r_colsB", 40)] { draw_pipes.push((g.pipe(&rm, e), n)); }
            draw_pipes.push((g.pipe(&um, "ui_main"), 1));
            if interactive || o.videoout.is_some() { draw_pipes.push((g.pipe(&um, "r_pack"), 250)); }
        }
    }
    if o.verbose { eprintln!("pipelines {:?}", t0.elapsed()); }

    // options (chapter 14) and the first game action
    let mut head = vec![game.gamemode, game.gameversion, 0, 0, !draw as i32, o.screenblocks, o.detail, 0,
        interactive as i32, o.skill, o.episode, o.map, o.nomonsters as i32, o.respawn as i32, o.fast as i32, o.timer];
    let action = if let Some(d) = &demo_lump {
        let l = game.find(d).ok_or(format!("W_GetNumForName: {d} not found!"))?;
        head[2] = game.lumps[l].ofs as i32; head[3] = (game.lumps[l].ofs + game.lumps[l].len) as i32;
        3
    } else { 2 };
    g.poke("gamemode", &head);
    g.poke("gameaction", &[action]);
    g.poke("opt_audio", &[o.audioout.is_some() as i32, o.videoout.is_some() as i32]);
    if let Some(p) = &rinit { g.run(&[Pass { pipe: p, n: 1 }], 1, &[]); }
    let mut video = match &o.videoout { Some(p) => Some(std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(p).map_err(|e| format!("{p}: {e}"))?)), None => None };
    let mut audio = match &o.audioout { Some(p) => Some(hound::WavWriter::create(p, hound::WavSpec { channels: 2, sample_rate: 11025, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).map_err(|e| format!("{p}: {e}"))?), None => None };

    let hashing = o.statehash.is_some() || !o.statedump.is_empty();
    let mut hashf = match &o.statehash { Some(p) => Some(std::io::BufWriter::new(std::fs::File::create(p).map_err(|e| format!("{p}: {e}"))?)), None => None };
    let mut tic = 0i32;
    let gi = |n: &str| lay.ofs("Globals", n);
    let headbytes = 64 * 4u64;
    loop {
        let mut n = o.batch as i32;
        if let Some(m) = o.maxtics { n = n.min(m - tic); }
        for &d in &o.statedump { if d >= tic { n = n.min(d + 1 - tic); } }
        for (d, _) in &o.framedump { if *d >= tic { n = n.min(d + 1 - tic); } }
        if n <= 0 { break; }
        g.poke("nhash", &[0, 0]);
        let mut passes = vec![Pass { pipe: &sim, n: 1 }];
        if hashing { passes.extend([Pass { pipe: &he, n: 1 }, Pass { pipe: &hm, n: 5 }, Pass { pipe: &hf, n: 1 }]); }
        if let Some(p) = &post { passes.push(Pass { pipe: p, n: 1 }); }
        for (p, k) in &draw_pipes { passes.push(Pass { pipe: p, n: *k }); }
        passes.push(Pass { pipe: &te, n: 1 });
        let mut want = vec![(gpu::G, 0, headbytes), (gpu::OUT, 0, 64 + 64 * n as u64)];
        if audio.is_some() { want.push((gpu::OUT, AUDOUT * 4, 1260 * n as u64)); }
        if video.is_some() { want.push((gpu::OUT, VIDOUT * 4, 192000 * n as u64)); }
        let r = g.run(&passes, n as u32, &want);
        let (gl, out) = (&r[0], &r[1]);
        if let Some(f) = &mut hashf {
            for k in 0..gl[gi("nhash")] as usize {
                let l = &out[16 + k * 16..];
                writeln!(f, "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}", l[0], l[1], l[2], l[3], l[4], l[6], l[7], l[8], l[9], l[10], l[11]).map_err(|e| e.to_string())?;
            }
        }
        let nf = gl[gi("nframes")] as usize;
        if let Some(a) = &mut audio { for s in &r[2][..nf * 315] { a.write_sample(*s as i16).and_then(|_| a.write_sample((*s >> 16) as i16)).map_err(|e| e.to_string())?; } }
        if let Some(v) = &mut video { v.write_all(bytemuck::cast_slice(&r[r.len() - 1][..nf * 48000])).map_err(|e| e.to_string())?; }
        let err = gl[gi("err")] as i32;
        tic += n;
        for (d, path) in &o.framedump {
            if *d != tic - 1 { continue; }
            if gl[gi("done")] != 0 || gl[gi("framevalid")] == 0 || gl[gi("gamestate")] != 0 { eprintln!("no frame belongs to tic {d}"); continue; }
            let (a, b) = (lay.f("Render", "fb"), lay.f("Render", "rgb"));
            let r = g.run(&[], 0, &[(gpu::REN, a.ofs as u64 * 4, a.words as u64 * 4), (gpu::REN, b.ofs as u64 * 4, b.words as u64 * 4)]);
            let mut f: Vec<u8> = r[0].iter().map(|&x| x as u8).collect();
            for c in &r[1] { f.extend_from_slice(&c.to_le_bytes()[..3]); }
            std::fs::write(path, f).map_err(|e| format!("{path}: {e}"))?;
        }
        if o.statedump.contains(&(tic - 1)) { dump::statedump(&g, tic - 1, o.statehash.as_deref().unwrap_or("state"))?; }
        if err != 0 {
            if let Some(f) = &mut hashf { let _ = f.flush(); }
            let m = ERRS.iter().find(|e| e.0 == err).map(|e| e.1).unwrap_or("internal error");
            return Err(format!("{m} (code {err}, {}, gametic {})", gl[gi("errarg")] as i32, gl[gi("gametic")]));
        }
        if gl[gi("done")] != 0 { tic = gl[gi("gametic")] as i32; break; }
    }
    if let Some(f) = &mut hashf { f.flush().map_err(|e| e.to_string())?; }
    if let Some(f) = &mut video { f.flush().map_err(|e| e.to_string())?; }
    if let Some(a) = audio { a.finalize().map_err(|e| e.to_string())?; }
    if let Some(p) = &o.rdump {
        for (i, n) in [(0, "g"), (1, "mo"), (2, "th"), (4, "world"), (5, "tables"), (6, "pl"), (7, "wad"), (9, "render")] {
            let d = if i == 7 { game.wad.clone() } else { bytemuck::cast_slice::<u32, u8>(&g.run(&[], 0, &[(i, 0, g.sizes[i])])[0]).to_vec() };
            std::fs::write(format!("{p}.{n}"), d).map_err(|e| e.to_string())?;
        }
    }
    if o.verbose { eprintln!("{tic} tics in {:?}", t0.elapsed()); }
    Ok(())
}
