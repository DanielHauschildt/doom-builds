// Native host: reads files and the command line, runs the compute shaders, writes what they produce.
// Everything that belongs to the game happens in shaders/*.wgsl.
mod gpu;
mod script;
use gpu::*;
use std::io::Write;
pub mod gen { include!(concat!(env!("CARGO_MANIFEST_DIR"), "/gen/manifest.rs")); }
use gen::*;

fn die(s: &str) -> ! { eprintln!("doom-rs: {s}"); std::process::exit(1) }

struct Args(Vec<String>);
impl Args {
    fn pos(&self, n: &str) -> Option<usize> { self.0.iter().position(|a| a.eq_ignore_ascii_case(n)) }
    fn has(&self, n: &str) -> bool { self.pos(n).is_some() }
    fn val(&self, n: &str) -> Option<&str> { self.vals(n, 0) }
    fn vals(&self, n: &str, k: usize) -> Option<&str> { self.pos(n).and_then(|i| self.0.get(i + 1 + k)).map(|s| s.as_str()) }
    fn num(&self, n: &str) -> Option<i32> { self.val(n).map(|v| v.trim().parse().unwrap_or(0)) }
}
fn digit(s: &str) -> i32 { s.bytes().next().map(|b| b as i32 - 48).unwrap_or(0) }

fn find_iwad(a: &Args) -> String {
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    let mut dirs = vec![".".to_string()];
    if let Ok(e) = std::env::current_exe() { if let Some(d) = e.parent() { dirs.push(d.to_string_lossy().into()); } }
    if let Ok(d) = std::env::var("DOOMWADDIR") { dirs.push(d); }
    if let Ok(d) = std::env::var("DOOMWADPATH") { dirs.extend(d.split(':').map(String::from)); }
    dirs.push("/usr/share/games/doom".into());
    if let Some(n) = a.val("-iwad") {
        if std::path::Path::new(n).is_file() { return n.into(); }
        for d in &dirs { let p = format!("{d}/{n}"); if std::path::Path::new(&p).is_file() { return p; } }
        die(&format!("game file {n} not found"));
    }
    for d in &dirs { for n in names { let p = format!("{d}/{n}"); if std::path::Path::new(&p).is_file() { return p; } } }
    die("no game file found; use -iwad <file>")
}

