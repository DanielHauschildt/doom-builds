//! WAD file access.
use std::collections::HashMap;

pub struct Lump {
    pub name: String,
    pub data: Vec<u8>,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<String, usize>,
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

impl Wad {
    pub fn load(path: &str) -> Result<Wad, String> {
        let f = std::fs::read(path).map_err(|e| format!("couldn't read {}: {}", path, e))?;
        if f.len() < 12 || (&f[0..4] != b"IWAD" && &f[0..4] != b"PWAD") {
            return Err(format!("{} isn't a WAD file", path));
        }
        let n = i32::from_le_bytes(f[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(f[8..12].try_into().unwrap()) as usize;
        let mut lumps = Vec::with_capacity(n);
        let mut map = HashMap::new();
        for i in 0..n {
            let e = &f[off + 16 * i..off + 16 * i + 16];
            let o = i32::from_le_bytes(e[0..4].try_into().unwrap()) as usize;
            let s = i32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
            let name = name8(&e[8..16]);
            let data = if s > 0 && o + s <= f.len() { f[o..o + s].to_vec() } else { Vec::new() };
            map.insert(name.clone(), i); // last one wins
            lumps.push(Lump { name, data });
        }
        Ok(Wad { lumps, map })
    }
    pub fn find(&self, name: &str) -> Option<usize> {
        self.map.get(&name.to_ascii_uppercase()).copied()
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.find(name).map(|i| &self.lumps[i].data[..])
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        &self.lumps[i].data
    }
    /// Lumps between two markers (exclusive), e.g. F_START..F_END
    pub fn range(&self, start: &str, end: &str) -> Vec<usize> {
        let mut out = Vec::new();
        let mut inside = false;
        for (i, l) in self.lumps.iter().enumerate() {
            if l.name == start || l.name == start.replacen('_', "", 1) || (start.len() == 7 && l.name == format!("{}{}", &start[..1], &start[1..])) {
                inside = true;
                continue;
            }
            if l.name == end || l.name == end.replacen('_', "", 1) {
                inside = false;
                continue;
            }
            if inside && !l.name.ends_with("_START") && !l.name.ends_with("_END") {
                out.push(i);
            }
        }
        out
    }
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
