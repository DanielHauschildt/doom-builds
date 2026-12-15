//! IWAD access.
use std::collections::HashMap;

pub struct Lump {
    pub name: String,
    pos: usize,
    len: usize,
}

pub struct Wad {
    data: Vec<u8>,
    pub lumps: Vec<Lump>,
    index: HashMap<String, usize>,
}

impl Wad {
    pub fn open(path: &str) -> Result<Wad, String> {
        let data = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
            return Err(format!("{path}: not a WAD file"));
        }
        let n = i32at(&data, 4) as usize;
        let ofs = i32at(&data, 8) as usize;
        if ofs + n * 16 > data.len() {
            return Err(format!("{path}: bad lump directory"));
        }
        let mut lumps = Vec::with_capacity(n);
        let mut index = HashMap::new();
        for i in 0..n {
            let e = ofs + i * 16;
            let name = name8(&data[e + 8..e + 16]);
            let (pos, len) = (i32at(&data, e) as usize, i32at(&data, e + 4) as usize);
            if len > 0 && pos + len > data.len() {
                return Err(format!("{path}: lump {name} out of file"));
            }
            index.insert(name.clone(), i); // later lumps override earlier ones
            lumps.push(Lump { name, pos, len });
        }
        Ok(Wad { data, lumps, index })
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.index.get(&name.to_ascii_uppercase()).copied()
    }
    pub fn num(&self, name: &str) -> usize {
        self.check(name).unwrap_or_else(|| panic!("W_GetNumForName: {name} not found!"))
    }
    pub fn lump(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        if l.len == 0 { &[] } else { &self.data[l.pos..l.pos + l.len] }
    }
    pub fn get(&self, name: &str) -> &[u8] {
        self.lump(self.num(name))
    }
}

pub fn name8(b: &[u8]) -> String {
    b.iter().take(8).take_while(|&&c| c != 0).map(|&c| (c as char).to_ascii_uppercase()).collect()
}
pub fn i16at(d: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([d[o], d[o + 1]]) as i32
}
pub fn i32at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