fn main() {
    let a = Args(std::env::args().skip(1).collect());
    let iwad = find_iwad(&a);
    let mut wad = std::fs::read(&iwad).unwrap_or_else(|e| die(&format!("{iwad}: {e}")));
    while wad.len() % 4 != 0 { wad.push(0); }
    let mut set: Vec<(usize, i32)> = vec![];
    // game and version by file name (chapter 16)
    let base = std::path::Path::new(&iwad).file_name().unwrap().to_string_lossy().to_lowercase();
    let kind = match base.as_str() { "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => 2, "plutonia.wad" => 4, "tnt.wad" => 3, "doom.wad" | "doom1.wad" | "freedoom1.wad" => 1, "chex.wad" => 5, "hacx.wad" => 6, _ => 0 };
    let kind = match a.val("-pack") { Some(p) if kind != 1 && kind != 5 && (kind != 0 || find_lump(&wad, "MAP01").is_some()) => match p.to_lowercase().as_str() { "doom2" => 2, "tnt" => 3, "plutonia" => 4, _ => die("unknown -pack") }, _ => kind };
    set.push((G_GAMEKIND, kind));
    if let Some(v) = a.val("-gameversion") {
        let names = ["1.2", "1.5", "1.666", "1.7", "1.8", "1.9", "hacx", "ultimate", "final", "final2", "chex"];
        match names.iter().position(|n| *n == v) { Some(i) => set.push((G_VERSION, i as i32 + 1)), None => die(&format!("Unknown game version {v}; known: {names:?}")) }
    }
    let doom2 = if kind == 0 { find_lump(&wad, "MAP01").is_some() } else { matches!(kind, 2 | 3 | 4 | 6) };
    // what to begin with (chapter 01)
    let (mut skill, mut ep, mut map, mut begin) = (2, 1, 1, 0);
    if let Some(s) = a.val("-skill") { skill = digit(s) - 1; begin = 3; }
    if let Some(s) = a.val("-episode") { ep = digit(s); map = 1; begin = 3; }
    if let Some(s) = a.val("-warp") {
        begin = 3;
        if doom2 { map = s.parse().unwrap_or(0); } else { ep = digit(s); map = a.vals("-warp", 1).map(digit).filter(|d| (0..=9).contains(d)).unwrap_or(1); }
    }
    let demo = a.val("-playdemo").or(a.val("-timedemo"));
    set.push((G_DEMOADR, -1));
    if let Some(n) = demo {
        begin = 1;
        let f = if n.to_lowercase().ends_with(".lmp") { n.to_string() } else { format!("{n}.lmp") };
        if let Ok(mut d) = std::fs::read(&f) {
            set.push((G_DEMOADR, wad.len() as i32)); set.push((G_DEMOLEN, d.len() as i32));
            while d.len() % 4 != 0 { d.push(0); }
            wad.extend(d);
        } else {
            let mut b = [0u8; 8];
            for (i, c) in n.to_uppercase().bytes().take(8).enumerate() { b[i] = c; }
            set.push((G_DEMON0, i32::from_le_bytes(b[..4].try_into().unwrap()))); set.push((G_DEMON1, i32::from_le_bytes(b[4..].try_into().unwrap())));
        }
    }
    if a.has("-solo-net") { set.push((G_OPTSOLONET, 1)); if begin == 0 { begin = 3; } }
    set.extend([(G_NEWSKILL, skill), (G_NEWEP, ep), (G_NEWMAP, map), (G_BEGIN, begin)]);
    for (o, g) in [("-respawn", G_OPTRESPAWN), ("-fast", G_OPTFAST), ("-nomonsters", G_OPTNOMON), ("-nodeh", G_NODEH), ("-nocheats", G_NOCHEATDEH)] { if a.has(o) { set.push((g, 1)); } }
    if a.has("-altdeath") { set.push((G_DEATHMATCH, 2)); } else if a.has("-deathmatch") { set.push((G_DEATHMATCH, 1)); }
    if a.has("-avg") { set.push((G_OPTTIMER, 20)); } else if let Some(t) = a.num("-timer") { set.push((G_OPTTIMER, t)); }
    let maxtics = a.num("-maxtics").unwrap_or(i32::MAX);
    let hashfile = a.val("-statehash").map(String::from);
    let mut dumps: Vec<i32> = a.val("-statedump").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    dumps.sort(); dumps.reverse();
    let script = a.val("-script").map(String::from);
    if let Some(t) = a.val("-turbo") { set.push((G_TURBO, t.parse().unwrap_or(0).clamp(10, 400))); } else if a.has("-turbo") { set.push((G_TURBO, 200)); }
    let savedir = a.val("-savedir").unwrap_or(".").to_string();
    if let Some(n) = a.num("-loadgame") { if demo.is_none() { set.retain(|x| x.0 != G_BEGIN); set.extend([(G_BEGIN, 2), (G_LOADSLOT, n)]); begin = 2; } }
    if begin == 0 && script.is_none() && maxtics == i32::MAX { die("nothing to do: this program has no window. Give -playdemo, or -maxtics with a game"); }
    set.extend([(G_FREE, script.is_none() as i32), (G_TICLIMIT, maxtics), (G_HASHON, (hashfile.is_some() || !dumps.is_empty()) as i32), (G_DUMPTIC, dumps.last().copied().unwrap_or(-1)), (G_BUDGET, a.num("-budget").unwrap_or(4000)), (G_PC, P_INIT as i32)]);

    // pictures and sound
    let video = a.val("-videoout").map(String::from);
    let audio = a.val("-audioout").map(String::from);
    let fdump = a.vals("-framedump", 1).map(|f| (a.num("-framedump").unwrap(), f.to_string()));
    let draw = video.is_some() || audio.is_some() || fdump.is_some() || a.has("-draw");
    set.extend([(G_SETBLOCKS, a.num("-screenblocks").unwrap_or(9)), (G_SETDETAIL, a.num("-detail").unwrap_or(0)), (G_VSIZENEW, 1), (G_OPTMSGS, 1), (G_SFXVOL, 8), (G_SNDCHANS, 8), (G_MSENS, 5), (G_MUSVOL, 8),
        (G_FDTIC, fdump.as_ref().map(|f| f.0).unwrap_or(-1)), (G_VIDEO, video.is_some() as i32), (G_AUDIO, audio.is_some() as i32), (G_DRAWON, draw as i32)]);
    let mut vf = video.map(|f| std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(&f).unwrap_or_else(|e| die(&format!("{f}: {e}")))));
    let mut af = audio.map(|f| hound::WavWriter::create(&f, hound::WavSpec { channels: 2, sample_rate: 11025, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).unwrap_or_else(|e| die(&format!("{f}: {e}"))));

    let verbose = a.has("-verbose");
    let t0 = std::time::Instant::now();
    let gpu = Gpu::new(&wad, verbose);
    for (w, v) in &set { gpu.write(*w, &[*v]); }
    if verbose { eprintln!("ready after {:?}", t0.elapsed()); }
    let mut hf = hashfile.as_ref().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap_or_else(|e| die(&format!("{f}: {e}")))));
    let rounds = a.num("-rounds").unwrap_or(24) as usize;
    let mut idle = 0;
    let t1 = std::time::Instant::now();
    let (mut subs, mut started) = (0u32, false);
    loop {
        subs += 1;
        let mut want = vec![(GSCAL, 1024), (OUTQ, OUTMAX * 12)];
        if vf.is_some() { want.push((FRQ, FRMAX * 48000)); }
        if af.is_some() { want.push((AUQ, AUMAX * 315)); }
        let chain: Vec<usize> = if !started { [CHAIN_INIT, CHAIN_ROUND].concat() } else if draw { [CHAIN_ROUND, CHAIN_DRAW].concat() } else { CHAIN_ROUND.into() };
        let s = gpu.run(&chain, rounds, &want);
        let g = |w: usize| s[0][w - GSCAL];
        for l in s[1].chunks(12).take(g(G_OUTN) as usize) {
            if let Some(f) = &mut hf { writeln!(f, "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}", l[0], l[1], l[2], l[3], l[4], l[5], l[6], l[7], l[8], l[9], l[10]).unwrap(); }
        }
        if let Some(f) = &mut vf { let n = g(G_FRN) as usize; if n > 0 { f.write_all(bytemuck::cast_slice(&s[2][..n * 48000])).unwrap_or_else(|e| die(&e.to_string())); gpu.write(G_FRN, &[0]); } }
        if let Some(f) = &mut af { let n = g(G_AUN) as usize; if n > 0 { for v in &s[s.len() - 1][..n * 315] { f.write_sample(*v as i16).unwrap(); f.write_sample((*v >> 16) as i16).unwrap(); } gpu.write(G_AUN, &[0]); } }
        if g(G_FDUMP) == 1 {
            let p = gpu.run(&[], 0, &[(FB, 64000), (PALRGB, 256)]);
            let mut o: Vec<u8> = p[0].iter().map(|c| *c as u8).collect();
            for c in &p[1] { o.extend(&c.to_le_bytes()[..3]); }
            let f = &fdump.as_ref().unwrap().1; std::fs::write(f, o).unwrap_or_else(|e| die(&format!("{f}: {e}")));
            gpu.write(G_FDUMP, &[2]);
        }
        if g(G_DUMPING) != 0 && g(G_PC) == P_OUTWAIT as i32 {
            dump(&gpu, g(G_DUMPN) as usize, &format!("{}.{}.json", hashfile.as_deref().unwrap_or("state"), dumps.pop().unwrap()));
            gpu.write(G_DUMPING, &[0]);
            gpu.write(G_DUMPTIC, &[dumps.last().copied().unwrap_or(-1)]);
        }
        saves(&gpu, &s[0], &mut |slot, d| { let f = format!("{savedir}/doomsav{slot}.dsg"); match d { Some(d) => { std::fs::write(&f, d).unwrap_or_else(|e| die(&format!("{f}: {e}"))); None } None => std::fs::read(&f).ok() } });
        if g(G_OUTN) != 0 { gpu.write(G_OUTN, &[0]); }
        if g(G_ERR) != 0 {
            if let Some(f) = &mut hf { f.flush().unwrap(); }
            die(&format!("fatal error {} ({}) at tic {}", g(G_ERR), g(G_ERRARG), g(G_GAMETIC)));
        }
        if g(G_PC) == P_WAIT as i32 {
            if started && (g(G_DONE) != 0 || g(G_GAMETIC) >= maxtics) { if verbose { eprintln!("{} tics, {} submissions, {} steps, {:?}", g(G_GAMETIC), subs, g(G_STEPS), t1.elapsed()); } break; }
            started = true;
            if let Some(f) = &script { script::run(&gpu, f); return; }
            gpu.write(G_GO, &[1]);
        }
        if verbose && idle == g(G_STEPS) { eprintln!("stuck? pc {} steps {} tic {}", g(G_PC), g(G_STEPS), g(G_GAMETIC)); if subs > 50 { std::process::exit(2); } }
        idle = g(G_STEPS);
    }
    if let Some(f) = &mut hf { f.flush().unwrap(); }
    if let Some(f) = &mut vf { f.flush().unwrap(); }
    if let Some(f) = af { f.finalize().unwrap(); }
}

