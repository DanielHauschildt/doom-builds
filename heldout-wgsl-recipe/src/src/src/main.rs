// doom-wgpu host: reads the command line and files, uploads bytes to GPU buffers, dispatches the
// WGSL compute shaders that contain the whole engine, and presents their output (picture, sound,
// text, files). No game, render or random-number logic lives here.
use std::io::Write;
use std::time::Instant;

const TABLES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/tables.bin"));
const SIM_WGSL: &str = include_str!(concat!(env!("OUT_DIR"), "/sim.wgsl"));
const REN_WGSL: &str = include_str!(concat!(env!("OUT_DIR"), "/render.wgsl"));

// io buffer word offsets (must match IoBuf in common.wgsl)
const IO_NOW: usize = 0;
const IO_NEV: usize = 1;
const IO_RT: usize = 2;
const IO_FLAGS: usize = 3;
const IO_ARGS: usize = 4;
const IO_EVENTS: usize = 64;
const IO_QUIT: usize = 2112;
const IO_DRAW: usize = 2113;
const IO_NTEXT: usize = 2114;
const IO_NERR: usize = 2115;
const IO_FREQ: usize = 2116;
const IO_FLEN: usize = 2117;
const IO_FNAMELEN: usize = 2118;
const IO_FREQARG: usize = 2119;
const IO_AUDN: usize = 2120;
const IO_TICS: usize = 2124;
const IO_TEXT: usize = 2128;
const IO_ERR: usize = 10320;
const IO_FNAME: usize = 12368;
const IO_DBG: usize = 12432;
const IO_AUDIO: usize = 12496;
const IO_FILEBUF: usize = 20688;
const IO_WORDS: usize = IO_FILEBUF + 262144;
const IO_OUT_START: usize = IO_QUIT;
const IO_OUT_LEN: usize = IO_FILEBUF - IO_QUIT; // filebuf read only on request

// args indices (must match the init code in WGSL, file game.wgsl)
mod a {
    pub const SKILL: usize = 0; pub const SKILL_GIVEN: usize = 1; pub const EPISODE: usize = 2; pub const EPISODE_GIVEN: usize = 3;
    pub const WARP_E: usize = 4; pub const WARP_M: usize = 5; pub const WARP_GIVEN: usize = 6; pub const NOMONSTERS: usize = 7;
    pub const RESPAWN: usize = 8; pub const FAST: usize = 9; pub const DEATHMATCH: usize = 10; pub const TIMER: usize = 11;
    pub const TURBO: usize = 12; pub const RECORD: usize = 13; pub const PLAYDEMO: usize = 14; pub const DEMOLUMP: usize = 15;
    pub const LOADGAME: usize = 16; pub const SOLONET: usize = 17; pub const DUP: usize = 18; pub const NODEH: usize = 19;
    pub const DEVPARM: usize = 20; pub const NODRAW: usize = 21; pub const MAXDEMO: usize = 22; pub const IWADKIND: usize = 23;
    pub const GAMEVERSION: usize = 24; pub const PACK: usize = 25; pub const NOCHEATS: usize = 26; pub const NETDEMO: usize = 27;
    pub const SHORTTICS: usize = 28; pub const NUMLUMPS: usize = 29; pub const IWADLUMPS: usize = 30; pub const FILES_ADDED: usize = 31;
    pub const STATEHASH: usize = 32; pub const D_REC_OFF: usize = 33; pub const AVG: usize = 34;
}

struct Args { v: Vec<String> }
impl Args {
    fn idx(&self, name: &str) -> Option<usize> { self.v.iter().position(|s| s.eq_ignore_ascii_case(name)) }
    fn has(&self, name: &str) -> bool { self.idx(name).is_some() }
    fn val(&self, name: &str) -> Option<String> { let i = self.idx(name)?; self.v.get(i + 1).cloned() }
}

