//! Game files (chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
}

#[derive(Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    index: HashMap<[u8; 8], usize>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, b) in s.bytes().take(8).enumerate() {
        n[i] = b.to_ascii_uppercase();
    }
    n
}

fn norm(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8 {
        if i >= raw.len() || raw[i] == 0 {
            break;
        }
        n[i] = raw[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect()
}

impl Wad {
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let base = base.split('.').next().unwrap_or("").to_string();
            self.push(name8(&base), data);
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let rd = |o: usize| i32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
        let n = rd(4) as usize;
        let dir = rd(8) as usize;
        if id == b"PWAD" && n > 4046 {
            return Err("PWAD with too many lumps".into());
        }
        for i in 0..n {
            let e = dir + i * 16;
            let off = rd(e) as usize;
            let len = rd(e + 4) as usize;
            let name = norm(&data[e + 8..e + 16]);
            let d = if off + len <= data.len() { data[off..off + len].to_vec() } else { Vec::new() };
            self.push(name, d);
        }
        Ok(())
    }

    pub fn push(&mut self, name: [u8; 8], data: Vec<u8>) {
        self.index.insert(name, self.lumps.len());
        self.lumps.push(Lump { name, data: std::sync::Arc::new(data) });
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.index.get(&name8(name)).copied()
    }
    pub fn find8(&self, raw: &[u8]) -> Option<usize> {
        self.index.get(&norm(raw)).copied()
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.find(name).map(|i| &self.lumps[i].data[..])
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        &self.lumps[i].data[..]
    }
    pub fn name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
}

#[inline]
pub fn i16le(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
#[inline]
pub fn u16le(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
#[inline]
pub fn i32le(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
