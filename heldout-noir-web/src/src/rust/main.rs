// Thin host: reads files and options, fills buffers, starts the compute shaders and writes their results to files.
// Every rule of the game is in the WGSL files.
mod gpu;
use gpu::{Gpu, K};
use std::io::Write;

fn die(s: &str) -> ! { eprintln!("{s}"); std::process::exit(1) }
fn name8(s: &str) -> (i32, i32) {
    let mut b = [0u8; 8];
    for (i, c) in s.to_uppercase().bytes().take(8).enumerate() { b[i] = c; }
    (i32::from_le_bytes(b[0..4].try_into().unwrap()), i32::from_le_bytes(b[4..8].try_into().unwrap()))
}

struct Args(Vec<String>);
impl Args {
    fn pos(&self, n: &str) -> Option<usize> { self.0.iter().position(|a| a.eq_ignore_ascii_case(n)) }
    fn has(&self, n: &str) -> bool { self.pos(n).is_some() }
    fn val(&self, n: &str, k: usize) -> Option<&str> { self.pos(n).and_then(|i| self.0.get(i + 1 + k)).map(|s| s.as_str()) }
    fn int(&self, n: &str) -> Option<i32> { self.val(n, 0).and_then(|v| v.trim().parse().ok()) }
}

fn find_iwad(a: &Args) -> String {
    let names = ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"];
    let mut dirs = vec![".".to_string()];
    if let Ok(p) = std::env::current_exe() { if let Some(d) = p.parent() { dirs.push(d.display().to_string()); } }
    if let Ok(d) = std::env::var("DOOMWADDIR") { dirs.push(d); }
    if let Ok(d) = std::env::var("DOOMWADPATH") { dirs.extend(d.split(':').map(|s| s.to_string())); }
    if let Some(n) = a.val("-iwad", 0) {
        if std::path::Path::new(n).exists() { return n.to_string(); }
        for d in &dirs { let p = format!("{d}/{n}"); if std::path::Path::new(&p).exists() { return p; } }
        die(&format!("IWAD file '{n}' not found!"));
    }
    for d in &dirs { for n in names { let p = format!("{d}/{n}"); if std::path::Path::new(&p).exists() { return p; } } }
    die("Game file not found. Use -iwad <file>.")
}