fn wait_gpu(dev: &wgpu::Device) { loop { match dev.poll(wgpu::PollType::Wait) { Ok(_) => break, Err(wgpu::PollError::Timeout) => continue, Err(e) => panic!("{:?}", e) } } }
// debugging aid: an uncompressed PNG of the RGBA frame
fn write_png(path: &str, rgba: &[u8], w: usize, h: usize) {
    fn crc(d: &[u8]) -> u32 { let mut c = 0xffffffffu32; for &b in d { c ^= b as u32; for _ in 0..8 { c = if c & 1 != 0 { 0xedb88320 ^ (c >> 1) } else { c >> 1 }; } } !c }
    fn chunk(o: &mut Vec<u8>, t: &[u8], d: &[u8]) { o.extend((d.len() as u32).to_be_bytes()); let mut c = t.to_vec(); c.extend(d); o.extend(&c); o.extend(crc(&c).to_be_bytes()); }
    let mut raw = Vec::new(); for y in 0..h { raw.push(0u8); for x in 0..w { raw.extend(&rgba[(y * w + x) * 4..(y * w + x) * 4 + 3]); } }
    let mut z = vec![0x78u8, 0x01]; let (mut a, mut b) = (1u32, 0u32);
    for &v in &raw { a = (a + v as u32) % 65521; b = (b + a) % 65521; }
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() { z.push((i + 1 == chunks.len()) as u8); z.extend((c.len() as u16).to_le_bytes()); z.extend((!(c.len() as u16)).to_le_bytes()); z.extend(*c); }
    z.extend(((b << 16) | a).to_be_bytes());
    let mut o = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut ih = Vec::new(); ih.extend((w as u32).to_be_bytes()); ih.extend((h as u32).to_be_bytes()); ih.extend([8, 2, 0, 0, 0]);
    chunk(&mut o, b"IHDR", &ih); chunk(&mut o, b"IDAT", &z); chunk(&mut o, b"IEND", &[]);
    std::fs::write(path, o).ok();
}
fn fatal(msg: &str) -> ! { eprintln!("{}", msg); std::process::exit(1); }

fn expand_response(args: Vec<String>) -> Vec<String> {
    let mut out = vec![]; let mut i = 0;
    let mut v = args;
    while i < v.len() {
        let w = v[i].clone();
        let file = if let Some(f) = w.strip_prefix('@') { Some(f.to_string()) } else if w.eq_ignore_ascii_case("-response") && i + 1 < v.len() { i += 1; Some(v[i].clone()) } else { None };
        if let Some(f) = file {
            let text = std::fs::read(&f).unwrap_or_else(|_| fatal(&format!("No such response file: {}", f)));
            let text = String::from_utf8_lossy(&text).to_string();
            let mut words = vec![]; let mut cur = String::new(); let mut inq = false; let mut any = false;
            for ch in text.chars() {
                if inq { if ch == '"' { inq = false; } else { cur.push(ch); } continue; }
                if ch == '"' { inq = true; any = true; continue; }
                if ch.is_whitespace() { if any || !cur.is_empty() { words.push(std::mem::take(&mut cur)); any = false; } } else { cur.push(ch); }
            }
            if inq { fatal("Quotes unclosed in response file"); }
            if any || !cur.is_empty() { words.push(cur); }
            let rest: Vec<String> = v[i + 1..].to_vec();
            v.truncate(i); v.extend(words); v.extend(rest);
            if v.len() >= 100 { fatal("Too many arguments in response file"); }
            continue;
        }
        out.push(w); i += 1;
    }
    out
}

struct Wad { bytes: Vec<u8>, dir: Vec<[u32; 4]> }
impl Wad {
    fn add_file(&mut self, path: &str) -> bool {
        let data = match std::fs::read(path) { Ok(d) => d, Err(_) => { println!(" couldn't open {}", path); return false; } };
        let base = self.bytes.len() as u32;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let fname = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let stem: String = fname.split('.').next().unwrap().to_ascii_uppercase();
            let mut n = [0u8; 8]; for (i, b) in stem.bytes().take(8).enumerate() { n[i] = b; }
            self.dir.push([base, data.len() as u32, u32::from_le_bytes([n[0], n[1], n[2], n[3]]), u32::from_le_bytes([n[4], n[5], n[6], n[7]])]);
        } else {
            if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") { fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path)); }
            let n = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
            let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
            if &data[0..4] == b"PWAD" && n > 4046 { fatal("Too many lumps in PWAD"); }
            for i in 0..n {
                let e = &data[off + 16 * i..off + 16 * i + 16];
                let fp = u32::from_le_bytes(e[0..4].try_into().unwrap()); let sz = u32::from_le_bytes(e[4..8].try_into().unwrap());
                let sz = if (fp as usize + sz as usize) > data.len() { 0xFFFF_FFFF } else { sz }; // past end: fatal when used
                self.dir.push([base + fp, sz, u32::from_le_bytes(e[8..12].try_into().unwrap()), u32::from_le_bytes(e[12..16].try_into().unwrap())]);
            }
        }
        self.bytes.extend_from_slice(&data);
        while self.bytes.len() % 4 != 0 { self.bytes.push(0); }
        true
    }
}

