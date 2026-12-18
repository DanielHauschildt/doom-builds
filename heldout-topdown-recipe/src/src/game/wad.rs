//! Game files (chapter 03 §1).
use std::collections::HashMap;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
}

impl Lump {
    pub fn name_str(&self) -> String {
        name_to_string(&self.name)
    }
}

pub fn name_to_string(n: &[u8]) -> String {
    let mut s = String::new();
    for &c in n.iter().take(8) {
        if c == 0 {
            break;
        }
        s.push(c as char);
    }
    s
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
    }
    n
}

/// Normalizes an 8-byte name field: upper case, stops at the first zero.
pub fn norm_name(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(raw.len()) {
        if raw[i] == 0 {
            break;
        }
        n[i] = raw[i].to_ascii_uppercase();
    }
    n
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
    /// name of the IWAD file, without folders
    pub iwad_name: String,
}

pub fn rd_i16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
pub fn rd_u16(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
pub fn rd_i32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Wad {
    pub fn new() -> Self {
        Wad { lumps: Vec::new(), map: HashMap::new(), iwad_name: String::new() }
    }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // a single lump
            let base = std::path::Path::new(path)
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();
            let stem = base.split('.').next().unwrap_or("").to_string();
            self.push(name8(&stem), data);
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD file", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = rd_i32(&data, 4);
        let dir = rd_i32(&data, 8) as usize;
        if id == b"PWAD" && n > 4046 {
            return Err(format!("{} has too many lumps", path));
        }
        for i in 0..n.max(0) as usize {
            let o = dir + i * 16;
            if o + 16 > data.len() {
                return Err(format!("{}: directory runs past the end", path));
            }
            let pos = rd_i32(&data, o) as usize;
            let len = rd_i32(&data, o + 4) as usize;
            let name = norm_name(&data[o + 8..o + 16]);
            let end = (pos + len).min(data.len());
            let ld = if pos <= data.len() { data[pos.min(end)..end].to_vec() } else { Vec::new() };
            self.push(name, ld);
        }
        Ok(())
    }

    fn push(&mut self, name: [u8; 8], data: Vec<u8>) {
        let idx = self.lumps.len();
        self.lumps.push(Lump { name, data: std::sync::Arc::new(data) });
        self.map.insert(name, idx);
    }

    /// Adds a lump from memory (a recording loaded with -playdemo).
    pub fn add_lump(&mut self, name: &str, data: Vec<u8>) {
        self.push(name8(name), data);
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_raw(&self, name: &[u8]) -> Option<usize> {
        self.map.get(&norm_name(name)).copied()
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.check(name).map(|i| &self.lumps[i].data[..])
    }
    pub fn data(&self, idx: usize) -> &[u8] {
        &self.lumps[idx].data[..]
    }
    pub fn len(&self) -> usize {
        self.lumps.len()
    }
}
