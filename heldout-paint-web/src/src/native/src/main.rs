// The native host. It reads files and options, fills buffers, sends work to the GPU, and writes down what comes back.
// Every rule of the game is in ../../wgsl.
mod gpu;
#[allow(dead_code)]
mod layout { include!("../../gen/layout.rs"); }
use layout::*;
use std::io::Write;

fn fail(s: &str) -> ! { eprintln!("{s}"); std::process::exit(1) }
struct Args(Vec<String>);
impl Args {
    fn at(&self, n: &str) -> Option<usize> { self.0.iter().position(|a| a.eq_ignore_ascii_case(n)) }
    fn has(&self, n: &str) -> bool { self.at(n).is_some() }
    fn val(&self, n: &str, k: usize) -> Option<&str> { self.at(n).and_then(|i| self.0.get(i + 1 + k)).map(|s| s.as_str()) }
    fn num(&self, n: &str) -> Option<i32> { self.val(n, 0).and_then(|s| s.parse().ok()) }
}
const FATALS: [(i32, &str); 12] = [(1, "this file has no MAP01 and no E1M1"), (2, "the map is not in the game file"), (3, "a line without a front side"), (4, "too many objects"), (5, "endless chain of states"), (6, "too many neighbors of a sector"),
    (10, "a monster without a target wants to walk"), (11, "unknown item"), (12, "unknown sector special"), (20, "the recording isn't of version 109"), (21, "unknown thing in the map"), (23, "a player has no start in this map")];

