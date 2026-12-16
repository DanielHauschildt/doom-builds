//! WAD directory, DEHACKED subset and data/*.json -> the `Tables` buffer and the `wad` buffer.
use crate::{json::{self, J}, layout::Layout};
use std::collections::HashMap;

pub struct Lump { pub name: [u8; 8], pub ofs: usize, pub len: usize }
pub struct Game {
    pub wad: Vec<u8>, pub lumps: Vec<Lump>, pub tables: Vec<u32>,
    pub gamemode: i32, pub gameversion: i32,
    last: HashMap<[u8; 8], usize>,
}
macro_rules! data { ($n:literal) => { json::parse(include_str!(concat!("../data/", $n, ".json"))) } }

fn key(n: &str) -> [u8; 8] {
    let mut k = [0u8; 8];
    for (i, c) in n.bytes().take(8).enumerate() { if c == 0 { break; } k[i] = c.to_ascii_uppercase(); }
    k
}
fn words(k: &[u8; 8]) -> (u32, u32) { (u32::from_le_bytes(k[..4].try_into().unwrap()), u32::from_le_bytes(k[4..].try_into().unwrap())) }
fn namehash(a: u32, b: u32) -> u32 { a.wrapping_mul(0x9E3779B1) ^ b.wrapping_mul(0x85EBCA6B) ^ (a >> 15) ^ (b >> 13) }

impl Game {
    pub fn find(&self, n: &str) -> Option<usize> { self.last.get(&key(n)).copied() }
    pub fn i16(&self, o: usize) -> i32 { i16::from_le_bytes([self.wad[o], self.wad[o + 1]]) as i32 }
    pub fn i32(&self, o: usize) -> i32 { i32::from_le_bytes(self.wad[o..o + 4].try_into().unwrap()) }
    fn add_file(&mut self, path: &str) -> Result<(), String> {
        let d = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        while self.wad.len() % 4 != 0 { self.wad.push(0); }
        let base = self.wad.len();
        if path.len() >= 3 && path[path.len() - 3..].eq_ignore_ascii_case("wad") {
            if d.len() < 12 || (&d[..4] != b"IWAD" && &d[..4] != b"PWAD") { return Err(format!("Wad file {path} doesn't have IWAD or PWAD id")); }
            let n = i32::from_le_bytes(d[4..8].try_into().unwrap()) as usize; let t = i32::from_le_bytes(d[8..12].try_into().unwrap()) as usize;
            for i in 0..n {
                let e = d.get(t + i * 16..t + i * 16 + 16).ok_or("bad WAD directory")?;
                let o = i32::from_le_bytes(e[0..4].try_into().unwrap()) as usize; let l = i32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
                let mut name = [0u8; 8];
                for k in 0..8 { if e[8 + k] == 0 { break; } name[k] = e[8 + k]; }
                if l > 0 && o + l > d.len() { return Err(format!("lump {i} outside {path}")); }
                self.lumps.push(Lump { name, ofs: base + o, len: l });
            }
        } else {
            let stem = std::path::Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_string();
            self.lumps.push(Lump { name: key(&stem), ofs: base, len: d.len() });
        }
        self.wad.extend_from_slice(&d);
        Ok(())
    }
}

