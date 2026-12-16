//! Game files (spec chapter 03 section 1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    file: usize,
    pos: i32,
    pub size: i32,
}

#[derive(Default)]
pub struct Wad {
    files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
    index: HashMap<[u8; 8], usize>,
}

pub fn name8(s: &str) -> [u8; 8] {
    name8b(s.as_bytes())
}
pub fn name8b(s: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.iter().take(8).enumerate() {
        if *c == 0 {
            break;
        }
        n[i] = c.to_ascii_uppercase();
    }
    n
}
pub fn rd16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
pub fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Wad {
    pub fn add_file(&mut self, path: &str) -> bool {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!(" couldn't open {}", path);
                return false;
            }
        };
        let fi = self.files.len();
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = path.rsplit('/').next().unwrap();
            let base = base.split('.').next().unwrap();
            self.push(Lump { name: name8(base), file: fi, pos: 0, size: data.len() as i32 });
            self.files.push(data);
            return true;
        }
        if data.len() < 12 || (&data[..4] != b"IWAD" && &data[..4] != b"PWAD") {
            crate::fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = rd32(&data, 4);
        if &data[..4] == b"PWAD" && n > 4046 {
            crate::fatal(&format!("'{}' has more than 4046 lumps", path));
        }
        let ofs = rd32(&data, 8) as usize;
        if n < 0 || ofs + n as usize * 16 > data.len() {
            crate::fatal(&format!("{}: directory is outside the file", path));
        }
        for i in 0..n as usize {
            let e = ofs + i * 16;
            let l = Lump { name: name8b(&data[e + 8..e + 16]), file: fi, pos: rd32(&data, e), size: rd32(&data, e + 4) };
            self.push(l);
        }
        self.files.push(data);
        true
    }
    /// true if files were added to the game file
    pub fn added(&self) -> bool {
        self.files.len() > 1
    }
    fn push(&mut self, l: Lump) {
        self.index.insert(l.name, self.lumps.len());
        self.lumps.push(l);
    }
    /// Last lump with this name.
    pub fn find(&self, name: &str) -> Option<usize> {
        self.index.get(&name8(name)).copied()
    }
    pub fn find8(&self, name: &[u8]) -> Option<usize> {
        self.index.get(&name8b(name)).copied()
    }
    pub fn get(&self, name: &str) -> usize {
        self.find(name).unwrap_or_else(|| crate::fatal(&format!("W_GetNumForName: {} not found!", name)))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        if l.size <= 0 {
            return &[];
        }
        let (a, b) = (l.pos as usize, l.pos as usize + l.size as usize);
        match self.files[l.file].get(a..b) {
            Some(d) => d,
            None => crate::fatal(&format!("W_ReadLump: file ends before lump {}", n)),
        }
    }
    pub fn lump(&self, name: &str) -> &[u8] {
        self.data(self.get(name))
    }
}
