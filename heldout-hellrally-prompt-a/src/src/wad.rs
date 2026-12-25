//! WAD file access.

use std::collections::HashMap;

pub struct Lump {
    pub name: String,
    pub data: Vec<u8>,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    index: HashMap<String, usize>,
    pub is_doom2: bool,
}

fn lump_name(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b.iter().take(8) {
        if c == 0 {
            break;
        }
        s.push((c as char).to_ascii_uppercase());
    }
    s
}

impl Wad {
    pub fn load(path: &str) -> Result<Wad, String> {
        let data = std::fs::read(path).map_err(|e| format!("cannot read {}: {}", path, e))?;
        if data.len() < 12 {
            return Err("wad too small".into());
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err("not a wad file".into());
        }
        let n = rd_i32(&data, 4) as usize;
        let off = rd_i32(&data, 8) as usize;
        let mut lumps = Vec::with_capacity(n);
        for i in 0..n {
            let p = off + i * 16;
            let pos = rd_i32(&data, p) as usize;
            let size = rd_i32(&data, p + 4) as usize;
            let name = lump_name(&data[p + 8..p + 16]);
            let end = (pos + size).min(data.len());
            let d = if pos <= end { data[pos..end].to_vec() } else { Vec::new() };
            lumps.push(Lump { name, data: d });
        }
        let mut index = HashMap::new();
        for (i, l) in lumps.iter().enumerate() {
            index.insert(l.name.clone(), i); // last one wins
        }
        let is_doom2 = index.contains_key("MAP01");
        Ok(Wad { lumps, index, is_doom2 })
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.index.get(&name.to_ascii_uppercase()).copied()
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.find(name).map(|i| &self.lumps[i].data[..])
    }

    /// Lumps between start and end markers (e.g. S_START/S_END), any nesting.
    pub fn range(&self, start: &[&str], end: &[&str]) -> Vec<usize> {
        let mut out = Vec::new();
        let mut inside = false;
        for (i, l) in self.lumps.iter().enumerate() {
            if start.contains(&l.name.as_str()) {
                inside = true;
                continue;
            }
            if end.contains(&l.name.as_str()) {
                inside = false;
                continue;
            }
            if inside && !l.data.is_empty() {
                out.push(i);
            }
        }
        out
    }
}

pub fn rd_i32(d: &[u8], p: usize) -> i32 {
    i32::from_le_bytes([d[p], d[p + 1], d[p + 2], d[p + 3]])
}
pub fn rd_i16(d: &[u8], p: usize) -> i16 {
    i16::from_le_bytes([d[p], d[p + 1]])
}
pub fn rd_u16(d: &[u8], p: usize) -> u16 {
    u16::from_le_bytes([d[p], d[p + 1]])
}
pub fn name8(d: &[u8], p: usize) -> String {
    lump_name(&d[p..p + 8])
}