/// DEHACKED lump (chapter 15): Frame blocks, [PARS], [STRINGS].
struct Deh { frames: Vec<(usize, String, i32)>, pars: Vec<(usize, i32)>, strings: HashMap<String, String> }
fn parse_deh(t: &[u8]) -> Deh {
    let text: String = t.iter().map(|&b| b as char).collect();
    let mut d = Deh { frames: vec![], pars: vec![], strings: HashMap::new() };
    let mut block = String::new(); let mut num = 0usize;
    let mut it = text.lines();
    while let Some(l0) = it.next() {
        let l = l0.trim();
        if l.is_empty() || l.starts_with('#') { continue; }
        if l.starts_with('[') { block = l.to_string(); continue; }
        if block == "[PARS]" && l.starts_with("par") {
            let v: Vec<i32> = l.split('#').next().unwrap().split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
            if v.len() == 3 { d.pars.push(((v[0] * 10 + v[1]) as usize, v[2])); } else if v.len() == 2 { d.pars.push((50 + v[0] as usize, v[1])); }
            continue;
        }
        if let Some((k, v)) = l.split_once('=') {
            let k = k.trim().to_string(); let mut v = v.trim().to_string();
            if block == "[STRINGS]" {
                while v.ends_with('\\') { v.pop(); v += it.next().unwrap_or("").trim(); }
                let mut o = String::new(); let mut c = v.chars();
                while let Some(x) = c.next() {
                    if x == '\\' { match c.next() { Some('n') => o.push('\n'), Some(y) => { o.push('\\'); o.push(y) } None => {} } } else { o.push(x); }
                }
                d.strings.insert(k, o);
            } else if block == "Frame" { if let Ok(n) = v.parse::<i64>() { d.frames.push((num, k, n as i32)); } }
            continue;
        }
        let mut p = l.split_whitespace();
        block = p.next().unwrap_or("").to_string();
        num = p.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    }
    d
}

struct W<'a> { v: Vec<u32>, lay: &'a Layout }
impl W<'_> {
    fn at(&mut self, f: &str, idx: usize, vals: &[i32]) {
        let fl = self.lay.f("Tables", f);
        let o = fl.ofs + idx * fl.elem;
        assert!(o + vals.len() <= fl.ofs + fl.words, "Tables.{f}[{idx}] overflow");
        for (i, x) in vals.iter().enumerate() { self.v[o + i] = *x as u32; }
    }
    fn set(&mut self, f: &str, v: i32) { self.at(f, 0, &[v]); }
}
fn ints(j: &J) -> Vec<i32> { j.get("data").arr().iter().map(|x| if let J::Num(n) = x { *n as i64 as i32 } else { 0 }).collect() }

