//! Game files (chapter 03 §1).
use std::path::Path;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::sync::Arc<Vec<u8>>,
    pub start: usize,
    pub len: usize,
}

#[derive(Clone, Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    pub iwad_path: String,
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
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("can't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let fname = Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let base = fname.split('.').next().unwrap_or("").to_string();
            let len = data.len();
            self.lumps.push(Lump { name: name8(&base), data: std::sync::Arc::new(data), start: 0, len });
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let dir = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let arc = std::sync::Arc::new(data);
        for i in 0..n {
            let e = dir + i * 16;
            let d = &arc[e..e + 16];
            let start = i32::from_le_bytes(d[0..4].try_into().unwrap()) as usize;
            let len = i32::from_le_bytes(d[4..8].try_into().unwrap()) as usize;
            self.lumps.push(Lump { name: name_from_bytes(&d[8..16]), data: arc.clone(), start, len });
        }
        Ok(())
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        let n = name8(name);
        self.lumps.iter().rposition(|l| l.name == n)
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if l.start + l.len > l.data.len() {
            crate::fatal(&format!("lump {} extends past the end of the file", name_str(&l.name)));
        }
        &l.data[l.start..l.start + l.len]
    }
    pub fn lump_by_name(&self, name: &str) -> Option<&[u8]> {
        self.check_num(name).map(|i| self.lump(i))
    }
    pub fn lump_name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
}

#[inline]
pub fn rd16(b: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([b[o], b[o + 1]]) as i32
}
#[inline]
pub fn rdu16(b: &[u8], o: usize) -> i32 {
    u16::from_le_bytes([b[o], b[o + 1]]) as i32
}
#[inline]
pub fn rd32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
