//! Game files (chapter 03 §1).
#![allow(dead_code)]
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
    pub bad: bool,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
    pub iwad_lump_count: usize,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, b) in s.bytes().take(8).enumerate() {
        n[i] = b.to_ascii_uppercase();
    }
    n
}

pub fn name_from_bytes(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(b.len()) {
        if b[i] == 0 {
            break;
        }
        n[i] = b[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

impl Wad {
    pub fn new() -> Wad {
        Wad { lumps: Vec::new(), map: HashMap::new(), iwad_lump_count: 0 }
    }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let len = bytes.len();
            let data = std::sync::Arc::new(bytes);
            self.push(Lump { name: name8(&stem), data, start: 0, len, bad: false });
            return Ok(());
        }
        if bytes.len() < 12 {
            return Err(format!("{} is not a WAD file", path));
        }
        let ident = &bytes[0..4];
        let is_pwad = ident == b"PWAD";
        if ident != b"IWAD" && !is_pwad {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let num = i32::from_le_bytes(bytes[4..8].try_into().unwrap());
        let ofs = i32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize;
        if is_pwad && num > 4046 {
            return Err(format!("{}: too many lumps in PWAD", path));
        }
        let data = std::sync::Arc::new(bytes);
        for i in 0..num.max(0) as usize {
            let e = ofs + i * 16;
            if e + 16 > data.len() {
                break;
            }
            let fpos = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()).max(0) as usize;
            let name = name_from_bytes(&data[e + 8..e + 16]);
            let bad = fpos.checked_add(size).map(|end| end > data.len()).unwrap_or(true);
            self.push(Lump { name, data: data.clone(), start: fpos, len: size, bad });
        }
        Ok(())
    }

    fn push(&mut self, l: Lump) {
        let idx = self.lumps.len();
        self.map.insert(l.name, idx);
        self.lumps.push(l);
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }

    pub fn num_for_name(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(n) => n,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if l.bad {
            crate::fatal(&format!("W_ReadLump: lump {} past end of file", name_str(&l.name)));
        }
        &l.data[l.start..l.start + l.len]
    }

    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.num_for_name(name))
    }

    pub fn try_lump(&self, name: &str) -> Option<&[u8]> {
        self.check_num(name).map(|i| self.lump(i))
    }

    pub fn name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
}

pub fn rd_i16(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}
pub fn rd_u16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
pub fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