pub fn load(iwad: &str, files: &[String], gamever: Option<&str>, nodeh: bool, lay: &Layout) -> Result<Game, String> {
    let mut g = Game { wad: vec![], lumps: vec![], tables: vec![], gamemode: 0, gameversion: 5, last: HashMap::new() };
    g.add_file(iwad)?;
    let iwad_lumps = g.lumps.len();
    for f in files { g.add_file(f)?; }
    for (i, l) in g.lumps.iter().enumerate() { g.last.insert(l.name, i); }
    // D_IdentifyVersion / InitGameVersion (chapter 16)
    g.gamemode = if g.find("MAP01").is_some() { 2 } else if g.find("E4M1").is_some() { 3 } else if g.find("E3M1").is_some() { 1 } else { 0 };
    g.gameversion = if g.gamemode == 3 { 7 } else { 5 };
    if let Some(v) = gamever {
        g.gameversion = match v {
            "1.666" => 2, "1.7" => 3, "1.8" => 4, "1.9" => 5, "ultimate" => 7, "final" => 8, "final2" => 9,
            _ => return Err(format!("unsupported -gameversion {v} (1.666 1.7 1.8 1.9 ultimate final final2)")),
        };
    }
    let mut w = W { v: vec![0; lay.words("Tables")], lay };
    w.at("finesine", 0, &ints(&data!("finesine")));
    w.at("finetangent", 0, &ints(&data!("finetangent")));
    w.at("tantoangle", 0, &ints(&data!("tantoangle")));
    w.at("rnd", 0, &ints(&data!("rndtable")));
    w.at("gamma", 0, &data!("gammatable").get("data").arr().iter().flat_map(|r| r.arr().iter().map(|x| x.int())).collect::<Vec<_>>());
    let deh = match g.lumps[..iwad_lumps].iter().rev().find(|l| l.name == key("DEHACKED")) {
        Some(l) if !nodeh => parse_deh(&g.wad[l.ofs..l.ofs + l.len]),
        _ => parse_deh(b""),
    };
    let states = data!("states"); let acts = json::actions(&states);
    for (i, s) in states.get("data").arr().iter().enumerate() {
        let a = acts.iter().position(|a| a == s.get("action").str()).map(|x| x as i32 + 1).unwrap_or(0);
        let v = [s.get("sprite_index").int(), s.get("frame_raw").int(), s.get("tics").int(), a, s.get("nextstate_index").int(), s.get("misc1").int(), s.get("misc2").int()];
        w.at("states", i, &v);
    }
    for (n, k, v) in &deh.frames {
        let f = match k.as_str() { "Sprite number" => "sprite", "Sprite subnumber" => "frame", "Duration" => "tics", "Next frame" => "next", "Unknown 1" => "misc1", "Unknown 2" => "misc2", _ => continue };
        let fl = lay.f("Tables", "states");
        if *n < fl.words / fl.elem { w.v[fl.ofs + n * fl.elem + lay.ofs("State", f)] = *v as u32; }
    }
    for (i, m) in data!("mobjinfo").get("data").arr().iter().enumerate() {
        let v: Vec<i32> = lay.structs["Info"].0.iter().map(|f| {
            assert!(!matches!(m.get(&f.name), J::Null), "mobjinfo field {}", f.name); m.get(&f.name).int() }).collect();
        w.at("info", i, &v);
    }
    for (i, x) in data!("weaponinfo").get("data").arr().iter().enumerate() {
        let v: Vec<i32> = ["ammo", "upstate", "downstate", "readystate", "atkstate", "flashstate"].iter().map(|k| x.get(k).int()).collect();
        w.at("weapons", i, &v);
    }
    let sfx = data!("sfx");
    let sl = sfx.get("data").arr();
    for (i, x) in sl.iter().enumerate() {
        let link = sl.iter().position(|y| !x.get("link").str().is_empty() && y.get("enum").str() == x.get("link").str());
        let l = g.find(&format!("DS{}", sl[link.unwrap_or(i)].get("name").str()));
        let (o, n) = l.map(|l| (g.lumps[l].ofs as i32, g.lumps[l].len as i32)).unwrap_or((-1, 0));
        w.at("sfx", i, &[x.get("priority").int(), link.map(|l| l as i32).unwrap_or(0), o, n, x.get("link_pitch").int(), x.get("link_volume").int()]);
    }
    // lump directory
    let range = |g: &Game, a: &str, b: &str| -> Result<(usize, usize), String> {
        let s = g.find(a).ok_or(format!("W_GetNumForName: {a} not found!"))? + 1; let e = g.find(b).ok_or(format!("{b} not found"))?;
        Ok((s, e - s))
    };
    let (ff, nf) = range(&g, "F_START", "F_END")?; let (fs, ns) = range(&g, "S_START", "S_END")?;
    w.set("numlumps", g.lumps.len() as i32); w.set("firstflat", ff as i32); w.set("numflats", nf as i32);
    for (i, l) in g.lumps.iter().enumerate() { let (a, b) = words(&l.name); w.at("lumps", i, &[a as i32, b as i32, l.ofs as i32, l.len as i32]); }
    let lh = lay.ofs("Tables", "lumphash");
    for (k, &i) in &g.last {
        let (a, b) = words(k); let mut h = (namehash(a, b) >> 4) as usize & 16383;
        while w.v[lh + h] != 0 { h = (h + 1) & 16383; }
        w.v[lh + h] = i as u32 + 1;
    }
    let lofs = |g: &Game, n: &str| -> Result<i32, String> { g.find(n).map(|l| g.lumps[l].ofs as i32).ok_or(format!("W_GetNumForName: {n} not found!")) };
    w.set("playpal", lofs(&g, "PLAYPAL")?); w.set("colormap", lofs(&g, "COLORMAP")?);
    let flat = |g: &Game, n: &str| g.find(n).map(|l| l as i32 - ff as i32);
    w.set("skyflat", flat(&g, "F_SKY1").ok_or("F_SKY1 not found")?);
    w.set("has_map31", g.find("MAP31").is_some() as i32);
    for (i, n) in ["SLIME16", "RROCK14", "RROCK07", "RROCK17", "RROCK13", "RROCK19", "FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"].iter().enumerate() {
        w.at("finflats", i, &[flat(&g, n).map(|f| g.lumps[ff + f as usize].ofs as i32).unwrap_or(0)]);
    }

    // textures (chapter 03 §5.3): directory, column lookup, composites
    let pn = g.find("PNAMES").ok_or("PNAMES not found")?; let po = g.lumps[pn].ofs;
    let npat = g.i32(po) as usize;
    let lookup: Vec<Option<usize>> = (0..npat).map(|i| {
        let mut k = [0u8; 8]; for j in 0..8 { let c = g.wad[po + 4 + i * 8 + j]; if c == 0 { break; } k[j] = c.to_ascii_uppercase(); }
        g.last.get(&k).copied() }).collect();
    struct Tex { name: [u8; 8], w: i32, h: i32, pats: Vec<(i32, i32, usize)> }
    let mut texs: Vec<Tex> = vec![];
    for tl in ["TEXTURE1", "TEXTURE2"] {
        let Some(l) = g.find(tl) else { if tl == "TEXTURE1" { return Err("TEXTURE1 not found".into()); } continue };
        let b = g.lumps[l].ofs;
        for i in 0..g.i32(b) as usize {
            let o = b + g.i32(b + 4 + i * 4) as usize;
            let mut name = [0u8; 8]; for j in 0..8 { if g.wad[o + j] == 0 { break; } name[j] = g.wad[o + j].to_ascii_uppercase(); }
            let pats = (0..g.i16(o + 20) as usize).map(|p| { let q = o + 22 + p * 10;
                lookup.get(g.i16(q + 4) as usize).copied().flatten().map(|l| (g.i16(q), g.i16(q + 2), l)) }).collect::<Option<Vec<_>>>()
                .ok_or(format!("R_InitTextures: Missing patch in texture {}", String::from_utf8_lossy(&name)))?;
            texs.push(Tex { name, w: g.i16(o + 12), h: g.i16(o + 14), pats });
        }
    }
    w.set("numtextures", texs.len() as i32);
    while g.wad.len() % 4 != 0 { g.wad.push(0); }
    let th = lay.ofs("Tables", "texhash");
    let mut texnum: HashMap<[u8; 8], i32> = HashMap::new();
    for (i, t) in texs.iter().enumerate() {
        if !texnum.contains_key(&t.name) {
            texnum.insert(t.name, i as i32);
            let (a, b) = words(&t.name); let mut h = (namehash(a, b) >> 4) as usize & 4095;
            while w.v[th + h] != 0 { h = (h + 1) & 4095; }
            w.v[th + h] = i as u32 + 1;
        }
        let tw = t.w as usize;
        let mut cnt = vec![0; tw]; let mut col = vec![0i32; tw]; let mut cend = vec![0usize; tw]; let mut comp = vec![-1i32; tw];
        for &(ox, _, l) in &t.pats {
            let lo = g.lumps[l].ofs; let pw = g.i16(lo);
            for x in ox.max(0)..(ox + pw).min(t.w) {
                cnt[x as usize] += 1; col[x as usize] = lo as i32 + g.i32(lo + 8 + (x - ox) as usize * 4) + 3;
                cend[x as usize] = lo + g.lumps[l].len;
            }
        }
        let mut csize = 0i32;
        for x in 0..tw {
            if cnt[x] == 0 { eprintln!("R_GenerateLookup: column without a patch ({})", String::from_utf8_lossy(&t.name)); break; }
            if cnt[x] > 1 { comp[x] = csize; csize += t.h; }
        }
        // the drawers read up to 127 bytes past a column's first texel: past the end of a
        // patch lump they get zeros, past a composite block the model of chapter 09 §3.1
        for x in 0..tw {
            let c = col[x] as usize;
            if comp[x] < 0 && c >= 3 && c + 128 > cend[x] {
                let n = g.wad.len(); let tail = g.wad[c - 3..cend[x].max(c - 3)].to_vec();
                g.wad.extend_from_slice(&tail); g.wad.resize(n + 132, 0); col[x] = n as i32 + 3;
            }
        }
        if csize > 0 { g.wad.extend_from_slice(&[0, 0xFF, 0, 0]); }
        let cbase = g.wad.len();
        if csize > 0 {
            let mut block = vec![0u8; csize as usize];
            for &(ox, oy, l) in &t.pats {
                let lo = g.lumps[l].ofs; let pw = g.i16(lo);
                for x in ox.max(0)..(ox + pw).min(t.w) {
                    let c = comp[x as usize]; if c < 0 { continue; }
                    let mut p = lo + g.i32(lo + 8 + (x - ox) as usize * 4) as usize;
                    while g.wad[p] != 255 {
                        let len = g.wad[p + 1] as i32; let mut n = len; let mut pos = oy + g.wad[p] as i32;
                        if pos < 0 { n += pos; pos = 0; }
                        if pos + n > t.h { n = t.h - pos; }
                        if n > 0 { let d = (c + pos) as usize; let s = p + 3; block[d..d + n as usize].copy_from_slice(&g.wad[s..s + n as usize]); }
                        p += len as usize + 4;
                    }
                }
            }
            g.wad.extend_from_slice(&block);
            let al = (block.len() + 7) & !7;
            let mut hdr = [0u8; 136];
            hdr[..4].copy_from_slice(&(al as i32 + 40).to_le_bytes()); hdr[16] = 1; hdr[20..24].copy_from_slice(&0x1D4A11i32.to_le_bytes());
            g.wad.resize(cbase + al, 0); g.wad.extend_from_slice(&hdr);
        }
        while g.wad.len() % 4 != 0 { g.wad.push(0); }
        let dir = g.wad.len();
        for x in 0..tw { let v = if comp[x] >= 0 { cbase as i32 + comp[x] } else { col[x] }; g.wad.extend_from_slice(&v.to_le_bytes()); }
        let mut m = 1; while m * 2 <= t.w { m *= 2; }
        let (a, b) = words(&t.name);
        w.at("tex", i, &[a as i32, b as i32, t.w, t.h, m - 1, dir as i32 / 4, cbase as i32, csize]);
    }
    for i in 0..texs.len() { w.at("textrans", i, &[i as i32]); }
    for i in 0..nf { w.at("flattrans", i, &[i as i32]); }
    for (i, n) in ["SKY1", "SKY2", "SKY3", "SKY4"].iter().enumerate() { w.at("skytex", i, &[texnum.get(&key(n)).copied().unwrap_or(0)]); }
    w.set("backflat", lofs(&g, if g.gamemode == 2 { "GRNROCK" } else { "FLOOR7_2" }).unwrap_or(0));
    // switches and animations (chapter 08 §12.1, §13.1; chapter 13 #10)
    let cutoff = match g.gamemode { 2 => 3, 1 | 3 => 2, _ => 1 };
    let mut sw = vec![];
    for s in data!("switches").get("data").arr() {
        let e = s.get("episode").int(); if e == 0 { break; }
        if e <= cutoff { for k in ["name1", "name2"] { let n = s.get(k).str(); sw.push(*texnum.get(&key(n)).ok_or(format!("R_TextureNumForName: {n} not found"))?); } }
    }
    w.set("numswitches", sw.len() as i32 / 2); w.at("switches", 0, &sw);
    let mut na = 0;
    for a in data!("animdefs").get("data").arr() {
        let (s, e) = (a.get("startname").str(), a.get("endname").str()); let t = a.get("istexture").int();
        if e.is_empty() { break; }
        let (b, p) = if t != 0 { (texnum.get(&key(s)).copied(), texnum.get(&key(e)).copied()) } else { (flat(&g, s), flat(&g, e)) };
        let Some(b) = b else { continue }; let p = p.ok_or(format!("animation end {e} not found"))?;
        if p - b + 1 < 2 { return Err(format!("P_InitPicAnims: bad cycle from {s} to {e}")); }
        w.at("anims", na, &[t, p, b, p - b + 1, a.get("speed").int()]); na += 1;
    }
    w.set("numanims", na as i32);

    // sprites (chapter 03 §5.6)
    for i in 0..ns { let o = g.lumps[fs + i].ofs; if g.lumps[fs + i].len >= 8 { w.at("sprlumps", i, &[o as i32, g.i16(o), g.i16(o + 4), g.i16(o + 6), (o + g.lumps[fs + i].len) as i32]); } }
    let mut nfr = 0;
    for (s, n) in data!("sprnames").get("data").arr().iter().enumerate() {
        let n = n.str().as_bytes();
        let mut fr: Vec<(i32, [i32; 8], [i32; 8])> = vec![(-1, [-1; 8], [0; 8]); 29]; let mut maxf = -1i32;
        for l in 0..ns {
            let nm = g.lumps[fs + l].name; if &nm[..4] != n { continue; }
            let mut inst = |f: i32, r: i32, flip: i32| -> Result<(), String> {
                if !(0..29).contains(&f) || !(0..=8).contains(&r) { return Err(format!("Bad frame characters in lump {}", fs + l)); }
                maxf = maxf.max(f); let t = &mut fr[f as usize];
                if r == 0 { *t = (0, [l as i32; 8], [flip; 8]); } else { t.0 = 1; t.1[r as usize - 1] = l as i32; t.2[r as usize - 1] = flip; }
                Ok(())
            };
            inst(nm[4] as i32 - 65, nm[5] as i32 - 48, 0)?;
            if nm[6] != 0 { inst(nm[6] as i32 - 65, nm[7] as i32 - 48, 1)?; }
        }
        w.at("sprites", s, &[nfr as i32, maxf + 1]);
        for f in 0..=maxf {
            let t = &fr[f as usize]; let mut v = vec![t.0]; v.extend(t.1); v.extend(t.2);
            w.at("sprframes", nfr, &v); nfr += 1;
        }
    }
    // pars and strings
    let d1 = [[30, 75, 120, 90, 165, 180, 180, 30, 165], [90, 90, 90, 120, 90, 360, 240, 30, 170], [90, 45, 90, 150, 90, 90, 165, 30, 135]];
    for e in 0..3 { for m in 0..9 { w.at("pars", (e + 1) * 10 + m + 1, &[d1[e][m]]); } }
    w.at("pars", 51, &[30, 90, 120, 120, 90, 150, 120, 120, 270, 90, 210, 150, 150, 150, 210, 150, 420, 150, 210, 150, 240, 150, 180, 150, 150, 300, 330, 420, 300, 180, 120, 30]);
    for (i, v) in &deh.pars { if *i < 96 { w.at("pars", *i, &[*v]); } }
    for (i, s) in data!("strings").arr().iter().enumerate() {
        let n = s.arr()[0].str(); let t = deh.strings.get(n).map(|s| s.as_str()).unwrap_or(s.arr()[1].str());
        let b: Vec<u8> = t.chars().map(|c| c as u32 as u8).collect();
        w.at("strs", i * 2, &[g.wad.len() as i32, b.len() as i32]);
        g.wad.extend_from_slice(&b); g.wad.push(0);
    }
    // UI patches by name
    for (i, n) in data!("uipatches").arr().iter().enumerate() {
        w.at("ui", i, &[g.find(n.str()).map(|l| g.lumps[l].ofs as i32).unwrap_or(0)]);
    }
    while g.wad.len() % 4 != 0 { g.wad.push(0); }
    g.wad.extend_from_slice(&[0; 4096]);
    g.tables = w.v;
    Ok(g)
}
