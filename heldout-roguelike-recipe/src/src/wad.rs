//! Game files (chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub data: std::rc::Rc<Vec<u8>>,
    pub offset: usize,
    pub size: usize,
    pub valid: bool,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
    pub iwad_name: String,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
    }
    n
}

pub fn norm_name(raw: &[u8]) -> [u8; 8] {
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
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Wad {
    pub fn new() -> Wad {
        Wad { lumps: Vec::new(), map: HashMap::new(), iwad_name: String::new() }
    }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("couldn't read {}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let base = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let size = data.len();
            self.push(Lump { name: name8(&stem), data: std::rc::Rc::new(data), offset: 0, size, valid: true });
            return Ok(());
        }
        if data.len() < 12 {
            return Err(format!("{} is not a WAD file", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            return Err(format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = rd32(&data, 4);
        let dir = rd32(&data, 8) as usize;
        if id == b"PWAD" && n > 4046 {
            return Err(format!("{} has too many lumps", path));
        }
        let rc = std::rc::Rc::new(data);
        for i in 0..n.max(0) as usize {
            let e = dir + i * 16;
            if e + 16 > rc.len() {
                return Err(format!("{}: directory beyond the end of the file", path));
            }
            let off = rd32(&rc, e) as usize;
            let size = rd32(&rc, e + 4).max(0) as usize;
            let name = norm_name(&rc[e + 8..e + 16]);
            let valid = off.checked_add(size).map(|end| end <= rc.len()).unwrap_or(false);
            self.push(Lump { name, data: rc.clone(), offset: off, size, valid });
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
        if !l.valid {
            crate::fatal(&format!("lump {} lies beyond the end of its file", name_str(&l.name)));
        }
        &l.data[l.offset..l.offset + l.size]
    }
    pub fn lump_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }
    pub fn lump_len(&self, i: usize) -> usize {
        self.lumps[i].size
    }
    pub fn name(&self, i: usize) -> String {
        name_str(&self.lumps[i].name)
    }
}
