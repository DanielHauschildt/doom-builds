// WAD container (spec ch. 03 §1)
use std::fs;

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: std::rc::Rc<Vec<u8>>,
    pub pos: usize,
    pub size: usize,
}

#[derive(Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
}

impl Wad {
    pub fn new() -> Wad { Wad { lumps: Vec::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let mut name = [0u8; 8];
            for (i, b) in base.to_ascii_uppercase().bytes().take(8).enumerate() { name[i] = b; }
            let size = data.len();
            self.lumps.push(Lump { name, data: std::rc::Rc::new(data), pos: 0, size });
            return Ok(());
        }
        if data.len() < 12 { return Err("short wad".into()); }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" { return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path)); }
        let numlumps = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let ofs = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let rc = std::rc::Rc::new(data);
        for i in 0..numlumps {
            let e = ofs + i * 16;
            let d = &rc[e..e + 16];
            let pos = i32::from_le_bytes(d[0..4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(d[4..8].try_into().unwrap()) as usize;
            let mut name = [0u8; 8];
            let mut zero = false;
            for j in 0..8 {
                if d[8 + j] == 0 { zero = true; }
                name[j] = if zero { 0 } else { d[8 + j] };
            }
            self.lumps.push(Lump { name, data: rc.clone(), pos, size });
        }
        Ok(())
    }

    pub fn check_num(&self, name: &str) -> i32 {
        let mut key = [0u8; 8];
        for (i, b) in name.bytes().take(8).enumerate() {
            if b == 0 { break; }
            key[i] = b.to_ascii_uppercase();
        }
        for i in (0..self.lumps.len()).rev() {
            if self.lumps[i].name == key { return i as i32; }
        }
        -1
    }

    pub fn get_num(&self, name: &str) -> usize {
        let i = self.check_num(name);
        if i < 0 { crate::fatal(&format!("W_GetNumForName: {} not found!", name)); }
        i as usize
    }

    pub fn lump(&self, n: usize) -> &[u8] {
        let l = &self.lumps[n];
        &l.data[l.pos..l.pos + l.size]
    }
    pub fn lump_len(&self, n: usize) -> usize { self.lumps[n].size }
    pub fn lump_by_name(&self, name: &str) -> &[u8] { self.lump(self.get_num(name)) }
    pub fn name_str(&self, n: usize) -> String { name8(&self.lumps[n].name) }
}

pub fn name8(n: &[u8]) -> String {
    let end = n.iter().take(8).position(|&b| b == 0).unwrap_or(n.len().min(8));
    String::from_utf8_lossy(&n[..end]).to_string()
}

#[inline] pub fn rd_i16(d: &[u8], o: usize) -> i16 { i16::from_le_bytes([d[o], d[o + 1]]) }
#[inline] pub fn rd_u16(d: &[u8], o: usize) -> u16 { u16::from_le_bytes([d[o], d[o + 1]]) }
#[inline] pub fn rd_i32(d: &[u8], o: usize) -> i32 { i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) }