/// Saved games: the shader makes and reads the bytes, this only passes them to whoever keeps them.
pub fn saves(gpu: &Gpu, s: &[i32], keep: &mut dyn FnMut(usize, Option<Vec<u8>>) -> Option<Vec<u8>>) {
    let g = |w: usize| s[w - GSCAL];
    if g(G_SAVED) != 0 {
        let (slot, n) = (g(G_SAVED) as usize - 1, g(G_SAVELEN) as usize);
        let d = gpu.run(&[], 0, &[(SAVEB, n.div_ceil(4))]);
        keep(slot, Some(bytemuck::cast_slice::<i32, u8>(&d[0])[..n].to_vec()));
        if slot < 6 { gpu.write(SLOTD + slot * 8 + 1, &d[0][..6]); gpu.write(SLOTD + slot * 8, &[1]); }
        gpu.write(G_SAVED, &[0]);
    }
    if g(G_LOADREQ) != 0 && g(G_LOADED) == 0 {
        let ok = match keep(g(G_LOADREQ) as usize - 1, None) { Some(mut d) if d.len() >= 50 => { while d.len() % 4 != 0 { d.push(0); } gpu.write(SAVEB, &bytemuck::pod_collect_to_vec::<u8, i32>(&d)); 1 } _ => 2 };
        gpu.write(G_LOADED, &[ok]);
    }
}