fn main() {
    let a = Args(std::env::args().skip(1).collect());
    let path = find_iwad(&a);
    let mut wad = std::fs::read(&path).unwrap_or_else(|e| die(&format!("{path}: {e}")));
    if wad.len() < 12 || (&wad[0..4] != b"IWAD" && &wad[0..4] != b"PWAD") { die("Wad file doesn't have IWAD or PWAD id"); }
    let wadlen = wad.len();
    while wad.len() % 4 != 0 { wad.push(0); }
    let l = gpu::layout();
    let mut p = vec![0i32; l["P"] / 4];
    macro_rules! pv { ($n:literal) => { p[l[concat!("PV_", $n)]] }; }
    let base = std::path::Path::new(&path).file_name().unwrap().to_string_lossy().to_lowercase();
    pv!("WADNAME") = match base.as_str() { "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" | "plutonia.wad" | "tnt.wad" => 2, "doom.wad" | "doom1.wad" | "freedoom1.wad" => 1, _ => 0 };
    let dir = u32::from_le_bytes(wad[8..12].try_into().unwrap()) as usize;
    let n = u32::from_le_bytes(wad[4..8].try_into().unwrap()) as usize;
    let haslump = |x: &str| { let (p, q) = name8(x); (0..n).any(|i| { let d = dir + i * 16 + 8; let s: String = wad[d..d + 8].iter().take_while(|c| **c != 0).map(|c| *c as char).collect(); name8(&s) == (p, q) }) };
    let commercial = pv!("WADNAME") == 2 || (pv!("WADNAME") == 0 && haslump("MAP01"));

    let nodraw = a.has("-nodraw");
    let hash = a.val("-statehash", 0).map(|s| s.to_string());
    let video = a.val("-videoout", 0).map(|s| s.to_string());
    let audio = a.val("-audioout", 0).map(|s| s.to_string());
    let dumptic = a.int("-statedump");
    let frame = a.val("-framedump", 0).and_then(|t| t.parse::<i32>().ok()).zip(a.val("-framedump", 1).map(|s| s.to_string()));
    let maxtics = a.int("-maxtics").unwrap_or(i32::MAX);
    let demo = a.val("-playdemo", 0).or(a.val("-timedemo", 0)).map(|s| s.to_string());
    let mut flags = 4;
    if hash.is_some() || dumptic.is_some() { flags |= 1; }
    let drawing = !nodraw && (video.is_some() || audio.is_some() || frame.is_some() || a.has("-rawout"));
    if !drawing { flags |= 2; }
    if a.has("-nodeh") { flags |= 8; }
    if a.has("-allframes") { flags |= 32; } // for tests: pictures also outside of levels
    if let Some(d) = &demo {
        flags |= 16; pv!("START") = 2;
        let f = if d.to_lowercase().ends_with(".lmp") { d.clone() } else { format!("{d}.lmp") };
        if let Ok(mut b) = std::fs::read(&f).or_else(|_| if d.contains('/') { std::fs::read(d) } else { Err(std::io::Error::other("")) }) {
            pv!("DEMOOFF") = wad.len() as i32; pv!("DEMOLEN") = b.len() as i32;
            while b.len() % 4 != 0 { b.push(0); }
            wad.extend(b);
        } else {
            if !haslump(d) { die(&format!("recording '{d}' not found")); }
            let (x, y) = name8(d); pv!("NAME0") = x; pv!("NAME1") = y;
        }
    } else if a.has("-skill") || a.has("-episode") || a.has("-warp") || a.has("-solo-net") { pv!("START") = 1; }
    if let (Some(s), None) = (a.int("-loadgame"), &demo) {
        let f = format!("{}/doomsav{s}.dsg", a.val("-savedir", 0).unwrap_or("."));
        let mut b = std::fs::read(&f).unwrap_or_else(|e| die(&format!("{f}: {e}")));
        pv!("START") = 3; pv!("SKILL") = s; pv!("SAVESEQ") = 1 + s.max(0); pv!("SAVEOFF") = wad.len() as i32; pv!("SAVELEN") = b.len() as i32;
        while b.len() % 4 != 0 { b.push(0); }
        wad.extend(b);
    }
    let digit = |s: Option<&str>| s.and_then(|v| v.bytes().next()).map(|c| c as i32 - 48);
    if pv!("START") != 3 { pv!("SKILL") = digit(a.val("-skill", 0)).map(|v| v - 1).unwrap_or(2); }
    pv!("EPI") = digit(a.val("-episode", 0)).unwrap_or(1);
    pv!("MAP") = 1;
    if a.val("-warp", 0).is_some() {
        if commercial { pv!("MAP") = a.int("-warp").unwrap_or(0); }
        else { pv!("EPI") = digit(a.val("-warp", 0)).unwrap(); pv!("MAP") = digit(a.val("-warp", 1).filter(|v| !v.starts_with('-'))).unwrap_or(1); }
    }
    pv!("BLOCKS") = a.int("-screenblocks").unwrap_or(9).clamp(3, 11);
    pv!("DETAIL") = a.int("-detail").unwrap_or(0) & 1;
    pv!("SFXVOL") = 8;
    pv!("TURBO") = if let Some(i) = a.pos("-turbo") { a.0.get(i + 1).map(|v| v.parse::<i32>().unwrap_or(0)).unwrap_or(200).clamp(10, 400) } else { 100 };
    pv!("TIMELIMIT") = if a.has("-avg") { 20 } else { a.int("-timer").unwrap_or(0) };
    let mut gf = 0;
    for (i, o) in ["-nomonsters", "-respawn", "-fast", "-deathmatch", "-altdeath", "-solo-net", "-nocheats"].iter().enumerate() { if a.has(o) { gf |= 1 << i; } }
    pv!("GAMEFLAGS") = gf;
    pv!("EXITAT") = a.int("-exitlevel").unwrap_or(0);
    pv!("DUMPTIC") = dumptic.unwrap_or(-1);
    pv!("AUDIO") = audio.is_some() as i32;
    pv!("FLAGS") = flags;
    pv!("STEPS") = 20_000_000; pv!("WADLEN") = wadlen as i32; pv!("FRAMEBYTES") = drawing as i32;

    let per = if a.has("-track") { 1 } else if drawing { 32 } else { 200 };
    pv!("OUTCAP") = per.max(200);
    let t0 = std::time::Instant::now();
    let mut g = Gpu::new(&wad, a.has("-verbose"), drawing, !a.has("-unchecked"));
    g.params(&p);
    g.run(&[K::Init, K::Init, K::Init, K::Texcols]);
    if a.has("-verbose") { g.read(0, 1); eprintln!("start {:?}", t0.elapsed()); let w = g.state(0, 8); eprintln!("state {w:?}"); }
    let mut hf = hash.as_ref().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap_or_else(|e| die(&format!("{f}: {e}")))));
    let mut vf = video.as_ref().map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap_or_else(|e| die(&format!("{f}: {e}")))));
    let mut raw = a.val("-rawout", 0).map(|f| std::fs::File::create(f).unwrap()); // color numbers only, for looking at pictures while testing
    let mut wf = audio.as_ref().map(|f| hound::WavWriter::create(f, hound::WavSpec { channels: 2, sample_rate: 11025, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).unwrap_or_else(|e| die(&format!("{f}: {e}"))));
    let (hdr, ohdr) = (64usize, l["OHDR"]);
    let mut done = 0i32; let mut seq = 0;
    let steps = a.int("-steps"); if let Some(s) = steps { pv!("STEPS") = s; }
    let round = if drawing { vec![K::Game, K::Save, K::Load, K::Texcomp, K::Unsave, K::Play, K::Game, K::Snd, K::Game, K::Hash, K::Game, K::Snd, K::Mix, K::Front, K::Cols, K::Rows, K::Mask, K::Fuzz, K::Mask, K::Ui, K::Uicols, K::Finish, K::Drawend] } else { vec![K::Game, K::Save, K::Load, K::Unsave, K::Play, K::Game, K::Hash] };
    let t1 = std::time::Instant::now();
    loop {
        let n = per.min(maxtics - done); if n <= 0 { break; }
        seq += 1; pv!("SEQ") = seq; pv!("TICS") = n; g.params(&p);
        let mut quit = false;
        let mut kept = 0usize; let mut kept_frames = 0usize;
        loop {
            let mut left = true;
            if a.has("-trace") { for k in &round { g.run(&[*k]); let w = g.state(0, 8); if a.has("-sq") { let q = g.state(l["G_sqn"] / 4, 1)[0]; if q > 0 { let z: Vec<i32> = g.state(l["G_sq"] / 4, 8 * q as usize).iter().map(|v| *v as i32).collect(); eprintln!("{z:?}"); } } eprintln!("{k:?} pc {} sp {} rv {} err {} {} rnd {}", w[0], w[1] as i32, w[2] as i32, w[3], w[4], w[6]); if w[3] != 0 { break; } } }
            else { left = g.batch(&round, n as usize + 8); }
            let o = g.read(0, hdr);
            if o[2] != 0 { if let Some(f) = hf.as_mut() { f.flush().ok(); } die(&format!("fatal error {} ({}) at game tic {}, label {}", o[2], o[3] as i32, o[4], o[7])); }
            let _ = left;
            let cnt = o[0] as usize;
            if let Some(f) = hf.as_mut() {
                if cnt > kept {
                    let r = g.read(ohdr + kept * 12, (cnt - kept) * 12);
                    for c in r.chunks(12) { writeln!(f, "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} ALL={:08x}", c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], c[9], c[10]).unwrap(); }
                    kept = cnt;
                }
            }
            let shown = o[9] as usize;
            if drawing && shown > kept_frames && o[6] as i32 == seq {
                for k in kept_frames..shown {
                    let rec = g.read(l["OFR"] + k * l["FREC"], l["FREC"]); let idx: &[u8] = &bytemuck::cast_slice(&rec[1..16001])[..64000];
                    let col = |c: u8| { let v = rec[16001 + c as usize]; [v as u8, (v >> 8) as u8, (v >> 16) as u8] };
                    if let Some(f) = raw.as_mut() { f.write_all(idx).ok(); }
                    if let Some(f) = vf.as_mut() { let mut b = Vec::with_capacity(192000); for c in idx { b.extend_from_slice(&col(*c)); } f.write_all(&b).unwrap_or_else(|e| die(&e.to_string())); }
                    if let Some((t, name)) = &frame { if rec[0] as i32 == *t { let mut b = idx.to_vec(); for c in 0..=255u8 { b.extend_from_slice(&col(c)); } std::fs::write(name, b).unwrap_or_else(|e| die(&format!("{name}: {e}"))); } }
                    if let Some(f) = wf.as_mut() { for v in &rec[16257..16572] { for s in [*v as u16 as i16, (*v >> 16) as u16 as i16] { f.write_sample(s).unwrap_or_else(|e| die(&e.to_string())); } } }
                }
                kept_frames = shown;
            }
            if o[40] != 0 { if let Some(d) = dumptic { dump(&mut g, &l, &o, d, hash.as_deref().unwrap_or("state")); pv!("DUMPTIC") = -1; } }
            if o[12] as i32 != pv!("SAVEACK") {
                let f = format!("{}/doomsav{}.dsg", a.val("-savedir", 0).unwrap_or("."), o[14]);
                let b = g.read(l["SAVEAT"], (o[13] as usize).div_ceil(4));
                std::fs::write(&f, &bytemuck::cast_slice::<u32, u8>(&b)[..o[13] as usize]).unwrap_or_else(|e| die(&format!("{f}: {e}")));
                pv!("SAVEACK") = o[12] as i32; g.params(&p);
            }
            if o[1] != 0 { quit = true; break; }
            if o[6] as i32 == seq && o[5] as i32 <= 0 { break; }
        }
        if let Some(t) = a.int("-track") { // for finding mistakes: where the players are
            if done % t == 0 {
                let w: Vec<i32> = g.state(l["G_pl"] / 4, l["PL_kills"] / 4 + 24).iter().map(|v| *v as i32).collect(); let f = |n: &str| w[l[&format!("PL_{n}")] / 4];
                let m: Vec<i32> = g.state(l["G_mo"] / 4 + 40 * f("mo") as usize, 20).iter().map(|v| *v as i32).collect();
                println!("{done} pos {} {} {} an {} health {} armor {} kills {} items {} sec {} ready {} ammo {} {} {} {} cmd {} {} {} {} dmg {} bonus {} att {}", m[0] >> 16, m[1] >> 16, m[2] >> 16, (m[3] as u32 >> 16) as f32 * 360. / 65536., f("health"), f("armorpts"), f("kills"), f("items"), f("secrets"), f("ready"),
                    f("ammo"), w[l["PL_ammo"] / 4 + 1], w[l["PL_ammo"] / 4 + 2], w[l["PL_ammo"] / 4 + 3], f("fwd"), f("side"), f("turn"), f("buttons"), f("damagecount"), f("bonuscount"), f("attacker"));
            }
        }
        done += n;
        if quit { break; }
    }
    if let Some(f) = hf.as_mut() { f.flush().unwrap(); }
    if let Some(f) = vf.as_mut() { f.flush().unwrap(); }
    if let Some(f) = wf.take() { f.finalize().unwrap(); }
    if a.has("-timedemo") { let o = g.read(0, hdr); println!("timed {} gametics in {} realtics", o[4], (t1.elapsed().as_secs_f64() * 35.0) as u64); }
    if a.has("-verbose") { let o = g.read(0, hdr); let s = t1.elapsed().as_secs_f64(); eprintln!("{} tics in {s:.2} s, {:.0} tics/s", o[4], o[4] as f64 / s); }
}

