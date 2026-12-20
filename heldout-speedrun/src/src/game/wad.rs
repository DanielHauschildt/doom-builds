//! Game files and lumps (chapter 03 §1).
use std::fs;
use std::path::Path;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
    /// false if the file ends before the lump does
    pub complete: bool,
}

#[derive(Clone, Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8]) -> String {
    let mut s = String::new();
    for &c in n.iter().take(8) {
        if c == 0 {
            break;
        }
        s.push(c as char);
    }
    s
}

impl Wad {
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump
            let base = Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let len = data.len();
            self.lumps.push(Lump { name: name8(&stem), data: std::sync::Arc::new(data), start: 0, len, complete: true });
            return Ok(());
        }
        self.add_wad_bytes(data)
    }

    pub fn add_wad_bytes(&mut self, data: Vec<u8>) -> Result<(), String> {
        if data.len() < 12 {
            return Err("bad wad".into());
        }
        let id = &data[0..4];
        let is_pwad = id == b"PWAD";
        if id != b"IWAD" && !is_pwad {
            return Err("Wad file doesn't have IWAD or PWAD id".into());
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if is_pwad && n > 4046 {
            return Err("too many lumps in PWAD".into());
        }
        let arc = std::sync::Arc::new(data);
        for i in 0..n.max(0) as usize {
            let e = off + i * 16;
            if e + 16 > arc.len() {
                return Err("wad directory truncated".into());
            }
            let pos = i32::from_le_bytes(arc[e..e + 4].try_into().unwrap()) as usize;
            let len = i32::from_le_bytes(arc[e + 4..e + 8].try_into().unwrap()) as usize;
            let mut name = [0u8; 8];
            name.copy_from_slice(&arc[e + 8..e + 16]);
            // a zero byte ends the name
            let mut z = false;
            for c in name.iter_mut() {
                if *c == 0 {
                    z = true;
                }
                if z {
                    *c = 0;
                } else {
                    *c = c.to_ascii_uppercase();
                }
            }
            let complete = pos.checked_add(len).map(|e| e <= arc.len()).unwrap_or(false);
            self.lumps.push(Lump { name, data: arc.clone(), start: pos, len, complete });
        }
        Ok(())
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        let n = name8(name);
        (0..self.lumps.len()).rev().find(|&i| self.lumps[i].name == n)
    }

    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if !l.complete {
            crate::fatal(&format!("W_ReadLump: only read part of lump {}", name_str(&l.name)));
        }
        &l.data[l.start..l.start + l.len]
    }

    pub fn lump_len(&self, i: usize) -> usize {
        self.lumps[i].len
    }

    pub fn by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }

    pub fn opt(&self, name: &str) -> Option<&[u8]> {
        self.check_num(name).map(|i| self.lump(i))
    }

    pub fn name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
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
