// WAD files (chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub data: std::rc::Rc<Vec<u8>>,
    pub offset: usize,
    pub size: usize,
    pub truncated: bool,
}

#[derive(Default)]
pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, b) in s.bytes().take(8).enumerate() {
        n[i] = b.to_ascii_uppercase();
    }
    n
}
pub fn norm8(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(raw.len()) {
        if raw[i] == 0 {
            break;
        }
        n[i] = raw[i].to_ascii_uppercase();
    }
    n
}
pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&b| b != 0).map(|&b| b as char).collect()
}

impl Wad {
    pub fn new() -> Wad {
        Wad { lumps: Vec::new(), map: HashMap::new() }
    }
    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't open {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let size = data.len();
            let rc = std::rc::Rc::new(data);
            self.lumps.push(Lump { name: name8(&stem), data: rc, offset: 0, size, truncated: false });
            self.rebuild();
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD file", path));
        }
        let id = &data[0..4];
        let is_pwad = id == b"PWAD";
        if id != b"IWAD" && !is_pwad {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let num = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let dir = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if is_pwad && num > 4046 {
            return Err(format!("PWAD {} has too many lumps", path));
        }
        let rc = std::rc::Rc::new(data);
        for i in 0..num.max(0) as usize {
            let e = dir + i * 16;
            if e + 16 > rc.len() {
                return Err("WAD directory runs past end of file".into());
            }
            let off = i32::from_le_bytes(rc[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(rc[e + 4..e + 8].try_into().unwrap()) as usize;
            let name = norm8(&rc[e + 8..e + 16]);
            let truncated = off.saturating_add(size) > rc.len();
            self.lumps.push(Lump { name, data: rc.clone(), offset: off, size, truncated });
        }
        self.rebuild();
        Ok(())
    }
    fn rebuild(&mut self) {
        self.map.clear();
        for (i, l) in self.lumps.iter().enumerate() {
            self.map.insert(l.name, i);
        }
    }
    pub fn check(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check8(&self, n: &[u8]) -> Option<usize> {
        self.map.get(&norm8(n)).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check(name) {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn data(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        if l.truncated {
            crate::fatal(&format!("W_ReadLump: lump {} runs past the end of its file", name_str(&l.name)));
        }
        &l.data[l.offset..l.offset + l.size]
    }
    pub fn len(&self, i: usize) -> usize {
        self.lumps[i].size
    }
    pub fn name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
    pub fn by_name(&self, name: &str) -> &[u8] {
        self.data(self.get_num(name))
    }
}

#[inline]
pub fn rd16(d: &[u8], o: usize) -> i16 {
    i16::from_le_bytes([d[o], d[o + 1]])
}
#[inline]
pub fn rdu16(d: &[u8], o: usize) -> u16 {
    u16::from_le_bytes([d[o], d[o + 1]])
}
#[inline]
pub fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
