// WAD files and lumps (spec chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub file: usize,
    pub offset: usize,
    pub size: usize,
}

pub struct Wad {
    pub files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
    pub iwad_name: String,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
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
        Wad { files: vec![], lumps: vec![], map: HashMap::new(), iwad_name: String::new() }
    }

    pub fn add_file(&mut self, path: &str, is_iwad: bool) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let fidx = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let size = data.len();
            self.files.push(data);
            self.lumps.push(Lump { name: name8(&stem), file: fidx, offset: 0, size });
            self.rebuild();
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD file", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let num = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let dir = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if id == b"PWAD" && num > 4046 {
            return Err(format!("{}: too many lumps in PWAD", path));
        }
        for i in 0..num {
            let e = dir + i * 16;
            if e + 16 > data.len() {
                break;
            }
            let off = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()) as usize;
            let name = name_from_bytes(&data[e + 8..e + 16]);
            self.lumps.push(Lump { name, file: fidx, offset: off, size });
        }
        self.files.push(data);
        if is_iwad {
            self.iwad_name = path.to_string();
        }
        self.rebuild();
        Ok(())
    }

    fn rebuild(&mut self) {
        self.map.clear();
        for (i, l) in self.lumps.iter().enumerate() {
            self.map.insert(l.name, i);
        }
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_num8(&self, name: &[u8; 8]) -> Option<usize> {
        self.map.get(name).copied()
    }

    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(n) => n,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn lump(&self, idx: usize) -> &[u8] {
        let l = &self.lumps[idx];
        let f = &self.files[l.file];
        if l.offset + l.size > f.len() {
            crate::fatal(&format!("W_ReadLump: only read part of lump {}", name_str(&l.name)));
        }
        &f[l.offset..l.offset + l.size]
    }

    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }
    pub fn lump_len(&self, idx: usize) -> usize { self.lumps[idx].size }
    pub fn num_lumps(&self) -> usize { self.lumps.len() }
}

#[inline]
pub fn rd_i16(b: &[u8], o: usize) -> i32 { i16::from_le_bytes([b[o], b[o + 1]]) as i32 }
#[inline]
pub fn rd_u16(b: &[u8], o: usize) -> i32 { u16::from_le_bytes([b[o], b[o + 1]]) as i32 }
#[inline]
pub fn rd_i32(b: &[u8], o: usize) -> i32 { i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