fn find_iwad(name: Option<String>) -> String {
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() { if let Some(p) = exe.parent() { dirs.push(p.to_string_lossy().into()); } }
    if let Ok(d) = std::env::var("DOOMWADDIR") { dirs.push(d); }
    if let Ok(d) = std::env::var("DOOMWADPATH") { for p in d.split(':') { dirs.push(p.into()); } }
    for d in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom"] { dirs.push(d.into()); }
    if let Some(n) = name {
        if std::path::Path::new(&n).is_file() { return n; }
        for d in &dirs { let p = format!("{}/{}", d, n); if std::path::Path::new(&p).is_file() { return p; } }
        fatal(&format!("IWAD file '{}' not found!", n));
    }
    for d in &dirs { for n in ["doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad", "freedm.wad"] {
        let p = format!("{}/{}", d, n); if std::path::Path::new(&p).is_file() { return p; } } }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

fn sdl_key(k: sdl2::keyboard::Keycode) -> i32 {
    use sdl2::keyboard::Keycode as K;
    match k {
        K::Right => 0xae, K::Left => 0xac, K::Up => 0xad, K::Down => 0xaf, K::Escape => 27, K::Return | K::KpEnter => 13, K::Tab => 9,
        K::F1 => 0x80 + 0x3b, K::F2 => 0x80 + 0x3c, K::F3 => 0x80 + 0x3d, K::F4 => 0x80 + 0x3e, K::F5 => 0x80 + 0x3f, K::F6 => 0x80 + 0x40,
        K::F7 => 0x80 + 0x41, K::F8 => 0x80 + 0x42, K::F9 => 0x80 + 0x43, K::F10 => 0x80 + 0x44, K::F11 => 0x80 + 0x57, K::F12 => 0x80 + 0x58,
        K::Backspace => 127, K::Pause => 0xff, K::Equals | K::KpPlus => 0x3d, K::Minus | K::KpMinus => 0x2d,
        K::LShift | K::RShift => 0x80 + 0x36, K::LCtrl | K::RCtrl => 0x80 + 0x1d, K::LAlt | K::RAlt => 0x80 + 0x38,
        K::CapsLock => 0x80 + 0x3a, K::ScrollLock => 0x80 + 0x46, K::Home => 0x80 + 0x47, K::End => 0x80 + 0x4f, K::PageUp => 0x80 + 0x49,
        K::PageDown => 0x80 + 0x51, K::Insert => 0x80 + 0x52, K::Delete => 0x80 + 0x53,
        _ => { let c = k.into_i32(); if (32..127).contains(&c) { (c as u8).to_ascii_lowercase() as i32 } else { 0 } }
    }
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let args = Args { v: expand_response(raw) };
    let mut iv = [0i32; 60];
    // ---- game file
    let iwad = find_iwad(args.val("-iwad"));
    let mut wad = Wad { bytes: vec![], dir: vec![] };
    if !wad.add_file(&iwad) { fatal("can't open iwad"); }
    let iwadlumps = wad.dir.len();
    let base = std::path::Path::new(&iwad).file_name().unwrap().to_string_lossy().to_ascii_lowercase();
    iv[a::IWADKIND] = match base.as_str() {
        "doom2.wad" | "doom2f.wad" | "freedoom2.wad" | "freedm.wad" => 1, "plutonia.wad" => 2, "tnt.wad" => 3,
        "doom.wad" | "doom1.wad" | "freedoom1.wad" => 4, "chex.wad" => 5, "hacx.wad" => 6, _ => 0 };
    // ---- added files
    let mut nadded = 0;
    if let Some(i) = args.idx("-file") {
        for f in args.v[i + 1..].iter().take_while(|w| !w.starts_with('-')) { if wad.add_file(f.trim_start_matches('~')) { nadded += 1; } }
    }
    iv[a::FILES_ADDED] = nadded;
    // ---- recording to play
    iv[a::PLAYDEMO] = 0; iv[a::DEMOLUMP] = -1;
    let demo = if let Some(d) = args.val("-playdemo") { iv[a::PLAYDEMO] = 1; Some(d) } else if let Some(d) = args.val("-timedemo") { iv[a::PLAYDEMO] = 2; Some(d) } else { None };
    if let Some(d) = demo {
        let file = if d.to_ascii_lowercase().ends_with(".lmp") { d.clone() } else { format!("{}.lmp", d) };
        if std::path::Path::new(&file).is_file() { wad.add_file(&file); iv[a::DEMOLUMP] = (wad.dir.len() - 1) as i32; }
        else {
            // a lump of the game files
            let up = d.to_ascii_uppercase(); let mut n = [0u8; 8]; for (i, b) in up.bytes().take(8).enumerate() { n[i] = b; }
            let (n0, n1) = (u32::from_le_bytes([n[0], n[1], n[2], n[3]]), u32::from_le_bytes([n[4], n[5], n[6], n[7]]));
            let found = wad.dir.iter().rposition(|e| { let mut b = [0u8; 8]; b[..4].copy_from_slice(&e[2].to_le_bytes()); b[4..].copy_from_slice(&e[3].to_le_bytes());
                let mut m = [0u8; 8]; for i in 0..8 { if b[i] == 0 { break; } m[i] = b[i].to_ascii_uppercase(); }
                u32::from_le_bytes([m[0], m[1], m[2], m[3]]) == n0 && u32::from_le_bytes([m[4], m[5], m[6], m[7]]) == n1 });
            match found { Some(i) => iv[a::DEMOLUMP] = i as i32, None => fatal(&format!("W_GetNumForName: {} not found!", up)) }
        }
    }
    // ---- options
    let first_digit = |s: &str| -> i32 { s.bytes().next().map(|c| c as i32 - '0' as i32).unwrap_or(0) };
    if let Some(s) = args.val("-skill") { iv[a::SKILL] = first_digit(&s) - 1; iv[a::SKILL_GIVEN] = 1; }
    if let Some(s) = args.val("-episode") { iv[a::EPISODE] = first_digit(&s); iv[a::EPISODE_GIVEN] = 1; }
    if let Some(i) = args.idx("-warp") {
        if let Some(w1) = args.v.get(i + 1) {
            iv[a::WARP_GIVEN] = 1;
            iv[a::WARP_E] = first_digit(w1);
            iv[a::WARP_M] = match args.v.get(i + 2) { Some(w2) if !w2.starts_with('-') => first_digit(w2), _ => 1 };
            // Doom II reads the whole first word as the map number
            iv[a::WARP_M + 30] = w1.trim().parse::<i32>().unwrap_or(0);
        }
    }
    iv[a::NOMONSTERS] = args.has("-nomonsters") as i32;
    iv[a::RESPAWN] = args.has("-respawn") as i32;
    iv[a::FAST] = args.has("-fast") as i32;
    iv[a::DEATHMATCH] = if args.has("-altdeath") { 2 } else if args.has("-deathmatch") { 1 } else { 0 };
    iv[a::TIMER] = args.val("-timer").and_then(|s| s.parse().ok()).unwrap_or(0);
    iv[a::AVG] = args.has("-avg") as i32;
    if let Some(i) = args.idx("-turbo") {
        let mut t = 200; if let Some(w) = args.v.get(i + 1) { t = w.parse::<i32>().unwrap_or(0); }
        iv[a::TURBO] = t.clamp(10, 400);
    } else { iv[a::TURBO] = 100; }
    let record = args.val("-record");
    iv[a::RECORD] = record.is_some() as i32;
    iv[a::MAXDEMO] = args.val("-maxdemo").and_then(|s| s.parse::<i32>().ok()).map(|k| k * 1024).unwrap_or(0x20000);
    iv[a::LOADGAME] = args.val("-loadgame").map(|s| first_digit(&s)).unwrap_or(-1);
    iv[a::SOLONET] = args.has("-solo-net") as i32;
    iv[a::NETDEMO] = args.has("-netdemo") as i32;
    iv[a::DUP] = 1;
    if let Some(s) = args.val("-dup") { let d = first_digit(&s); if d < 1 { fatal("-dup must be at least 1"); } iv[a::DUP] = d; }
    iv[a::NODEH] = args.has("-nodeh") as i32;
    iv[a::NOCHEATS] = args.has("-nocheats") as i32;
    iv[a::DEVPARM] = args.has("-devparm") as i32;
    let nodraw = args.has("-nodraw");
    iv[a::NODRAW] = nodraw as i32;
    iv[a::SHORTTICS] = args.has("-shorttics") as i32;
    iv[a::STATEHASH] = args.has("-statehash") as i32;
    iv[a::GAMEVERSION] = match args.val("-gameversion").map(|s| s.to_ascii_lowercase()) {
        None => 0, Some(s) => match s.as_str() { "1.2" => 1, "1.5" => 2, "1.666" => 3, "1.7" => 4, "1.8" => 5, "1.9" => 6, "hacx" => 7, "ultimate" => 8, "final" => 9, "final2" => 10, "chex" => 11,
            _ => { eprintln!("Supported game versions:\n\t1.2\n\t1.5\n\t1.666\n\t1.7\n\t1.8\n\t1.9\n\thacx\n\tultimate\n\tfinal\n\tfinal2\n\tchex"); fatal(&format!("Unknown game version '{}'", s)) } } };
    iv[a::PACK] = match args.val("-pack").map(|s| s.to_ascii_lowercase()) { None => 0, Some(s) => match s.as_str() { "doom2" => 1, "tnt" => 3, "plutonia" => 2, _ => fatal(&format!("Invalid parameter '{}' for -pack", s)) } };
    iv[a::NUMLUMPS] = wad.dir.len() as i32;
    iv[40] = std::env::var("DOOMWGPU_STAGE").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    iv[41] = std::env::var("DOOMWGPU_SHOTS").is_ok() as i32; // one tic per frame when taking pictures
    iv[a::IWADLUMPS] = iwadlumps as i32;
    let timedemo = iv[a::PLAYDEMO] == 2;

    // ---- GPU
    let inst = wgpu::Instance::new(&wgpu::InstanceDescriptor { backends: wgpu::Backends::all(), ..Default::default() });
    let adapter = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions::default())).unwrap_or_else(|_| fatal("no GPU adapter"));
    let mut lim = adapter.limits();
    lim.max_storage_buffers_per_shader_stage = lim.max_storage_buffers_per_shader_stage.min(64);
    let (dev, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_limits: lim, ..Default::default() })).unwrap();
    dev.on_uncaptured_error(Box::new(|e| { eprintln!("wgpu error: {}", e); std::process::exit(3); }));
    use wgpu::BufferUsages as BU;
    let mk = |size: usize, label: &str| dev.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: ((size + 15) & !15) as u64, usage: BU::STORAGE | BU::COPY_DST | BU::COPY_SRC, mapped_at_creation: false });
    let d_words = TABLES.len() / 4 + (1 << 20);
    iv[a::D_REC_OFF] = (TABLES.len() / 4) as i32;
    let sizes: [(usize, &str); 19] = [
        (wad.bytes.len().max(16), "wad"), (d_words * 4, "D"), (4 << 20, "G"), (65536 * 48 * 4, "mobj"), (8192 * 32 * 4, "movers"),
        (4096 * 24 * 4, "sectors"), (16384 * 24 * 4, "lines"), (24576 * 6 * 4, "sides"), (16384 * 8, "vertexes"), (32768 * 32, "segs"),
        (16384 * 16, "subsectors"), (16384 * 56, "nodes"), (720896 * 4, "MA"), (24 << 20, "R"), (1 << 22, "scr"), (IO_WORDS * 4, "io"),
        (wad.dir.len() * 16, "dir"), (1 << 22, "U"), (16, "pad")];
    let bufs: Vec<wgpu::Buffer> = sizes.iter().map(|(s, l)| mk(*s, l)).collect();
    queue.write_buffer(&bufs[0], 0, &wad.bytes);
    queue.write_buffer(&bufs[1], 0, TABLES);
    let dirbytes: Vec<u8> = wad.dir.iter().flat_map(|e| e.iter().flat_map(|w| w.to_le_bytes())).collect();
    queue.write_buffer(&bufs[16], 0, &dirbytes);
    let entries: Vec<wgpu::BindGroupLayoutEntry> = (0..18).map(|i| wgpu::BindGroupLayoutEntry { binding: i, visibility: wgpu::ShaderStages::COMPUTE,
        ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Storage { read_only: i == 0 || i == 16 }, has_dynamic_offset: false, min_binding_size: None }, count: None }).collect();
    let bgl = dev.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &entries });
    let bg = dev.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &bgl,
        entries: &(0..18).map(|i| wgpu::BindGroupEntry { binding: i as u32, resource: bufs[i].as_entire_binding() }).collect::<Vec<_>>() });
    let pl = dev.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&bgl], push_constant_ranges: &[] });
    let t0 = Instant::now();
    let mkmod = |src: &str| unsafe { dev.create_shader_module_trusted(wgpu::ShaderModuleDescriptor { label: None, source: wgpu::ShaderSource::Wgsl(src.into()) }, wgpu::ShaderRuntimeChecks::checked()) };
    let sim = mkmod(SIM_WGSL);
    let ren = mkmod(REN_WGSL);
    let mkp = |m: &wgpu::ShaderModule, e: &str| dev.create_compute_pipeline(&wgpu::ComputePipelineDescriptor { label: Some(e), layout: Some(&pl), module: m, entry_point: Some(e), compilation_options: Default::default(), cache: None });
    let verbose = std::env::var("DOOMWGPU_VERBOSE").is_ok();
    // the GPU compiler is slow on the large entry points: build the pipelines in parallel
    let tm = |m: &wgpu::ShaderModule, e: &'static str| { let t = Instant::now(); let p = mkp(m, e); if verbose { eprintln!("pipeline {} built in {:?}", e, t.elapsed()); } p };
    let (tmr, simr, renr) = (&tm, &sim, &ren);
    let (p_init, p_frame, p_rinit, p_render) = std::thread::scope(|sc| {
        let h1 = sc.spawn(move || tmr(simr, "frame_main"));
        let h2 = sc.spawn(move || tmr(renr, "render_main"));
        let h3 = sc.spawn(move || tmr(simr, "init_main"));
        let h4 = sc.spawn(move || tmr(renr, "rinit_main"));
        let (b, d, a, c) = (h1.join().unwrap(), h2.join().unwrap(), h3.join().unwrap(), h4.join().unwrap());
        (a, b, c, d)
    });
    let io = &bufs[15];
    let staging = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: (IO_OUT_LEN * 4) as u64, usage: BU::MAP_READ | BU::COPY_DST, mapped_at_creation: false });
    let fstaging = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: (1 << 22) as u64, usage: BU::MAP_READ | BU::COPY_DST, mapped_at_creation: false });
    let rgba_off: u64 = 5 * 64000 * 4; // after the 5 screens in scr
    let pstaging = dev.create_buffer(&wgpu::BufferDescriptor { label: None, size: 64000 * 4, usage: BU::MAP_READ | BU::COPY_DST, mapped_at_creation: false });

    // ---- window (optional)
    let sdl = if nodraw { None } else { sdl2::init().ok() };
    let video = sdl.as_ref().and_then(|s| s.video().ok());
    let window = video.as_ref().and_then(|v| v.window("Hellforge", 960, 720).position_centered().build().ok());
    let mut canvas = window.and_then(|w| w.into_canvas().build().ok());
    let tc = canvas.as_ref().map(|c| c.texture_creator());
    let mut tex = tc.as_ref().map(|t| t.create_texture_streaming(sdl2::pixels::PixelFormatEnum::ABGR8888, 320, 200).unwrap());
    let mut pump = sdl.as_ref().and_then(|s| s.event_pump().ok());
    let audio_sub = sdl.as_ref().and_then(|s| s.audio().ok());
    let aqueue: Option<sdl2::audio::AudioQueue<i16>> = audio_sub.as_ref().and_then(|au| au.open_queue(None, &sdl2::audio::AudioSpecDesired { freq: Some(11025), channels: Some(2), samples: Some(512) }).ok());
    if let Some(q) = &aqueue { q.resume(); }
    // DOOMWGPU_WAV=file: also write the mixed sound (11025 Hz stereo 16-bit) to a WAV file
    let mut wav = std::env::var("DOOMWGPU_WAV").ok().and_then(|f| hound::WavWriter::create(f, hound::WavSpec { channels: 2, sample_rate: 11025, bits_per_sample: 16, sample_format: hound::SampleFormat::Int }).ok());
    let headless = canvas.is_none();
    iv[a::NODRAW] = (nodraw || headless) as i32;
    let draw_enabled = !nodraw && !headless;
    if headless && !nodraw && verbose { eprintln!("no display: running without a window"); }

    // ---- run
    let run = |pipe: &wgpu::ComputePipeline, pre: &mut dyn FnMut(&mut wgpu::CommandEncoder)| {
        let mut e = dev.create_command_encoder(&Default::default());
        { let mut c = e.begin_compute_pass(&Default::default()); c.set_pipeline(pipe); c.set_bind_group(0, &bg, &[]); c.dispatch_workgroups(1, 1, 1); }
        pre(&mut e);
        queue.submit([e.finish()]);
    };
    // DOOMWGPU_SHOTS=t1,t2,..: save the picture after these tic counts as PNG files in DOOMWGPU_SHOTDIR (default /tmp)
    let mut shots: Vec<u64> = std::env::var("DOOMWGPU_SHOTS").map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect()).unwrap_or_default();
    shots.sort();
    let shotdir = std::env::var("DOOMWGPU_SHOTDIR").unwrap_or("/tmp".into());
    let mut total_tics: u64 = 0;
    let mut hdr = vec![0u32; IO_EVENTS + 512 * 4];
    for i in 0..60 { hdr[IO_ARGS + i] = iv[i] as u32; }
    hdr[IO_FLAGS] = 1;
    queue.write_buffer(io, 0, bytemuck::cast_slice(&hdr[..IO_EVENTS]));
    run(&p_rinit, &mut |_| {});
    run(&p_init, &mut |_| {});
    wait_gpu(&dev);
    if verbose { eprintln!("init done in {:?}", t0.elapsed()); }
    let start = Instant::now();
    let mut events: Vec<[i32; 4]> = vec![];
    let mut rec_name = record.clone();
    let mut frames = 0u64;
    loop {
        // input
        if let Some(p) = pump.as_mut() {
            for ev in p.poll_iter() {
                use sdl2::event::Event as E;
                match ev {
                    E::Quit { .. } => events.push([4, 0, 0, 0]),
                    E::KeyDown { keycode: Some(k), repeat: false, .. } => { let c = sdl_key(k); if c != 0 { events.push([0, c, 0, 0]); } }
                    E::KeyUp { keycode: Some(k), .. } => { let c = sdl_key(k); if c != 0 { events.push([1, c, 0, 0]); } }
                    _ => {}
                }
            }
        }
        let now = (start.elapsed().as_millis() as u64 * 35 / 1000) as u32;
        hdr[IO_NOW] = now; hdr[IO_RT] = start.elapsed().as_millis() as u32; hdr[IO_FLAGS] = 0;
        let nev = events.len().min(512); hdr[IO_NEV] = nev as u32;
        for (i, e) in events.drain(..nev).enumerate() { for j in 0..4 { hdr[IO_EVENTS + i * 4 + j] = e[j] as u32; } }
        queue.write_buffer(io, 0, bytemuck::cast_slice(&hdr[..IO_EVENTS + nev * 4]));
        run(&p_frame, &mut |e| { e.copy_buffer_to_buffer(io, (IO_OUT_START * 4) as u64, &staging, 0, (IO_OUT_LEN * 4) as u64); });
        // read outputs
        let out: Vec<u32> = { let s = staging.slice(..); s.map_async(wgpu::MapMode::Read, |_| {}); wait_gpu(&dev);
            let v = bytemuck::cast_slice::<u8, u32>(&s.get_mapped_range()).to_vec(); staging.unmap(); v };
        let o = |w: usize| out[w - IO_OUT_START];
        let ntext = o(IO_NTEXT) as usize; if ntext > 0 { let s: String = (0..ntext).map(|i| char::from_u32(o(IO_TEXT + i)).unwrap_or('?')).collect(); print!("{}", s); std::io::stdout().flush().ok(); }
        let nerr = o(IO_NERR) as usize; if nerr > 0 { let s: String = (0..nerr).map(|i| char::from_u32(o(IO_ERR + i)).unwrap_or('?')).collect(); eprint!("{}", s); }
        if verbose && (frames % 350 == 0 || o(IO_QUIT) != 0) { eprintln!("frame {} tics {} dbg {:?}", frames, o(IO_TICS), (0..64).map(|i| o(IO_DBG + i) as i32).collect::<Vec<_>>()); }
        let freq = o(IO_FREQ);
        if freq != 0 {
            let flen = o(IO_FLEN) as usize; let fnl = o(IO_FNAMELEN) as usize; let farg = o(IO_FREQARG) as usize;
            let mut fname: String = (0..fnl).map(|i| char::from_u32(o(IO_FNAME + i)).unwrap_or('?')).collect();
            // kind 1: demo bytes in D at word offset farg; kind 2: bytes in io.filebuf
            let (src, off) = if freq == 1 { (&bufs[1], (farg * 4) as u64) } else { (io, (IO_FILEBUF * 4) as u64) };
            if freq == 1 { if let Some(r) = rec_name.take() { fname = format!("{}.lmp", r); } }
            let n = (flen + 3) & !3;
            let mut e = dev.create_command_encoder(&Default::default()); e.copy_buffer_to_buffer(src, off, &fstaging, 0, n as u64); queue.submit([e.finish()]);
            let s = fstaging.slice(..n as u64); s.map_async(wgpu::MapMode::Read, |_| {}); wait_gpu(&dev);
            let bytes = s.get_mapped_range()[..flen].to_vec(); fstaging.unmap();
            if std::fs::write(&fname, &bytes).is_err() { eprintln!("couldn't write {}", fname); } else if freq == 1 { println!("Demo {} recorded", fname); }
            // acknowledge
            queue.write_buffer(io, (IO_FREQ * 4) as u64, bytemuck::cast_slice(&[0u32]));
        }
        if let Some(w) = wav.as_mut() { for i in 0..o(IO_AUDN) as usize { w.write_sample(o(IO_AUDIO + i) as i32 as i16).ok(); } }
        if let Some(q) = &aqueue { let n = o(IO_AUDN) as usize; if n > 0 { let s: Vec<i16> = (0..n).map(|i| o(IO_AUDIO + i) as i32 as i16).collect(); if q.size() < 11025 * 4 { q.queue_audio(&s).ok(); } } }
        let quit = o(IO_QUIT);
        if quit != 0 { if let Some(w) = wav.take() { w.finalize().ok(); } std::process::exit(if quit == 1 { 0 } else { 1 }); }
        frames += 1;
        total_tics += o(IO_TICS) as u64;
        if let Some(&t) = shots.first() { if total_tics >= t {
            shots.remove(0);
            run(&p_render, &mut |e| { e.copy_buffer_to_buffer(&bufs[14], rgba_off, &pstaging, 0, 64000 * 4); });
            let s = pstaging.slice(..); s.map_async(wgpu::MapMode::Read, |_| {}); wait_gpu(&dev);
            write_png(&format!("{}/shot_{}.png", shotdir, t), &s.get_mapped_range(), 320, 200);
            pstaging.unmap();
        } }
        if draw_enabled && o(IO_DRAW) != 0 {
            run(&p_render, &mut |e| { e.copy_buffer_to_buffer(&bufs[14], rgba_off, &pstaging, 0, 64000 * 4); });
            let s = pstaging.slice(..); s.map_async(wgpu::MapMode::Read, |_| {}); wait_gpu(&dev);
            if let (Some(t), Some(c)) = (tex.as_mut(), canvas.as_mut()) {
                t.update(None, &s.get_mapped_range(), 320 * 4).ok(); c.clear(); c.copy(t, None, None).ok(); c.present();
            }
            pstaging.unmap();
        }
        if !timedemo && !nodraw {
            // wait for the next time step
            let next = ((now as u64 + 1) * 1000 + 34) / 35;
            let el = start.elapsed().as_millis() as u64;
            if el < next { std::thread::sleep(std::time::Duration::from_millis((next - el).min(30))); }
        } else if !timedemo && nodraw {
            let next = ((now as u64 + 1) * 1000 + 34) / 35;
            let el = start.elapsed().as_millis() as u64;
            if el < next { std::thread::sleep(std::time::Duration::from_millis(next - el)); }
        }
    }
}
