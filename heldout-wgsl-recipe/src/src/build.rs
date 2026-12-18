// Build script: turns data/*.json into a binary table blob plus WGSL named constants,
// and concatenates the WGSL source files into one module source per pipeline group.
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::Path;

#[derive(Debug, Clone)]
enum J { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<J>), Obj(Vec<(String, J)>) }
impl J {
    fn get(&self, k: &str) -> &J { if let J::Obj(v) = self { for (kk, vv) in v { if kk == k { return vv; } } } &J::Null }
    fn arr(&self) -> &Vec<J> { if let J::Arr(v) = self { v } else { panic!("not array") } }
    fn i(&self) -> i64 { match self { J::Num(n) => *n as i64, J::Bool(b) => *b as i64, J::Null => -1, _ => panic!("not num {:?}", self) } }
    fn s(&self) -> String { match self { J::Str(s) => s.clone(), _ => panic!("not str") } }
    fn is_null(&self) -> bool { matches!(self, J::Null) }
}
struct P<'a> { b: &'a [u8], p: usize }
impl<'a> P<'a> {
    fn ws(&mut self) { while self.p < self.b.len() && (self.b[self.p] as char).is_whitespace() { self.p += 1; } }
    fn val(&mut self) -> J {
        self.ws();
        match self.b[self.p] {
            b'{' => { self.p += 1; let mut v = vec![]; loop { self.ws(); if self.b[self.p] == b'}' { self.p += 1; break; }
                let k = self.st(); self.ws(); assert_eq!(self.b[self.p], b':'); self.p += 1; let x = self.val(); v.push((k, x)); self.ws();
                if self.b[self.p] == b',' { self.p += 1; } } J::Obj(v) }
            b'[' => { self.p += 1; let mut v = vec![]; loop { self.ws(); if self.b[self.p] == b']' { self.p += 1; break; }
                v.push(self.val()); self.ws(); if self.b[self.p] == b',' { self.p += 1; } } J::Arr(v) }
            b'"' => J::Str(self.st()),
            b't' => { self.p += 4; J::Bool(true) }
            b'f' => { self.p += 5; J::Bool(false) }
            b'n' => { self.p += 4; J::Null }
            _ => { let s = self.p; while self.p < self.b.len() && (b"+-.eE0123456789".contains(&self.b[self.p])) { self.p += 1; }
                J::Num(std::str::from_utf8(&self.b[s..self.p]).unwrap().parse().unwrap()) }
        }
    }
    fn st(&mut self) -> String {
        assert_eq!(self.b[self.p], b'"'); self.p += 1; let mut out = String::new();
        loop { let c = self.b[self.p]; self.p += 1;
            match c { b'"' => break,
                b'\\' => { let e = self.b[self.p]; self.p += 1; match e { b'n' => out.push('\n'), b't' => out.push('\t'), b'"' => out.push('"'), b'\\' => out.push('\\'), b'/' => out.push('/'),
                    b'u' => { let h = std::str::from_utf8(&self.b[self.p..self.p+4]).unwrap(); self.p += 4; out.push(char::from_u32(u32::from_str_radix(h,16).unwrap()).unwrap()); }
                    _ => panic!("esc") } }
                _ => { // utf8 passthrough
                    let s = self.p - 1; let mut e = self.p; while e < self.b.len() && (self.b[e] & 0xC0) == 0x80 { e += 1; } self.p = e;
                    out.push_str(std::str::from_utf8(&self.b[s..e]).unwrap()); } } }
        out
    }
}
fn load(dir: &Path, f: &str) -> J { let b = std::fs::read(dir.join(f)).unwrap(); println!("cargo:rerun-if-changed=data/{}", f); P { b: &b, p: 0 }.val().get("data").clone() }
fn ident(s: &str) -> String {
    let mut o = String::new(); let mut last_us = true;
    for c in s.chars() { if c.is_ascii_alphanumeric() { o.push(c.to_ascii_uppercase()); last_us = false; } else if !last_us { o.push('_'); last_us = true; } }
    while o.ends_with('_') { o.pop(); }
    if o.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) { o = format!("N{}", o); }
    o
}
fn name8(s: &str) -> (i32, i32) { let b = s.as_bytes(); let mut w = [0u8; 8]; for i in 0..b.len().min(8) { w[i] = b[i].to_ascii_uppercase(); }
    (i32::from_le_bytes([w[0], w[1], w[2], w[3]]), i32::from_le_bytes([w[4], w[5], w[6], w[7]])) }

