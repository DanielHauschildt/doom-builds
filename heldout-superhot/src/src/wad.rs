//! Chapter 03 §1: WAD container.
use crate::math::fatal;
use std::rc::Rc;
pub struct Lump { pub name: [u8; 8], pub file: Rc<Vec<u8>>, pub pos: usize, pub size: usize }
#[derive(Default)]
pub struct Wad { pub lumps: Vec<Lump>, index: std::collections::HashMap<[u8; 8], usize> }
pub fn name8(s: &str) -> [u8; 8] {
    let mut k = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        if c == 0 { break; }
        k[i] = c.to_ascii_uppercase();
    }
    k
}
pub fn raw8(b: &[u8]) -> [u8; 8] {
    let mut k = [0u8; 8];
    for i in 0..8 { if b[i] == 0 { break; } k[i] = b[i]; }
    k
}
pub fn i16at(b: &[u8], o: usize) -> i32 { i16::from_le_bytes([b[o], b[o + 1]]) as i32 }
pub fn i32at(b: &[u8], o: usize) -> i32 { i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
impl Wad {
    pub fn add_file(&mut self, path: &str) {
        self.read_file(path);
        // last definition wins
        self.index = self.lumps.iter().enumerate().map(|(i, l)| (l.name, i)).collect();
    }
    fn read_file(&mut self, path: &str) {
        let Ok(d) = std::fs::read(path) else { fatal(&format!("couldn't open {path}")) };
        let d = Rc::new(d);
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_stem().unwrap_or_default().to_string_lossy().to_string();
            let size = d.len();
            self.lumps.push(Lump { name: name8(&base), file: d, pos: 0, size });
            return;
        }
        if d.len() < 12 || (&d[0..4] != b"IWAD" && &d[0..4] != b"PWAD") { fatal(&format!("Wad file {path} doesn't have IWAD or PWAD id")); }
        let n = i32at(&d, 4) as usize;
        let o = i32at(&d, 8) as usize;
        for i in 0..n {
            let e = o + i * 16;
            if e + 16 > d.len() { fatal("truncated WAD directory"); }
            let (pos, size) = (i32at(&d, e) as usize, i32at(&d, e + 4) as usize);
            if size > 0 && pos.saturating_add(size) > d.len() { fatal("WAD lump extends past the end of the file"); }
            self.lumps.push(Lump { name: raw8(&d[e + 8..e + 16]), file: d.clone(), pos, size });
        }
    }
    pub fn check(&self, name: &str) -> i32 {
        self.index.get(&name8(name)).map_or(-1, |&i| i as i32)
    }
    pub fn check8(&self, k: [u8; 8]) -> i32 {
        let mut k = k;
        k.make_ascii_uppercase();
        self.index.get(&k).map_or(-1, |&i| i as i32)
    }
    pub fn get(&self, name: &str) -> usize {
        let i = self.check(name);
        if i < 0 { fatal(&format!("W_GetNumForName: {name} not found!")); }
        i as usize
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        if l.size == 0 { &[] } else { &l.file[l.pos..l.pos + l.size] }
    }
    pub fn named(&self, name: &str) -> &[u8] { self.data(self.get(name)) }
}
