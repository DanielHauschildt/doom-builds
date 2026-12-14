//! WAD container (spec chapter 03 §1).
use std::fs;

pub struct Lump {
    pub name: [u8; 8],
    pub pos: usize,
    pub size: usize,
    pub file: usize,
}

pub struct Wad {
    pub files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut k = [0u8; 8];
    for (i, b) in s.bytes().take(8).enumerate() {
        if b == 0 {
            break;
        }
        k[i] = b.to_ascii_uppercase();
    }
    k
}

pub fn name_str(n: &[u8]) -> String {
    let end = n.iter().position(|&c| c == 0).unwrap_or(n.len());
    String::from_utf8_lossy(&n[..end]).to_string()
}

impl Wad {
    pub fn new() -> Wad {
        Wad { files: Vec::new(), lumps: Vec::new() }
    }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = fs::read(path).map_err(|e| format!("can't read {}: {}", path, e))?;
        let fi = self.files.len();
        if !path.to_ascii_lowercase().ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_stem().unwrap().to_string_lossy().to_string();
            self.lumps.push(Lump { name: name8(&base), pos: 0, size: data.len(), file: fi });
            self.files.push(data);
            return Ok(());
        }
        if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let rd = |o: usize| i32::from_le_bytes([data[o], data[o + 1], data[o + 2], data[o + 3]]);
        let num = rd(4) as usize;
        let ofs = rd(8) as usize;
        for i in 0..num {
            let e = ofs + i * 16;
            let pos = rd(e) as usize;
            let size = rd(e + 4) as usize;
            let mut name = [0u8; 8];
            name.copy_from_slice(&data[e + 8..e + 16]);
            if let Some(z) = name.iter().position(|&c| c == 0) {
                for c in name.iter_mut().skip(z) {
                    *c = 0;
                }
            }
            self.lumps.push(Lump { name, pos, size, file: fi });
        }
        self.files.push(data);
        Ok(())
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        let key = name8(name);
        (0..self.lumps.len()).rev().find(|&i| self.lumps[i].name == key)
    }
    pub fn get_num(&self, name: &str) -> usize {
        self.check_num(name).unwrap_or_else(|| panic!("W_GetNumForName: {} not found!", name))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        &self.files[l.file][l.pos..l.pos + l.size]
    }
    /// Lump data followed by the rest of its WAD file (for out-of-lump reads).
    pub fn data_ext(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        &self.files[l.file][l.pos..]
    }
    pub fn len(&self, n: usize) -> usize {
        self.lumps[n].size
    }
    pub fn by_name(&self, name: &str) -> &[u8] {
        self.data(self.get_num(name))
    }
}

#[inline]
pub fn rd16(d: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}
#[inline]
pub fn rdu16(d: &[u8], o: usize) -> u32 {
    u16::from_le_bytes([d[o], d[o + 1]]) as u32
}
#[inline]
pub fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