fn main() {
    let a = Args(std::env::args().skip(1).collect());
    let Some(iwad) = a.val("-iwad", 0) else { fail("usage: doom-rs -iwad <file> [-playdemo <lump or file>] [-view 0..3] [-nodraw] [-statehash <file>] [-statedump <tic>] [-maxtics <n>]\n  [-framedump <tic> <file>] [-videoout <file>] [-audioout <file.wav>] [-screenblocks <3..11>] [-detail <0|1>] [-warp <map>] [-skill <n>]") };
    let mut wad = std::fs::read(iwad).unwrap_or_else(|e| fail(&format!("{iwad}: {e}")));
    if wad.len() < 12 || &wad[1..4] != b"WAD" { fail(&format!("{iwad}: not a WAD file")); }
    while wad.len() % 4 != 0 { wad.push(0); }
    // the recording: a file, or a lump of the game file
    let mut set: Vec<(usize, i32)> = vec![(G_FUEL, 400000), (G_VIEW, a.num("-view").unwrap_or(1).clamp(0, 3)), (G_BLOCKS, a.num("-screenblocks").unwrap_or(9).clamp(3, 11)), (G_DETAIL, a.num("-detail").unwrap_or(0).clamp(0, 1))];
    let demo = a.val("-playdemo", 0).or(a.val("-timedemo", 0));
    if let Some(name) = demo {
        let file = std::fs::read(name).or_else(|_| std::fs::read(format!("{name}.lmp")));
        let (pos, len) = match file {
            Ok(f) => { let p = wad.len(); let n = f.len(); wad.extend(f); while wad.len() % 4 != 0 { wad.push(0x80); } (p, n) }
            Err(_) => find_lump(&wad, name).unwrap_or_else(|| fail(&format!("{name}: no such file or lump"))),
        };
        if len < 13 { fail(&format!("{name}: too short for a recording")); }
        set.extend([(G_DEMOPOS, pos as i32), (G_DE, (pos + len) as i32), (G_DEMOONCE, 1), (G_ACTION, 5)]);
    } else {
        let d2 = find_lump(&wad, "MAP01").is_some();
        let digit = |s: &str| s.chars().next().and_then(|c| c.to_digit(10)).unwrap_or(1) as i32;
        let (mut e, mut m) = (a.val("-episode", 0).map(digit).unwrap_or(1), 1);
        if let Some(w) = a.val("-warp", 0) { if d2 { m = w.parse().unwrap_or(1); } else { e = digit(w); m = a.val("-warp", 1).filter(|s| !s.starts_with('-')).map(digit).unwrap_or(1); } }
        let sk = a.val("-skill", 0).map(|s| digit(s) - 1).unwrap_or(2);
        set.extend([(G_NSKILL, sk), (G_NEPI, e), (G_NMAP, m), (G_KEEPOPT, 1), (G_ACTION, 2)]);
    }
    for (o, k) in [("-nomonsters", G_NOMON), ("-respawn", G_RESPOPT), ("-fast", G_FAST), ("-nodeh", G_NODEH), ("-solo-net", G_SOLONET), ("-nodraw", G_NODRAW), ("-automap", G_AMAP0)] { if a.has(o) { set.push((k, 1)); } }
    if let Some(b) = a.num("-bot") { set.push((G_BOT, b)); set.push((U_REC, 1)); }
    let hashfile = a.val("-statehash", 0);
    set.push((G_HASHON, 1));
    let max = a.num("-maxtics").unwrap_or(i32::MAX);
    let dump = a.num("-statedump");
    // pictures and sound: -framedump (may be given several times), -videoout, -audioout
    let mut frames: Vec<(i32, String)> = a.0.iter().enumerate().filter(|(_, s)| s.eq_ignore_ascii_case("-framedump")).filter_map(|(i, _)| Some((a.0.get(i + 1)?.parse().ok()?, a.0.get(i + 2)?.clone()))).collect();
    let create = |f: &str| std::io::BufWriter::with_capacity(1 << 20, std::fs::File::create(f).unwrap_or_else(|e| fail(&format!("{f}: {e}"))));
    let mut video = a.val("-videoout", 0).map(create);
    let mut wav = a.val("-audioout", 0).map(|f| { let mut w = create(f); w.write_all(&[0u8; 44]).unwrap(); (f.to_string(), w, 0u32) });
    let pictures = !a.has("-nodraw") && (!frames.is_empty() || video.is_some() || wav.is_some());
    set.push((G_DRAWMODE, 1)); if !pictures { set.push((G_NODRAW, 1)); }
    let mut gp = gpu::Gpu::new(&wad, pictures);
    let t0 = std::time::Instant::now();
    for (k, v) in &set { gp.poke(*k, *v); }
    gp.poke(G_SP, 2048);
    let mut out = hashfile.map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap_or_else(|e| fail(&format!("{f}: {e}")))));
    let mut trace = a.val("-trace", 0).map(|f| std::io::BufWriter::new(std::fs::File::create(f).unwrap()));
    let first = match dump { Some(d) => max.min(d.saturating_add(1)), None => max };
    let allp = a.has("-allpictures"); // own option: also intermissions, texts and titles
    let mut todo = first; let mut shown = 0i32;
    let (mut seen, mut dumped, mut rec) = (0i32, dump.is_none(), Vec::<u8>::new());
    let (mut idle, mut lines) = (0, 0);
    let mut idle_now = true;
    loop {
        // with pictures only as many tics at a time as there are places for pictures
        let part = if pictures { todo.min(gpu::SLOTS as i32 - 1) } else { todo };
        if part > 0 && idle_now { gp.poke(G_RUN, part); todo -= part; }
        gp.rounds(if pictures { 20 } else { 48 });
        let s = gp.read_state();
        if pictures && s.g[U_SLOTN] > shown {
            let v = gp.read_pictures();
            for k in shown + 1..=s.g[U_SLOTN] {
                let p = &v[(k as usize % gpu::SLOTS) * PSLOT..][..PSLOT]; if p[64572] != 1 && !allp { continue; }
                let n = (p[64573] * p[64574]) as usize; let ix: &[u8] = &bytemuck::cast_slice(&p[..64000])[..n];
                for f in frames.iter().filter(|f| f.0 == p[64571]) { let mut d = ix.to_vec(); for c in &p[64000..64256] { d.extend_from_slice(&c.to_le_bytes()[..3]); } std::fs::write(&f.1, d).unwrap_or_else(|e| fail(&format!("{}: {e}", f.1))); }
                if let Some(o) = &mut video { let mut d = Vec::with_capacity(n * 3); for &i in ix { d.extend_from_slice(&p[64000 + i as usize].to_le_bytes()[..3]); } o.write_all(&d).unwrap(); }
                if let Some((_, o, c)) = &mut wav { o.write_all(bytemuck::cast_slice(&p[64256..64571])).unwrap(); *c += 315 * 4; }
            }
            shown = s.g[U_SLOTN];
            if video.is_none() && wav.is_none() && hashfile.is_none() { frames.retain(|f| f.0 >= s.g[G_GAMECLOCK]); if frames.is_empty() { break; } }
        }
        let n = s.g[G_RINGN];
        if n - seen > RINGN as i32 { fail("the list of check lines has overflowed"); }
        for i in seen..n {
            let r = &s.ring[(i as usize % RINGN) * 16..][..16];
            rec.extend_from_slice(&r[12].to_le_bytes()); if r[1] == 0 { continue; } lines += 1;
            if let Some(o) = &mut out { writeln!(o, "{} E{}M{} {} R={:02x} P={:08x} M={:08x} S={:08x} L={:08x} T={:08x} K={:08x} ALL={:08x}", r[0], r[1], r[2], r[3], r[4], r[5], r[6], r[7], r[8], r[9], r[10], r[11]).unwrap(); }
            if let Some(o) = &mut trace { writeln!(o, "{} x {} y {} health {} covered {} kills {} weapon {} dive {} storm {} paint {}", r[0], r[13] >> 16, (r[13] << 16) >> 16, r[14] & 255, (r[14] >> 8) & 255, r[14] >> 16, r[15] & 15, (r[15] >> 4) & 1, (r[15] >> 8) & 255, r[15] >> 16).unwrap(); }
        }
        idle = if n == seen { idle + 1 } else { 0 };
        seen = n;
        if s.g[G_FATAL] != 0 {
            if let Some(o) = &mut out { o.flush().unwrap(); }
            let c = s.g[G_FATAL]; let t = FATALS.iter().find(|x| x.0 == c).map(|x| x.1).unwrap_or("internal limit");
            fail(&format!("fatal error {c}: {t} (game clock {})", s.g[G_GAMECLOCK]));
        }
        if s.g[G_QUIT] != 0 { break; }
        idle_now = s.g[G_RUN] == 0 && s.g[G_SP] <= 2048 && s.g[G_TICDONE] == 0 && s.g[G_INIT] == 4;
        if idle_now && todo == 0 {
            if !dumped {
                dumped = true;
                let f = format!("{}.{}.json", hashfile.unwrap_or("state"), dump.unwrap());
                std::fs::write(&f, dump_json(&gp.read_all())).unwrap_or_else(|e| fail(&format!("{f}: {e}")));
                todo = max - first; if todo > 0 { continue; }
            }
            break;
        }
        if idle > 4000 { fail(&format!("the game stands still: {:?}", &s.g[G_SP])); }
    }
    if let Some(o) = &mut out { o.flush().unwrap(); }
    if let Some(o) = &mut video { o.flush().unwrap(); }
    if let Some((f, mut o, n)) = wav { o.flush().unwrap(); drop(o);
        let mut h = Vec::new(); h.extend(b"RIFF"); h.extend((n + 36).to_le_bytes()); h.extend(b"WAVEfmt "); for x in [16u32, 1 | 2 << 16, 11025, 44100, 4 | 16 << 16] { h.extend(x.to_le_bytes()); } h.extend(b"data"); h.extend(n.to_le_bytes());
        let mut w = std::fs::OpenOptions::new().write(true).open(&f).unwrap(); w.write_all(&h).unwrap(); }
    if let Some(f) = a.val("-record", 0) {
        let sk = set.iter().find(|x| x.0 == G_NSKILL).map(|x| x.1).unwrap_or(2); let e = set.iter().find(|x| x.0 == G_NEPI).map(|x| x.1).unwrap_or(1); let m = set.iter().find(|x| x.0 == G_NMAP).map(|x| x.1).unwrap_or(1);
        let mut d = vec![109, sk as u8, e as u8, m as u8, 0, a.has("-respawn") as u8, a.has("-fast") as u8, a.has("-nomonsters") as u8, 0, 1, 0, 0, 0];
        d.extend(rec); d.push(0x80);
        std::fs::write(format!("{f}.lmp"), d).unwrap();
    }
    if a.has("-timedemo") || a.has("-timing") { eprintln!("timed {lines} gametics in {:.2} s ({:.0} per second)", t0.elapsed().as_secs_f32(), seen as f32 / t0.elapsed().as_secs_f32()); }
}
fn find_lump(w: &[u8], name: &str) -> Option<(usize, usize)> {
    let i = |p: usize| u32::from_le_bytes(w[p..p + 4].try_into().unwrap()) as usize;
    let mut n = name.to_ascii_uppercase().into_bytes(); n.resize(8, 0);
    (0..i(4)).rev().map(|k| i(8) + k * 16).find(|&p| w[p + 8..p + 16].to_ascii_uppercase() == n).map(|p| (i(p), i(p + 4)))
}
// -statedump: the values of chapter 14, taken out of the state buffer
fn dump_json(g: &[i32]) -> String {
    let mut s = String::new(); let at = |k: usize| g[k] as usize;
    let (secs, lines, sides) = (at(G_SECS), at(G_LINES), at(G_SIDES));
    let num = |p: i32| if p == 0 || g[p as usize] != 9 { -1 } else { g[p as usize + M_NUM] };
    let list = |v: &[i32]| format!("{v:?}");
    s += &format!("{{\"R\":{},\n\"P\":[", g[G_RND]);
    for i in 0..4 { let p = PL + i * PLS; let mo = g[p + P_MO]; let m = mo as usize;
        if i > 0 { s += ",\n"; } if g[p] == 0 { s += "null"; continue; }
        s += &format!("{{\"life\":{},\"body\":{},\"pos\":{},\"eye\":{},\"health,armor,class\":{},\"weapon,next\":{},\"ammo\":{},\"owned\":{},\"keys\":{},\"powers\":{},\"pack\":{},\"kills,items,secrets\":{},\"flashes,light\":{},\"refire,fire,use,cheats\":{},\"attacker\":{},\"pictures\":{},\"paint\":{}}}",
            g[p + P_LIFE], num(mo), list(&g[m + M_X..m + M_X + 7]), list(&g[p + P_VIEWZ..p + P_VIEWZ + 4]), list(&g[p + P_HEALTH..p + P_HEALTH + 3]), list(&g[p + P_READY..p + P_READY + 2]), list(&g[p + P_AMMO..p + P_AMMO + 8]), list(&g[p + P_OWN..p + P_OWN + 9]), list(&g[p + P_KEYS..p + P_KEYS + 6]), list(&g[p + P_POW..p + P_POW + 6]), g[p + P_PACK], list(&g[p + P_KILLS..p + P_KILLS + 3]), list(&g[p + P_RED..p + P_RED + 4]),
            list(&g[p + P_REFIRE..p + P_REFIRE + 4]), num(g[p + P_ATTACKER]), list(&g[p + P_PS..p + P_PS + 8]), list(&[g[p + P_METER], g[p + P_POINTS], g[p + P_DIVE], g[p + P_PROT], g[p + P_COVERED], g[p + P_GIVEUP], g[p + P_HOLD]])); }
    s += "],\n\"M\":["; let mut t = at(G_HEAD); let mut c = "";
    while t != 0 { if g[t] == 9 { let mut v = vec![g[t + M_TYPE]]; v.extend_from_slice(&g[t + M_X..t + M_X + 17]); v.extend([g[t + M_DIR], g[t + M_COUNT], g[t + M_REACT], g[t + M_THRESH], g[t + M_LOOK], num(g[t + M_TARGET]), num(g[t + M_TRACER]), g[t + M_PLAYER] - 1]); s += c; s += &list(&v); c = ",\n"; } t = at(t + M_TNEXT); }
    s += "],\n\"S\":["; for i in 0..at(G_NUMSEC) { let q = secs + i * CS; let mut v = g[q..q + 7].to_vec(); v.extend([(g[q + C_DATA] != 0) as i32, g[q + C_NOISE], num(g[q + C_SNDTGT])]); if i > 0 { s += ",\n"; } s += &list(&v); }
    s += "],\n\"L\":["; for i in 0..at(G_NUMLINES) { let q = lines + i * LS; if i > 0 { s += ","; } s += &list(&[g[q + L_SPECIAL], g[q + L_FLAGS] & !256]); }
    s += "],\n\"sides\":["; for i in 0..at(G_NUMSIDES) { let q = sides + i * DS; if i > 0 { s += ","; } s += &list(&g[q..q + 5]); }
    s += "],\n\"T\":["; t = at(G_HEAD); c = "";
    while t != 0 { let k = g[t]; if k != 0 && k != 9 { let (n, sc) = match k { 1 => (7, 1), 2 => (8, 2), 3 => (9, 1), 4 => (11, 0), 7 | 8 => (4, 0), _ => (6, 0) }; let mut v = vec![k]; for i in 0..n { let x = g[t + 3 + i]; v.push(if i == sc { (x - secs as i32) / CS as i32 } else { x }); } s += c; s += &list(&v); c = ",\n"; } t = at(t + M_TNEXT); }
    s += &format!("],\n\"touched\":{},\n\"K\":{{\"squares\":{},\"countdown\":{}}}}}\n", g[G_NSPEC], list(&[g[G_NIN], g[G_NY], g[G_NT]]), g[G_COUNTDOWN]);
    s
}
