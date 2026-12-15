//! WAD container (spec/03 §1).
use crate::fixed::fatal;

pub struct Lump {
    pub name: [u8; 8],
    data: std::ops::Range<usize>,
    file: usize,
}
#[derive(Default)]
pub struct Wad {
    files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
    index: std::collections::HashMap<[u8; 8], i32>,
}
pub fn name8(s: &[u8]) -> [u8; 8] {
    let mut r = [0; 8];
    for (d, &c) in r.iter_mut().zip(s.iter().take(8)) {
        if c == 0 {
            break;
        }
        *d = c;
    }
    r
}
pub fn i16at(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
pub fn i32at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
impl Wad {
    pub fn add_file(&mut self, path: &str) {
        let d = std::fs::read(path).unwrap_or_else(|e| fatal(&format!("couldn't open {path}: {e}")));
        let file = self.files.len();
        if !path.to_ascii_lowercase().ends_with("wad") {
            let stem = std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().to_ascii_uppercase()).unwrap_or_default();
            if stem.len() > 8 {
                fatal(&format!("Filename base of {path} >8 chars"));
            }
            self.push(name8(stem.as_bytes()), 0..d.len(), file);
        } else {
            if d.len() < 12 || (&d[0..4] != b"IWAD" && &d[0..4] != b"PWAD") {
                fatal(&format!("Wad file {path} doesn't have IWAD or PWAD id"));
            }
            let n = i32at(&d, 4) as usize;
            let ofs = i32at(&d, 8) as usize;
            for i in 0..n {
                let e = ofs + i * 16;
                let Some(ent) = d.get(e..e + 16) else { fatal("bad WAD directory") };
                let (pos, size) = (i32at(ent, 0) as usize, i32at(ent, 4) as usize);
                let range = if size == 0 { 0..0 } else { pos..pos + size };
                if range.end > d.len() {
                    fatal("WAD lump past end of file");
                }
                self.push(name8(&ent[8..16]), range, file);
            }
        }
        self.files.push(d);
    }
    fn push(&mut self, name: [u8; 8], data: std::ops::Range<usize>, file: usize) {
        self.index.insert(name, self.lumps.len() as i32); // last one wins
        self.lumps.push(Lump { name, data, file });
    }
    pub fn check(&self, name: &str) -> i32 {
        self.check8(name.as_bytes())
    }
    /// Query is upper-cased, stored names are compared exactly; last lump wins.
    pub fn check8(&self, name: &[u8]) -> i32 {
        let mut k = name8(name);
        k.make_ascii_uppercase();
        self.index.get(&k).copied().unwrap_or(-1)
    }
    pub fn get(&self, name: &str) -> usize {
        match self.check(name) {
            -1 => fatal(&format!("W_GetNumForName: {name} not found!")),
            n => n as usize,
        }
    }
    pub fn data(&self, n: usize) -> &[u8] {
        match self.lumps.get(n) {
            Some(l) => &self.files[l.file][l.data.clone()],
            None => fatal(&format!("W_ReadLump: {n} >= numlumps")),
        }
    }
    pub fn lump(&self, name: &str) -> &[u8] {
        self.data(self.get(name))
    }
}
