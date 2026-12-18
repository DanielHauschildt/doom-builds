//! Game files and lumps (chapter 03 §1).
use std::collections::HashMap;
use std::rc::Rc;

pub struct Lump {
    pub name: [u8; 8],
    pub data: Rc<Vec<u8>>,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
}

pub fn fatal(msg: &str) -> ! {
    crate::game::fatal_hook();
    eprintln!("{}", msg);
    std::process::exit(1);
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() {
        n[i] = c.to_ascii_uppercase();
    }
    n
}

fn norm(raw: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(raw.len()) {
        if raw[i] == 0 { break; }
        n[i] = raw[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

impl Wad {
    pub fn new() -> Wad { Wad { lumps: Vec::new(), map: HashMap::new() } }

    pub fn add_file(&mut self, path: &str) -> Result<(), String> {
        let data = std::fs::read(path).map_err(|e| format!("{}: {}", path, e))?;
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            self.push(name8(&stem), Rc::new(data));
            return Ok(());
        }
        if data.len() < 12 { return Err(format!("{} is too short", path)); }
        let ident = &data[0..4];
        let is_pwad = ident == b"PWAD";
        if ident != b"IWAD" && !is_pwad {
            fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let num = i32::from_le_bytes(data[4..8].try_into().unwrap());
        let ofs = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if is_pwad && num > 4046 { fatal("PWAD has too many lumps"); }
        for i in 0..num.max(0) as usize {
            let e = ofs + i * 16;
            if e + 16 > data.len() { break; }
            let fp = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let sz = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()).max(0) as usize;
            let name = norm(&data[e + 8..e + 16]);
            let end = (fp + sz).min(data.len());
            let slice = if fp <= end { data[fp..end].to_vec() } else { Vec::new() };
            self.push(name, Rc::new(slice));
        }
        Ok(())
    }

    pub fn push(&mut self, name: [u8; 8], data: Rc<Vec<u8>>) {
        self.map.insert(name, self.lumps.len());
        self.lumps.push(Lump { name, data });
    }

    pub fn check_num(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_num8(&self, name: &[u8]) -> Option<usize> {
        self.map.get(&norm(name)).copied()
    }
    pub fn get_num(&self, name: &str) -> usize {
        match self.check_num(name) {
            Some(n) => n,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn lump(&self, n: usize) -> Rc<Vec<u8>> { self.lumps[n].data.clone() }
    pub fn lump_name(&self, name: &str) -> Rc<Vec<u8>> { self.lump(self.get_num(name)) }
    pub fn lump_len(&self, n: usize) -> usize { self.lumps[n].data.len() }
}

#[inline]
pub fn rd16(d: &[u8], o: usize) -> i16 { if o + 2 <= d.len() { i16::from_le_bytes([d[o], d[o + 1]]) } else { 0 } }
#[inline]
pub fn rdu16(d: &[u8], o: usize) -> u16 { rd16(d, o) as u16 }
#[inline]
pub fn rd32(d: &[u8], o: usize) -> i32 { if o + 4 <= d.len() { i32::from_le_bytes(d[o..o + 4].try_into().unwrap()) } else { 0 } }
