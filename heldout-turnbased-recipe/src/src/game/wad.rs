//! Game files and lumps (chapter 03 §1).

use super::fatal;

pub struct Lump {
    pub name: [u8; 8],
    pub file: usize,
    pub offset: usize,
    pub size: usize,
}

pub struct Wad {
    pub files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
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

pub fn rd16(b: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([b[o], b[o + 1]]) as i32
}
pub fn rdu16(b: &[u8], o: usize) -> i32 {
    u16::from_le_bytes([b[o], b[o + 1]]) as i32
}
pub fn rd32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Wad {
    pub fn new() -> Wad {
        Wad { files: Vec::new(), lumps: Vec::new() }
    }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let fi = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // A single lump.
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let size = data.len();
            self.files.push(data);
            self.lumps.push(Lump { name: name8(&stem), file: fi, offset: 0, size });
            return Ok(());
        }
        if data.len() < 12 {
            fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let num = rd32(&data, 4);
        let dir = rd32(&data, 8) as usize;
        if id == b"PWAD" && num > 4046 {
            fatal("Wad file has too many lumps");
        }
        for i in 0..num.max(0) as usize {
            let o = dir + i * 16;
            if o + 16 > data.len() {
                break;
            }
            let pos = rd32(&data, o) as usize;
            let size = rd32(&data, o + 4) as usize;
            self.lumps.push(Lump { name: name_from_bytes(&data[o + 8..o + 16]), file: fi, offset: pos, size });
        }
        self.files.push(data);
        Ok(())
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        let n = name8(name);
        self.check_num8(&n)
    }

    pub fn check_num8(&self, n: &[u8; 8]) -> Option<usize> {
        (0..self.lumps.len()).rev().find(|&i| &self.lumps[i].name == n)
    }

    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(i) => i,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        if l.offset + l.size > f.len() {
            fatal(&format!("W_ReadLump: only read part of lump {}", name_str(&l.name)));
        }
        &f[l.offset..l.offset + l.size]
    }

    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }

    pub fn lump_name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
}
