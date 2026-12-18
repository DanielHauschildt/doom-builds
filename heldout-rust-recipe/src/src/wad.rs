//! WAD files and lumps (03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub data: std::rc::Rc<Vec<u8>>,
    pub offset: usize,
    pub size: usize,
    pub truncated: bool,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
    }
    n
}

pub fn name_from_bytes(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(b.len()) {
        if b[i] == 0 { break; }
        n[i] = b[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

impl Wad {
    pub fn new() -> Wad { Wad { lumps: Vec::new(), map: HashMap::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let size = data.len();
            self.push(Lump { name: name8(&stem), data: std::rc::Rc::new(data), offset: 0, size, truncated: false });
            return Ok(());
        }
        if data.len() < 12 { return Err(format!("{} is not a WAD file", path)); }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let num = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let dirofs = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if id == b"PWAD" && num > 4046 { return Err(format!("{}: too many lumps", path)); }
        let rc = std::rc::Rc::new(data);
        for i in 0..num.max(0) as usize {
            let e = dirofs + i * 16;
            if e + 16 > rc.len() { return Err(format!("{}: directory truncated", path)); }
            let ofs = i32::from_le_bytes(rc[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(rc[e + 4..e + 8].try_into().unwrap()).max(0) as usize;
            let name = name_from_bytes(&rc[e + 8..e + 16]);
            let truncated = ofs.saturating_add(size) > rc.len();
            self.push(Lump { name, data: rc.clone(), offset: ofs, size, truncated });
        }
        Ok(())
    }

    fn push(&mut self, l: Lump) {
        let idx = self.lumps.len();
        self.map.insert(l.name, idx);
        self.lumps.push(l);
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_num8(&self, name: &[u8; 8]) -> Option<usize> {
        self.map.get(name).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(n) => n,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if l.truncated {
            crate::fatal(&format!("W_ReadLump: lump {} is past the end of its file", name_str(&l.name)));
        }
        &l.data[l.offset..l.offset + l.size]
    }
    pub fn lump_name(&self, name: &str) -> &[u8] { self.lump(self.get_num(name)) }
    pub fn len(&self, i: usize) -> usize { self.lumps[i].size }
}

#[inline]
pub fn rd16(b: &[u8], o: usize) -> i32 { i16::from_le_bytes([b[o], b[o + 1]]) as i32 }
#[inline]
pub fn rdu16(b: &[u8], o: usize) -> i32 { u16::from_le_bytes([b[o], b[o + 1]]) as i32 }
#[inline]
pub fn rd32(b: &[u8], o: usize) -> i32 { i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