// the words of the state check with their names
fn dump(g: &mut Gpu, l: &std::collections::HashMap<String, usize>, o: &[u32], tic: i32, file: &str) {
    let at = l["OHDR"] + 65536;
    let pos: Vec<usize> = (0..8).map(|i| o[32 + i] as usize).collect();
    let w: Vec<i32> = g.read(at, pos[7]).iter().map(|v| *v as i32).collect();
    let arr = |v: &[i32]| format!("[{}]", v.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","));
    let rows = |v: &[i32], n: usize| format!("[\n  {}]", v.chunks(n).map(|c| arr(c)).collect::<Vec<_>>().join(",\n  "));
    let sec = |i: usize| &w[pos[i]..pos[i + 1]];
    let (nl, ns) = (o[42] as usize, o[43] as usize);
    let names_m = "type,x,y,z,angle,momx,momy,momz,floor,ceiling,radius,height,health,state,duration,sprite,picture,flags,direction,steps,reaction,loyalty,nextplayer,target,target2,player";
    let names_p = "life,body,x,y,z,angle,momx,momy,momz,eye,eyeabove,eyechange,bob,health,armor,armorclass,weapon,nextweapon,ammo*4,maxammo*4,weapons*9,keys*6,powers*6,backpack,kills,items,secrets,red,pickup,extralight,lighttable,refire,firehold,usehold,cheats,attacker,weapon picture*4,flash picture*4";
    let mut pl = vec![]; let v = sec(1); let mut i = 0;
    while i < v.len() { let n = if v[i] != 0 { 72 } else { 1 }; pl.push(arr(&v[i..(i + n).min(v.len())])); i += n; }
    let mut mv = vec![]; let v = sec(5); let mut i = 0;
    while i + 1 < v.len() { let n = 1 + match v[i] { 1 => 7, 2 => 8, 3 => 9, 4 => 11, 5 | 6 => 6, _ => 4 }; mv.push(arr(&v[i..(i + n).min(v.len())])); i += n; }
    let s = format!("{{\"tic\":{tic},\n\"R\":{},\n\"player fields\":\"in game,{names_p}\",\n\"P\":[\n  {}],\n\"object fields\":\"{names_m}\",\n\"M\":{},\n\"sector fields\":\"floor,ceiling,light,special,tag,floorflat,ceilingflat,mover,noise,heard\",\n\"S\":{},\n\"lines\":{},\n\"sides\":{},\n\"T\":[{}],\n\"touched lines\":{}}}\n",
        arr(sec(0)), pl.join(",\n  "), rows(&sec(2)[1..], 26), rows(sec(3), 10), rows(&sec(4)[..nl * 2], 2), rows(&sec(4)[nl * 2..nl * 2 + ns * 5], 5), mv.join(",\n  "), v[v.len() - 1]);
    std::fs::write(format!("{file}.{tic}.json"), s).unwrap_or_else(|e| die(&e.to_string()));
}
