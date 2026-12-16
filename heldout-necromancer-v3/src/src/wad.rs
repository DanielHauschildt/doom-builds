//! WAD files (spec 03 §1).
pub struct Lump { pub name: [u8; 8], pub file: usize, pub pos: usize, pub size: usize }
pub struct Wad { files: Vec<Vec<u8>>, pub lumps: Vec<Lump>, index: std::collections::HashMap<[u8; 8], usize> }

pub fn rd_i16(d: &[u8], o: usize) -> i32 { i16::from_le_bytes([d[o], d[o + 1]]) as i32 }
pub fn rd_u16(d: &[u8], o: usize) -> i32 { u16::from_le_bytes([d[o], d[o + 1]]) as i32 }
pub fn rd_i32(d: &[u8], o: usize) -> i32 { i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
/// 8-byte name: everything after the first NUL is zeroed.
pub fn name8(s: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, &c) in s.iter().take(8).enumerate() {
        if c == 0 { break; }
        n[i] = c;
    }
    n
}
pub fn name_str(n: &[u8]) -> String { n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect() }

impl Wad {
    pub fn new() -> Wad { Wad { files: vec![], lumps: vec![], index: Default::default() } }
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let f = self.files.len();
        if path.len() >= 3 && path[path.len() - 3..].eq_ignore_ascii_case("wad") {
            if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
                return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
            }
            let n = rd_i32(&data, 4) as usize;
            let ofs = rd_i32(&data, 8) as usize;
            if ofs + n * 16 > data.len() { return Err(format!("{}: truncated directory", path)); }
            for i in 0..n {
                let o = ofs + i * 16;
                let (pos, size) = (rd_i32(&data, o) as usize, rd_i32(&data, o + 4) as usize);
                if size > 0 && pos.saturating_add(size) > data.len() { return Err(format!("{}: lump {} out of file", path, i)); }
                self.lumps.push(Lump { name: name8(&data[o + 8..o + 16]), file: f, pos, size });
            }
        } else {
            let base = std::path::Path::new(path).file_stem().and_then(|s| s.to_str()).unwrap_or("").to_uppercase();
            if base.len() > 8 { return Err(format!("Filename base of {} >8 chars", path)); }
            self.lumps.push(Lump { name: name8(base.as_bytes()), file: f, pos: 0, size: data.len() });
        }
        self.files.push(data);
        self.index = self.lumps.iter().enumerate().map(|(i, l)| (l.name, i)).collect();
        Ok(())
    }
    /// Append an in-memory lump (used for demo files).
    pub fn add_lump(&mut self, name: &str, data: Vec<u8>) {
        let name = name8(name.as_bytes());
        self.index.insert(name, self.lumps.len());
        self.lumps.push(Lump { name, file: self.files.len(), pos: 0, size: data.len() });
        self.files.push(data);
    }
    pub fn check_num(&self, name: &str) -> Option<usize> { self.check_num8(name.as_bytes()) }
    pub fn check_num8(&self, name: &[u8]) -> Option<usize> {
        let mut k = name8(name);
        k.make_ascii_uppercase();
        self.index.get(&k).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        self.check_num(name).unwrap_or_else(|| panic!("W_GetNumForName: {} not found!", name))
    }
    pub fn data(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        if l.size == 0 { return &[]; }
        &self.files[l.file][l.pos..l.pos + l.size]
    }
    pub fn lump(&self, name: &str) -> &[u8] { self.data(self.get_num(name)) }
}
