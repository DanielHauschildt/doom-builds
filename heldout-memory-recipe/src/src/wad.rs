#![allow(dead_code)]
use std::collections::HashMap;

pub struct Lump {
    pub name: String,
    pub pos: usize,
    pub size: usize,
}

pub struct Wad {
    pub data: Vec<u8>,
    pub lumps: Vec<Lump>,
    map: HashMap<String, usize>,
}

pub fn name8(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b.iter().take(8) {
        if c == 0 { break; }
        s.push((c as char).to_ascii_uppercase());
    }
    s
}

impl Wad {
    pub fn new() -> Wad { Wad { data: Vec::new(), lumps: Vec::new(), map: HashMap::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?;
        if bytes.len() < 12 || (&bytes[0..4] != b"IWAD" && &bytes[0..4] != b"PWAD") {
            return Err(format!("{} is not a WAD file", path));
        }
        let base = self.data.len();
        let n = i32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        for i in 0..n {
            let e = &bytes[off + i * 16..off + i * 16 + 16];
            let pos = i32::from_le_bytes(e[0..4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
            let name = name8(&e[8..16]);
            self.map.insert(name.clone(), self.lumps.len());
            self.lumps.push(Lump { name, pos: base + pos, size });
        }
        self.data.extend_from_slice(&bytes);
        Ok(())
    }

    /// last lump with this name (later files override)
    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name.to_ascii_uppercase()).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        self.check_num(name).unwrap_or_else(|| panic!("W_GetNumForName: {} not found!", name))
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        &self.data[l.pos..l.pos + l.size]
    }
    pub fn lump_by_name(&self, name: &str) -> &[u8] { self.lump(self.get_num(name)) }
    pub fn try_lump(&self, name: &str) -> Option<&[u8]> { self.check_num(name).map(|i| self.lump(i)) }
    pub fn len(&self, i: usize) -> usize { self.lumps[i].size }
}

#[inline]
pub fn rd_i16(b: &[u8], o: usize) -> i16 { i16::from_le_bytes([b[o], b[o + 1]]) }
#[inline]
pub fn rd_u16(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
#[inline]
pub fn rd_i32(b: &[u8], o: usize) -> i32 { i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
