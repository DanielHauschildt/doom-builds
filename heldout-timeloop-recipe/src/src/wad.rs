//! WAD files and lumps (chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub data: std::rc::Rc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
}

#[derive(Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
    }
    n
}

pub fn name8_from(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(b.len()) {
        if b[i] == 0 { break; }
        n[i] = b[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

impl Wad {
    pub fn new() -> Self { Wad { lumps: Vec::new(), map: HashMap::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let len = data.len();
            self.push(name8(&stem), std::rc::Rc::new(data), 0, len);
            return Ok(());
        }
        if data.len() < 12 { return Err(format!("{} is too short", path)); }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let rc = std::rc::Rc::new(data);
        for i in 0..n {
            let e = off + i * 16;
            let d = &rc[e..e + 16];
            let pos = i32::from_le_bytes(d[0..4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(d[4..8].try_into().unwrap()) as usize;
            let name = name8_from(&d[8..16]);
            self.push(name, rc.clone(), pos, size);
        }
        Ok(())
    }

    fn push(&mut self, name: [u8; 8], data: std::rc::Rc<Vec<u8>>, start: usize, len: usize) {
        let idx = self.lumps.len();
        self.lumps.push(Lump { name, data, start, len });
        self.map.insert(name, idx);
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_num8(&self, name: &[u8; 8]) -> Option<usize> {
        let mut n = *name;
        for c in n.iter_mut() { *c = c.to_ascii_uppercase(); }
        self.map.get(&n).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let end = (l.start + l.len).min(l.data.len());
        let st = l.start.min(end);
        &l.data[st..end]
    }
    /// The lump's bytes plus everything that follows it in its file (for reads past the end).
    pub fn lump_tail(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        &l.data[l.start.min(l.data.len())..]
    }
    pub fn lump_by_name(&self, name: &str) -> &[u8] { self.lump(self.get_num(name)) }
    pub fn len(&self, i: usize) -> usize { self.lump(i).len() }
}

#[inline]
pub fn rd_i16(d: &[u8], o: usize) -> i16 { i16::from_le_bytes([d[o], d[o + 1]]) }
#[inline]
pub fn rd_u16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
#[inline]
pub fn rd_i32(d: &[u8], o: usize) -> i32 { i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
