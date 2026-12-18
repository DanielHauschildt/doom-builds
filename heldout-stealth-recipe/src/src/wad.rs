//! WAD files and the lump list (03 §1).
use std::collections::HashMap;

pub struct Lump { pub name: [u8; 8], pub data: std::sync::Arc<Vec<u8>>, pub offset: usize, pub size: usize, pub ok: bool }

pub struct Wad { pub lumps: Vec<Lump>, map: HashMap<[u8; 8], usize> }

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() { n[i] = c.to_ascii_uppercase(); }
    n
}
pub fn name_str(n: &[u8]) -> String {
    let end = n.iter().position(|&c| c == 0).unwrap_or(n.len()).min(8);
    String::from_utf8_lossy(&n[..end]).to_string()
}
fn norm(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(raw.len()) { if raw[i] == 0 { break; } n[i] = raw[i].to_ascii_uppercase(); }
    n
}

impl Wad {
    pub fn new() -> Wad { Wad { lumps: Vec::new(), map: HashMap::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let bytes = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let data = std::sync::Arc::new(bytes);
        if !path.to_ascii_lowercase().ends_with("wad") {
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem = base.split('.').next().unwrap_or("").to_string();
            let size = data.len();
            self.push(Lump { name: name8(&stem), data, offset: 0, size, ok: true });
            return Ok(());
        }
        if data.len() < 12 { return Err(format!("{} is not a WAD file", path)); }
        let id = &data[0..4];
        let pwad = id == b"PWAD";
        if id != b"IWAD" && !pwad { return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path)); }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let dir = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if pwad && n > 4046 { return Err("too many lumps in PWAD".into()); }
        for i in 0..n.max(0) as usize {
            let e = dir + i * 16;
            if e + 16 > data.len() { return Err("bad WAD directory".into()); }
            let off = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()).max(0) as usize;
            let name = norm(&data[e + 8..e + 16]);
            let ok = off.checked_add(size).map(|end| end <= data.len()).unwrap_or(false);
            self.push(Lump { name, data: data.clone(), offset: off, size, ok });
        }
        Ok(())
    }
    fn push(&mut self, l: Lump) { self.map.insert(l.name, self.lumps.len()); self.lumps.push(l); }

    pub fn check(&self, name: &str) -> Option<usize> { self.map.get(&name8(name)).copied() }
    pub fn check8(&self, raw: &[u8]) -> Option<usize> { self.map.get(&norm(raw)).copied() }
    pub fn get_num(&self, name: &str) -> usize {
        self.check(name).unwrap_or_else(|| crate::fatal(&format!("W_GetNumForName: {} not found!", name)))
    }
    pub fn data(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if !l.ok { crate::fatal(&format!("lump {} extends past end of file", name_str(&l.name))); }
        &l.data[l.offset..l.offset + l.size]
    }
    pub fn lump(&self, name: &str) -> &[u8] { self.data(self.get_num(name)) }
    pub fn len(&self, i: usize) -> usize { self.lumps[i].size }
    pub fn name(&self, i: usize) -> String { name_str(&self.lumps[i].name) }
}

#[inline] pub fn rd_i16(d: &[u8], o: usize) -> i16 { i16::from_le_bytes([d[o], d[o + 1]]) }
#[inline] pub fn rd_u16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
#[inline] pub fn rd_i32(d: &[u8], o: usize) -> i32 { i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
