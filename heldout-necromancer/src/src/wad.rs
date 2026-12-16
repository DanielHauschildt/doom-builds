//! WAD container (spec ch03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    file: usize,
    pos: usize,
    pub size: usize,
}

#[derive(Default)]
pub struct Wad {
    files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
    index: HashMap<[u8; 8], usize>,
}

pub fn rd16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
pub fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

/// NUL-padded 8-byte name; bytes after the first NUL are forced to 0.
pub fn name8(s: &[u8], upper: bool) -> [u8; 8] {
    let mut k = [0u8; 8];
    for (d, &c) in k.iter_mut().zip(s) {
        if c == 0 {
            break;
        }
        *d = if upper { c.to_ascii_uppercase() } else { c };
    }
    k
}

impl Wad {
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {path}: {e}"))?;
        let file = self.files.len();
        let is_wad = path.len() >= 3 && path.to_ascii_lowercase().ends_with("wad");
        if !is_wad {
            let base = path.rsplit('/').next().unwrap_or(path);
            let base = base.split('.').next().unwrap_or(base);
            if base.len() > 8 {
                return Err(format!("Filename base of {path} >8 chars"));
            }
            self.lumps.push(Lump { name: name8(base.as_bytes(), true), file, pos: 0, size: data.len() });
        } else {
            if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
                return Err(format!("Wad file {path} doesn't have IWAD or PWAD id"));
            }
            let n = rd32(&data, 4) as usize;
            let ofs = rd32(&data, 8) as usize;
            if ofs.saturating_add(n.saturating_mul(16)) > data.len() {
                return Err(format!("Wad file {path}: bad directory"));
            }
            for i in 0..n {
                let e = ofs + i * 16;
                let (pos, size) = (rd32(&data, e) as usize, rd32(&data, e + 4) as usize);
                if size > 0 && pos.saturating_add(size) > data.len() {
                    return Err(format!("Wad file {path}: lump {i} out of range"));
                }
                self.lumps.push(Lump { name: name8(&data[e + 8..e + 16], false), file, pos, size });
            }
        }
        self.files.push(data);
        self.index = self.lumps.iter().enumerate().map(|(i, l)| (l.name, i)).collect();
        Ok(())
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.check8(name.as_bytes())
    }
    pub fn check8(&self, name: &[u8]) -> Option<usize> {
        self.index.get(&name8(name, true)).copied()
    }
    pub fn get(&self, name: &str) -> usize {
        self.check(name).unwrap_or_else(|| panic!("W_GetNumForName: {name} not found!"))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        if l.size == 0 {
            return &[];
        }
        &self.files[l.file][l.pos..l.pos + l.size]
    }
    pub fn by_name(&self, name: &str) -> &[u8] {
        self.data(self.get(name))
    }
}