fn find_lump(w: &[u8], name: &str) -> Option<usize> {
    let r = |p: usize| w.get(p..p + 4).map(|b| i32::from_le_bytes(b.try_into().unwrap()) as usize).unwrap_or(0);
    let (n, d) = (r(4), r(8));
    (0..n).find(|i| w.get(d + i * 16 + 8..d + i * 16 + 16).map(|b| b.iter().take_while(|c| **c != 0).map(|c| c.to_ascii_uppercase()).eq(name.bytes())).unwrap_or(false))
}

// -statedump: the values that the shader listed, section by section, with their names
fn dump(gpu: &Gpu, n: usize, file: &str) {
    let s = gpu.run(&[], 0, &[(DUMPIX, 8), (DUMPQ, n.clamp(1, DUMPMAX))]);
    let sec = |k: usize| &s[1][(s[0][k] as usize).min(s[1].len())..(s[0][k + 1] as usize).min(s[1].len())];
    let row = |names: &str, v: &[i32]| -> String { names.split(' ').zip(v).map(|(n, v)| format!("\"{n}\":{v}")).collect::<Vec<_>>().join(",") };
    let pn = "life body x y z angle momx momy momz viewz viewheight deltaviewheight bob health armor armorclass weapon nextweapon bullets shells cells rockets maxbullets maxshells maxcells maxrockets own0 own1 own2 own3 own4 own5 own6 own7 own8 key0 key1 key2 key3 key4 key5 power0 power1 power2 power3 power4 power5 backpack kills items secrets redflash pickupflash extralight fixedlight refire attackdown usedown cheats attacker weaponstate weapontics weaponx weapony flashstate flashtics flashx flashy";
    let on = "type x y z angle momx momy momz floorz ceilingz radius height health state tics sprite picture flags movedir movecount reactiontime threshold lastlook target tracer player";
    let sn = "floor ceiling light special tag floorflat ceilingflat mover noise soundtarget";
    let mut o = format!("{{\"random\":{},\n\"players\":[", sec(0)[0]);
    let (p, mut i, np) = (sec(1), 0, pn.split(' ').count());
    let mut v = vec![];
    while i < p.len() { if p[i] != 0 { v.push(format!("{{{}}}", row(pn, &p[i + 1..(i + 1 + np).min(p.len())]))); i += 1 + np; } else { v.push("null".into()); i += 1; } }
    o += &v.join(",\n"); o += "],\n\"objects\":[";
    o += &sec(2)[1..].chunks(26).map(|c| format!("{{{}}}", row(on, c))).collect::<Vec<_>>().join(",\n"); o += "],\n\"sectors\":[";
    o += &sec(3).chunks(10).map(|c| format!("{{{}}}", row(sn, c))).collect::<Vec<_>>().join(",\n");
    o += &format!("],\n\"lines_and_sides\":{:?},\n\"movers_and_touched_lines\":{:?}}}\n", sec(4), sec(5));
    std::fs::write(file, o).unwrap_or_else(|e| die(&format!("{file}: {e}")));
}
