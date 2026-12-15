//! WAD container (spec/03 section 1).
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
    index: std::collections::HashMap<[u8; 8], usize>,
}

pub fn i16le(b: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([b[o], b[o + 1]]) as i32
}
pub fn u16le(b: &[u8], o: usize) -> usize {
    u16::from_le_bytes([b[o], b[o + 1]]) as usize
}
pub fn i32le(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

/// 8-byte NUL padded name (everything after the first NUL is zero).
pub fn name8(s: &[u8]) -> [u8; 8] {
    let mut k = [0u8; 8];
    for i in 0..8.min(s.len()) {
        if s[i] == 0 {
            break;
        }
        k[i] = s[i];
    }
    k
}

impl Wad {
    /// Adds a file; names loaded last win.
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let first = self.lumps.len();
        self.read_file(path)?;
        for i in first..self.lumps.len() {
            self.index.insert(self.lumps[i].name, i);
        }
        Ok(())
    }

    /// Adds an in-memory lump (a demo file given on the command line).
    pub fn add_lump(&mut self, name: &str, data: Vec<u8>) {
        let name = name8(name.as_bytes());
        self.index.insert(name, self.lumps.len());
        self.lumps.push(Lump { name, file: self.files.len(), pos: 0, size: data.len() });
        self.files.push(data);
    }

    fn read_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {path}: {e}"))?;
        let file = self.files.len();
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_stem().unwrap_or_default().to_string_lossy().to_ascii_uppercase();
            if base.len() > 8 {
                return Err(format!("Filename base of {path} >8 chars"));
            }
            self.lumps.push(Lump { name: name8(base.as_bytes()), file, pos: 0, size: data.len() });
            self.files.push(data);
            return Ok(());
        }
        if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
            return Err(format!("Wad file {path} doesn't have IWAD or PWAD id"));
        }
        let n = i32le(&data, 4) as usize;
        let o = i32le(&data, 8) as usize;
        if n.checked_mul(16).and_then(|l| l.checked_add(o)).map_or(true, |e| e > data.len()) {
            return Err(format!("{path}: bad directory"));
        }
        for i in 0..n {
            let e = &data[o + i * 16..o + i * 16 + 16];
            let (pos, size) = (i32le(e, 0) as u32 as usize, i32le(e, 4) as u32 as usize);
            if size > 0 && pos + size > data.len() {
                return Err(format!("{path}: lump {i} outside the file"));
            }
            self.lumps.push(Lump { name: name8(&e[8..16]), file, pos: if size == 0 { 0 } else { pos }, size });
        }
        self.files.push(data);
        Ok(())
    }

    pub fn check8(&self, key: &[u8; 8]) -> Option<usize> {
        let mut k = *key;
        k.make_ascii_uppercase();
        self.index.get(&k).copied()
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.check8(&name8(name.as_bytes()))
    }
    pub fn num(&self, name: &str) -> usize {
        self.check(name).unwrap_or_else(|| panic!("W_GetNumForName: {name} not found!"))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        &self.files[l.file][l.pos..l.pos + l.size]
    }
    pub fn get(&self, name: &str) -> &[u8] {
        self.data(self.num(name))
    }
}
