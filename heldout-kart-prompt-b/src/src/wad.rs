//! WAD file access.
use std::collections::HashMap;

pub struct Lump {
    pub name: String,
    pub data: Vec<u8>,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    index: HashMap<String, usize>,
}

pub fn name8(b: &[u8]) -> String {
    let mut s = String::new();
    for &c in b.iter().take(8) {
        if c == 0 {
            break;
        }
        s.push((c as char).to_ascii_uppercase());
    }
    s
}

pub fn rd16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
pub fn rdu16(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
pub fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Wad {
    pub fn load(path: &str) -> Result<Wad, String> {
        let d = std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?;
        Self::from_bytes(d)
    }
    pub fn from_bytes(d: Vec<u8>) -> Result<Wad, String> {
        if d.len() < 12 || (&d[0..4] != b"IWAD" && &d[0..4] != b"PWAD") {
            return Err("not a WAD file".into());
        }
        let n = rd32(&d, 4) as usize;
        let off = rd32(&d, 8) as usize;
        let mut lumps = Vec::with_capacity(n);
        let mut index = HashMap::new();
        for i in 0..n {
            let e = off + i * 16;
            let lo = rd32(&d, e) as usize;
            let ls = rd32(&d, e + 4) as usize;
            let name = name8(&d[e + 8..e + 16]);
            let data = if ls > 0 && lo + ls <= d.len() { d[lo..lo + ls].to_vec() } else { Vec::new() };
            index.insert(name.clone(), i); // later lumps override earlier ones
            lumps.push(Lump { name, data });
        }
        Ok(Wad { lumps, index })
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.index.get(&name.to_ascii_uppercase()).copied()
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.find(name).map(|i| &self.lumps[i].data[..])
    }
    /// Lumps between two markers (exclusive), e.g. F_START/F_END.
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