fn main() {
    let man = std::env::var("CARGO_MANIFEST_DIR").unwrap(); let man = Path::new(&man);
    let out = std::env::var("OUT_DIR").unwrap(); let out = Path::new(&out);
    let dd = man.join("data");
    let mut t: Vec<i32> = vec![]; let mut c = String::new();
    let mut seen: BTreeMap<String, bool> = BTreeMap::new();
    let mut k = |c: &mut String, n: String, v: i64| { if seen.insert(n.clone(), true).is_some() { panic!("dup const {}", n); } writeln!(c, "const {}: i32 = {};", n, v).unwrap(); };
    // angle tables: tangent directly followed by sine
    k(&mut c, "T_TAN".into(), t.len() as i64); for v in load(&dd, "tangent.json").arr() { t.push(v.i() as i32); }
    k(&mut c, "T_SINE".into(), t.len() as i64); for v in load(&dd, "sine.json").arr() { t.push(v.i() as i32); }
    k(&mut c, "T_ATAN".into(), t.len() as i64); for v in load(&dd, "arctangent.json").arr() { t.push(v.i() as i32); }
    k(&mut c, "T_RND".into(), t.len() as i64); for v in load(&dd, "random.json").arr() { t.push(v.i() as i32); }
    k(&mut c, "T_GAMMA".into(), t.len() as i64); for g in load(&dd, "gamma.json").arr() { for v in g.arr() { t.push(v.i() as i32); } }
    // sprites
    let sprites = load(&dd, "sprites.json");
    k(&mut c, "T_SPRNAMES".into(), t.len() as i64); k(&mut c, "NUMSPRITES".into(), sprites.arr().len() as i64);
    for (i, s) in sprites.arr().iter().enumerate() { t.push(name8(&s.s()).0); k(&mut c, format!("SPR_{}", s.s()), i as i64); }
    // sounds
    let sounds = load(&dd, "sounds.json"); let mut sid: BTreeMap<String, i64> = BTreeMap::new();
    for s in sounds.arr() { sid.insert(s.get("name").s(), s.get("sound").i()); }
    k(&mut c, "T_SFX".into(), t.len() as i64); k(&mut c, "NUMSFX".into(), sounds.arr().len() as i64);
    for s in sounds.arr() { let n = s.get("name").s(); let (a, b) = name8(&n); t.push(a); t.push(b); t.push(s.get("priority").i() as i32);
        let l = s.get("plays instead"); t.push(if l.is_null() { -1 } else { sid[&l.s()] as i32 }); t.push(s.get("pitch").i() as i32); t.push(s.get("volume change").i() as i32);
        k(&mut c, format!("SFX_{}", ident(&n)), s.get("sound").i()); }
    let music = load(&dd, "music.json");
    k(&mut c, "T_MUS".into(), t.len() as i64); k(&mut c, "NUMMUSIC".into(), music.arr().len() as i64);
    for m in music.arr() { let n = m.get("name").s(); let (a, b) = name8(&n); t.push(a); t.push(b); k(&mut c, format!("MUS_{}", ident(&n)), m.get("music").i()); }
    // actions
    let states = load(&dd, "states.json");
    let mut acts: Vec<String> = states.arr().iter().filter(|s| !s.get("action").is_null()).map(|s| s.get("action").s()).collect(); acts.sort(); acts.dedup();
    let mut aid: BTreeMap<String, i64> = BTreeMap::new();
    for (i, a) in acts.iter().enumerate() { aid.insert(a.clone(), i as i64 + 1); k(&mut c, format!("ACT_{}", ident(a)), i as i64 + 1); }
    k(&mut c, "T_STATES".into(), t.len() as i64); k(&mut c, "NUMSTATES".into(), states.arr().len() as i64);
    for s in states.arr() { t.push(s.get("sprite number").i() as i32); t.push((s.get("frame").i() | if s.get("full bright").i() == 1 { 0x8000 } else { 0 }) as i32);
        t.push(s.get("duration").i() as i32); let a = s.get("action"); t.push(if a.is_null() { 0 } else { aid[&a.s()] as i32 });
        t.push(s.get("next").i() as i32); t.push(s.get("x offset").i() as i32); t.push(s.get("y offset").i() as i32); t.push(0);
        k(&mut c, format!("S_{}", ident(&s.get("label").s())), s.get("state").i()); }
    // things
    let things = load(&dd, "things.json");
    k(&mut c, "T_INFO".into(), t.len() as i64); k(&mut c, "NUMMOBJTYPES".into(), things.arr().len() as i64);
    let st = |j: &J| -> i32 { if j.is_null() { 0 } else { j.get("state").i() as i32 } };
    let sn = |j: &J| -> i32 { if j.is_null() { 0 } else { sid[&j.s()] as i32 } };
    for m in things.arr() {
        let dn = m.get("thing number"); t.push(if dn.is_null() { -1 } else { dn.i() as i32 });
        t.push(st(m.get("first state"))); t.push(m.get("health").i() as i32); t.push(st(m.get("see state"))); t.push(sn(m.get("see sound")));
        t.push(m.get("reaction time").i() as i32); t.push(sn(m.get("attack sound"))); t.push(st(m.get("pain state"))); t.push(m.get("pain chance").i() as i32);
        t.push(sn(m.get("pain sound"))); t.push(st(m.get("melee state"))); t.push(st(m.get("missile state"))); t.push(st(m.get("death state")));
        t.push(st(m.get("gib state"))); t.push(sn(m.get("death sound"))); t.push(m.get("speed").i() as i32); t.push(m.get("radius").i() as i32);
        t.push(m.get("height").i() as i32); t.push(m.get("mass").i() as i32); t.push(m.get("damage").i() as i32); t.push(sn(m.get("active sound")));
        t.push(m.get("flags").i() as i32); t.push(st(m.get("raise state"))); t.push(0);
        k(&mut c, format!("MT_{}", ident(&m.get("label").s())), m.get("type").i());
    }
    for (n, v) in [("DOOMEDNUM",0),("SPAWNSTATE",1),("SPAWNHEALTH",2),("SEESTATE",3),("SEESOUND",4),("REACTIONTIME",5),("ATTACKSOUND",6),("PAINSTATE",7),("PAINCHANCE",8),("PAINSOUND",9),("MELEESTATE",10),("MISSILESTATE",11),("DEATHSTATE",12),("XDEATHSTATE",13),("DEATHSOUND",14),("SPEED",15),("RADIUS",16),("HEIGHT",17),("MASS",18),("DAMAGE",19),("ACTIVESOUND",20),("FLAGS",21),("RAISESTATE",22)] { k(&mut c, format!("MI_{}", n), v); }
    let weapons = load(&dd, "weapons.json");
    k(&mut c, "T_WEAP".into(), t.len() as i64);
    for w in weapons.arr() { t.push(w.get("ammo number").i() as i32); t.push(st(w.get("raise state"))); t.push(st(w.get("lower state"))); t.push(st(w.get("ready state"))); t.push(st(w.get("fire state"))); t.push(st(w.get("flash state"))); }
    for (n, f) in match load(&dd, "flags.json") { J::Obj(v) => v, _ => panic!() } { k(&mut c, format!("MF_{}", ident(&n)), f.i()); }
    let sw = load(&dd, "switches.json");
    k(&mut c, "T_SWITCH".into(), t.len() as i64); k(&mut c, "NUMSWITCHES".into(), sw.arr().len() as i64);
    for s in sw.arr() { let a = name8(&s.get("off").s()); let b = name8(&s.get("on").s()); t.extend([a.0, a.1, b.0, b.1, s.get("game").i() as i32]); }
    let an = load(&dd, "animations.json");
    k(&mut c, "T_ANIM".into(), t.len() as i64); k(&mut c, "NUMANIMDEFS".into(), an.arr().len() as i64);
    for s in an.arr() { let a = name8(&s.get("first").s()); let b = name8(&s.get("last").s()); t.extend([if s.get("kind").s() == "flat" { 0 } else { 1 }, a.0, a.1, b.0, b.1, s.get("tics per picture").i() as i32]); }
    // texts: index (char offset, len, patch-name offset, patch-name len), chars one per word (Latin-1)
    let texts = match load(&dd, "texts.json") { J::Obj(v) => v, _ => panic!() };
    k(&mut c, "NUMTEXTS".into(), texts.len() as i64);
    let tidx = t.len(); k(&mut c, "T_TXT".into(), tidx as i64); t.extend(std::iter::repeat(0).take(texts.len() * 4));
    k(&mut c, "T_CHARS".into(), t.len() as i64); let cbase = t.len();
    for (i, (key, v)) in texts.iter().enumerate() {
        let s = v.get("text").s(); let o = t.len() - cbase; let mut n = 0; for ch in s.chars() { t.push(ch as u32 as i32); n += 1; }
        let pn = v.get("patch name"); let (po, pl) = if pn.is_null() { (0, 0) } else { let o2 = t.len() - cbase; let p = pn.s(); for ch in p.chars() { t.push(ch as i32); } (o2, p.len()) };
        t[tidx + i * 4] = o as i32; t[tidx + i * 4 + 1] = n; t[tidx + i * 4 + 2] = po as i32; t[tidx + i * 4 + 3] = pl as i32;
        k(&mut c, format!("TXT_{}", ident(key)), i as i64);
    }
    k(&mut c, "T_CHARS_END".into(), (t.len() - cbase) as i64);
    k(&mut c, "T_SIZE".into(), t.len() as i64);
    let bytes: Vec<u8> = t.iter().flat_map(|v| v.to_le_bytes()).collect();
    std::fs::write(out.join("tables.bin"), bytes).unwrap();
    // WGSL module groups
    let sd = man.join("shaders"); println!("cargo:rerun-if-changed=shaders");
    println!("cargo:rerun-if-changed=shaders/modules.txt");
    let groups = std::fs::read_to_string(sd.join("modules.txt")).unwrap();
    let mut mods: Vec<(String, String)> = Vec::new();
    for line in groups.lines() { let line = line.trim(); if line.is_empty() || line.starts_with('#') { continue; }
        let mut parts = line.split_whitespace(); let name = parts.next().unwrap().to_string();
        let idx = match mods.iter().position(|m| m.0 == name) { Some(i) => i, None => { mods.push((name.clone(), String::from(&c))); mods.len() - 1 } };
        for f in parts { println!("cargo:rerun-if-changed=shaders/{}", f); mods[idx].1.push_str(&format!("\n// ---- {} ----\n", f)); mods[idx].1.push_str(&std::fs::read_to_string(sd.join(f)).unwrap_or_else(|_| panic!("missing {}", f))); }
    }
    for (name, src) in &mods { std::fs::write(out.join(format!("{}.wgsl", name)), src).unwrap(); }
    std::fs::write(out.join("consts.wgsl"), &c).unwrap();
}
