// WAD files (chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub offset: usize,
    pub size: usize,
    pub file: usize,
}

pub struct Wad {
    pub files: Vec<&'static [u8]>,
    /// arena offset of each file
    pub file_base: Vec<u32>,
    pub lumps: Vec<Lump>,
    pub map: HashMap<[u8; 8], usize>,
}

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, b) in s.bytes().take(8).enumerate() {
        n[i] = b.to_ascii_uppercase();
    }
    n
}

pub fn name_from_bytes(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(b.len()) {
        if b[i] == 0 {
            break;
        }
        n[i] = b[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

pub fn fatal(msg: &str) -> ! {
    eprintln!("{}", msg);
    std::process::exit(1);
}

impl Wad {
    pub fn new() -> Wad {
        Wad { files: Vec::new(), file_base: Vec::new(), lumps: Vec::new(), map: HashMap::new() }
    }

    pub fn add_file(&mut self, path: &str) {
        let (data, base) = match crate::mem::add_file(path) {
            Ok(d) => d,
            Err(e) => fatal(&format!("Couldn't open {}: {}", path, e)),
        };
        let fidx = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let fname = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
            let stem = fname.split('.').next().unwrap_or("").to_string();
            let name = name8(&stem);
            let size = data.len();
            self.files.push(data);
            self.file_base.push(base);
            self.lumps.push(Lump { name, offset: 0, size, file: fidx });
            self.map.insert(name, self.lumps.len() - 1);
            return;
        }
        if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") {
            fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let dir = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        for i in 0..n {
            let e = &data[dir + 16 * i..dir + 16 * i + 16];
            let offset = i32::from_le_bytes(e[0..4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
            let name = name_from_bytes(&e[8..16]);
            self.lumps.push(Lump { name, offset, size, file: fidx });
            self.map.insert(name, self.lumps.len() - 1);
        }
        self.files.push(data);
        self.file_base.push(base);
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check8(&self, name: &[u8; 8]) -> Option<usize> {
        self.map.get(name).copied()
    }
    pub fn get(&self, name: &str) -> usize {
        match self.check(name) {
            Some(i) => i,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn data(&self, lump: usize) -> &[u8] {
        let l = &self.lumps[lump];
        let f = &self.files[l.file];
        if l.offset + l.size > f.len() {
            fatal("W_ReadLump: lump past end of file");
        }
        &f[l.offset..l.offset + l.size]
    }
    pub fn lump_data(&self, name: &str) -> &[u8] {
        self.data(self.get(name))
    }
}
