// WAD files and lumps (spec chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub file: usize,
    pub offset: usize,
    pub size: usize,
}

pub struct Wad {
    pub files: Vec<Vec<u8>>,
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
    crate::game::fatal_error(msg)
}

impl Wad {
    pub fn new() -> Wad {
        Wad { files: vec![], lumps: vec![], map: HashMap::new() }
    }

    pub fn add_file(&mut self, path: &str) -> bool {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!(" couldn't open {}", path);
                return false;
            }
        };
        let fidx = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = std::path::Path::new(path).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
            let stem: String = base.split('.').next().unwrap_or("").to_string();
            let len = data.len();
            self.files.push(data);
            self.lumps.push(Lump { name: name8(&stem), file: fidx, offset: 0, size: len });
        } else {
            if data.len() < 12 {
                fatal(&format!("W_AddFile: {} is too short", path));
            }
            let id = &data[0..4];
            if id != b"IWAD" && id != b"PWAD" {
                fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
            }
            let n = i32::from_le_bytes(data[4..8].try_into().unwrap());
            let dofs = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
            if id == b"PWAD" && n > 4046 {
                fatal("too many lumps in PWAD");
            }
            for i in 0..n.max(0) as usize {
                let p = dofs + 16 * i;
                if p + 16 > data.len() {
                    fatal("wad directory beyond end of file");
                }
                let ofs = i32::from_le_bytes(data[p..p + 4].try_into().unwrap()) as usize;
                let size = i32::from_le_bytes(data[p + 4..p + 8].try_into().unwrap()) as usize;
                let name = name_from_bytes(&data[p + 8..p + 16]);
                self.lumps.push(Lump { name, file: fidx, offset: ofs, size });
            }
            self.files.push(data);
        }
        self.rebuild_map();
        true
    }

    fn rebuild_map(&mut self) {
        self.map.clear();
        for (i, l) in self.lumps.iter().enumerate() {
            self.map.insert(l.name, i); // last wins
        }
    }

    pub fn check_num_for_name(&self, name: &str) -> Option<usize> {
        self.map.get(&name8(name)).copied()
    }
    pub fn check_num_for_name8(&self, name: &[u8; 8]) -> Option<usize> {
        self.map.get(name).copied()
    }

    pub fn get_num_for_name(&self, name: &str) -> usize {
        match self.check_num_for_name(name) {
            Some(i) => i,
            None => fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        if l.offset + l.size > f.len() {
            fatal(&format!("W_ReadLump: only read {} of {} on lump {}", f.len().saturating_sub(l.offset), l.size, i));
        }
        &f[l.offset..l.offset + l.size]
    }

    /// The lump data plus everything after it in its file (for reads past the end).
    pub fn lump_tail(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        &f[l.offset.min(f.len())..]
    }

    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num_for_name(name))
    }

    pub fn lump_len(&self, i: usize) -> usize {
        self.lumps[i].size
    }
}

pub fn rd_i16(b: &[u8], o: usize) -> i32 {
    i16::from_le_bytes([b[o], b[o + 1]]) as i32
}
pub fn rd_u16(b: &[u8], o: usize) -> i32 {
    u16::from_le_bytes([b[o], b[o + 1]]) as i32
}
pub fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}
