//! Game files (chapter 03 §1).
use std::collections::HashMap;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
}

impl Lump {
    pub fn bytes(&self) -> &[u8] {
        let end = (self.start + self.len).min(self.data.len());
        &self.data[self.start.min(end)..end]
    }
    pub fn name_str(&self) -> String {
        let n = self.name.iter().position(|&c| c == 0).unwrap_or(8);
        String::from_utf8_lossy(&self.name[..n]).to_string()
    }
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
    pub iwad_name: String,
}

pub fn upper_name(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        if c == 0 {
            break;
        }
        n[i] = c.to_ascii_uppercase();
    }
    n
}

fn norm_raw(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(raw.len()) {
        if raw[i] == 0 {
            break;
        }
        n[i] = raw[i].to_ascii_uppercase();
    }
    n
}

impl Wad {
    pub fn new() -> Wad {
        Wad { lumps: Vec::new(), map: HashMap::new(), iwad_name: String::new() }
    }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem = base.split('.').next().unwrap_or("").to_string();
            let len = data.len();
            self.push(Lump { name: upper_name(&stem), data: std::sync::Arc::new(data), start: 0, len });
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is too short", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if id == b"PWAD" && n > 4046 {
            return Err("PWAD with too many lumps".into());
        }
        let arc = std::sync::Arc::new(data);
        for i in 0..n.max(0) as usize {
            let e = off + i * 16;
            if e + 16 > arc.len() {
                return Err(format!("{}: bad directory", path));
            }
            let pos = i32::from_le_bytes(arc[e..e + 4].try_into().unwrap()) as usize;
            let len = i32::from_le_bytes(arc[e + 4..e + 8].try_into().unwrap()).max(0) as usize;
            let name = norm_raw(&arc[e + 8..e + 16]);
            self.push(Lump { name, data: arc.clone(), start: pos, len });
        }
        Ok(())
    }

    pub fn add_lump_data(&mut self, name: &str, data: Vec<u8>) {
        let len = data.len();
        self.push(Lump { name: upper_name(name), data: std::sync::Arc::new(data), start: 0, len });
    }

    fn push(&mut self, l: Lump) {
        let idx = self.lumps.len();
        self.map.insert(l.name, idx);
        self.lumps.push(l);
    }

    /// Last lump with this name.
    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&upper_name(name)).copied()
    }

    pub fn num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(n) => n,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        self.lumps[i].bytes()
    }

    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.check_num(name).map(|i| self.lump(i))
    }

    pub fn first_index_named(&self, name: &str) -> Option<usize> {
        let n = upper_name(name);
        self.lumps.iter().position(|l| l.name == n)
    }
}

pub fn rd_i16(b: &[u8], o: usize) -> i16 {
    if o + 2 > b.len() {
        return 0;
    }
    i16::from_le_bytes([b[o], b[o + 1]])
}
pub fn rd_u16(b: &[u8], o: usize) -> u16 {
    if o + 2 > b.len() {
        return 0;
    }
    u16::from_le_bytes([b[o], b[o + 1]])
}
pub fn rd_i32(b: &[u8], o: usize) -> i32 {
    if o + 4 > b.len() {
        return 0;
    }
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
pub fn name8(b: &[u8], o: usize) -> [u8; 8] {
    if o + 8 > b.len() {
        return [0; 8];
    }
    norm_raw(&b[o..o + 8])
}
pub fn name_to_string(n: &[u8; 8]) -> String {
    let l = n.iter().position(|&c| c == 0).unwrap_or(8);
    String::from_utf8_lossy(&n[..l]).to_string()
}
