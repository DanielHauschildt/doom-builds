//! WAD files (chapter 03 §1).
use std::rc::Rc;

pub struct Lump { pub name: [u8; 8], pub file: usize, pub pos: usize, pub size: usize }

#[derive(Default)]
pub struct Wad { pub files: Vec<Rc<Vec<u8>>>, pub lumps: Vec<Lump>, pub iwad_name: String }

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, b) in s.bytes().take(8).enumerate() { n[i] = b.to_ascii_uppercase(); }
    n
}
pub fn name_str(n: &[u8]) -> String {
    let e = n.iter().position(|&b| b == 0).unwrap_or(n.len()).min(8);
    String::from_utf8_lossy(&n[..e]).to_string()
}
pub fn names_eq(a: &[u8], b: &[u8]) -> bool {
    for i in 0..8 {
        let x = a.get(i).copied().unwrap_or(0).to_ascii_uppercase();
        let y = b.get(i).copied().unwrap_or(0).to_ascii_uppercase();
        if x != y { return false; }
        if x == 0 { return true; }
    }
    true
}

impl Wad {
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let fi = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem = base.split('.').next().unwrap_or("").to_string();
            self.lumps.push(Lump { name: name8(&stem), file: fi, pos: 0, size: data.len() });
            self.files.push(Rc::new(data));
            return Ok(());
        }
        if data.len() < 12 { return Err(format!("{} is not a WAD", path)); }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" { return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path)); }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if id == b"PWAD" && n > 4046 { return Err("PWAD with too many lumps".into()); }
        for i in 0..n.max(0) as usize {
            let e = off + i * 16;
            if e + 16 > data.len() { break; }
            let pos = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()) as usize;
            let mut name = [0u8; 8];
            name.copy_from_slice(&data[e + 8..e + 16]);
            self.lumps.push(Lump { name, file: fi, pos, size });
        }
        self.files.push(Rc::new(data));
        Ok(())
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        let n = name8(name);
        (0..self.lumps.len()).rev().find(|&i| names_eq(&self.lumps[i].name, &n))
    }
    pub fn check_bytes(&self, n: &[u8]) -> Option<usize> {
        (0..self.lumps.len()).rev().find(|&i| names_eq(&self.lumps[i].name, n))
    }
    pub fn get(&self, name: &str) -> usize {
        match self.check(name) { Some(i) => i, None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)) }
    }
    pub fn data(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        if l.pos + l.size > f.len() { crate::fatal(&format!("lump {} goes past the end of its file", name_str(&l.name))); }
        &f[l.pos..l.pos + l.size]
    }
    pub fn lump(&self, name: &str) -> &[u8] { self.data(self.get(name)) }
    pub fn len(&self, i: usize) -> usize { self.lumps[i].size }
}

#[inline] pub fn rd16(d: &[u8], o: usize) -> i16 { i16::from_le_bytes([d[o], d[o + 1]]) }
#[inline] pub fn rdu16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
#[inline] pub fn rd32(d: &[u8], o: usize) -> i32 { i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
