//! WAD files and lumps (chapter 03 §1).
use std::collections::HashMap;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
    pub valid: bool,
}

impl Lump {
    pub fn bytes(&self) -> &[u8] {
        if !self.valid {
            crate::game::fatal(&format!("lump {} extends beyond the end of its file", self.name_str()));
        }
        &self.data[self.start..self.start + self.len]
    }
    pub fn name_str(&self) -> String {
        let end = self.name.iter().position(|&c| c == 0).unwrap_or(8);
        String::from_utf8_lossy(&self.name[..end]).to_string()
    }
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
    pub iwad_name: String,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        if c == 0 {
            break;
        }
        n[i] = c.to_ascii_uppercase();
    }
    n
}

pub fn name8_bytes(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(b.len()) {
        if b[i] == 0 {
            break;
        }
        n[i] = b[i].to_ascii_uppercase();
    }
    n
}

pub fn name_to_string(n: &[u8; 8]) -> String {
    let end = n.iter().position(|&c| c == 0).unwrap_or(8);
    String::from_utf8_lossy(&n[..end]).to_string()
}

impl Wad {
    pub fn new() -> Wad {
        Wad { lumps: Vec::new(), map: HashMap::new(), iwad_name: String::new() }
    }

    pub fn add_file(&mut self, path: &str, is_iwad: bool) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let len = data.len();
            self.push(Lump { name: name8(&stem), data: std::sync::Arc::new(data), start: 0, len, valid: true });
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD file", path));
        }
        let ident = &data[0..4];
        if ident != b"IWAD" && ident != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let numlumps = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let infotableofs = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if ident == b"PWAD" && numlumps > 4046 {
            return Err("PWAD has too many lumps".into());
        }
        let arc = std::sync::Arc::new(data);
        for i in 0..numlumps.max(0) as usize {
            let o = infotableofs + i * 16;
            if o + 16 > arc.len() {
                return Err(format!("{}: directory beyond end of file", path));
            }
            let filepos = i32::from_le_bytes(arc[o..o + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(arc[o + 4..o + 8].try_into().unwrap()).max(0) as usize;
            let name = name8_bytes(&arc[o + 8..o + 16]);
            let valid = filepos.checked_add(size).map(|e| e <= arc.len()).unwrap_or(false);
            self.push(Lump { name, data: arc.clone(), start: filepos, len: size, valid });
        }
        if is_iwad {
            self.iwad_name = path.to_string();
        }
        Ok(())
    }

    fn push(&mut self, l: Lump) {
        let idx = self.lumps.len();
        self.map.insert(l.name, idx);
        self.lumps.push(l);
    }

    /// Last lump with this name.
    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_num8(&self, name: &[u8; 8]) -> Option<usize> {
        let mut n = *name;
        for c in n.iter_mut() {
            *c = c.to_ascii_uppercase();
        }
        self.map.get(&n).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(i) => i,
            None => crate::game::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        self.lumps[i].bytes()
    }
    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }
    pub fn lump_len(&self, i: usize) -> usize {
        self.lumps[i].len
    }
}

#[inline]
pub fn rd_i16(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
pub fn rd_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
pub fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Default for Wad {
    fn default() -> Self {
        Wad::new()
    }
}
