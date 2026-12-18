//! Game files (chapter 03 §1).
use std::sync::Arc;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: Arc<Vec<u8>>, // padded data: real length in `len`, followed by zeros
    pub len: usize,
}

pub const LUMP_PAD: usize = 1024;

#[derive(Default, Clone)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    pub iwad_name: String,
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
        let data = std::fs::read(path).map_err(|e| format!("couldn't read {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let stem = base.split('.').next().unwrap_or("").to_string();
            let mut d = data.clone();
            let len = d.len();
            d.resize(len + LUMP_PAD, 0);
            self.lumps.push(Lump { name: name8(&stem), data: Arc::new(d), len });
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD", path));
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
        for i in 0..n.max(0) as usize {
            let e = off + i * 16;
            if e + 16 > data.len() {
                return Err("truncated WAD directory".into());
            }
            let lo = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let ll = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()) as usize;
            let name = name_from_bytes(&data[e + 8..e + 16]);
            let end = (lo + ll).min(data.len());
            let mut d = if lo <= data.len() { data[lo..end].to_vec() } else { vec![] };
            let len = ll;
            d.resize(len + LUMP_PAD, 0);
            self.lumps.push(Lump { name, data: Arc::new(d), len });
        }
        Ok(())
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        let n = name8(name);
        self.check_num8(&n)
    }
    pub fn check_num8(&self, n: &[u8; 8]) -> Option<usize> {
        for i in (0..self.lumps.len()).rev() {
            if &self.lumps[i].name == n {
                return Some(i);
            }
        }
        None
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        &l.data[..l.len]
    }
    pub fn lump_padded(&self, i: usize) -> &Arc<Vec<u8>> {
        &self.lumps[i].data
    }
    pub fn by_name(&self, name: &str) -> &[u8] {
        let i = self.get_num(name);
        self.lump(i)
    }
}

#[inline]
pub fn rd16(b: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
pub fn rdu16(b: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([b[o], b[o + 1]])
}
#[inline]
pub fn rd32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
