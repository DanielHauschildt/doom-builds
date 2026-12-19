// Game files (chapter 03 §1).
pub struct Lump {
    pub name: [u8; 8],
    pub file: usize,
    pub pos: usize,
    pub len: usize,
}

pub struct Wad {
    pub files: Vec<Vec<u8>>,
    pub lumps: Vec<Lump>,
    pub iwad_lumps: usize,
}

pub fn upper_name(s: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8 {
        if i >= s.len() || s[i] == 0 {
            break;
        }
        n[i] = s[i].to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    let mut s = String::new();
    for &c in n.iter() {
        if c == 0 {
            break;
        }
        s.push(c as char);
    }
    s
}

fn rd32(d: &[u8], p: usize) -> i32 {
    (d[p] as i32) | ((d[p + 1] as i32) << 8) | ((d[p + 2] as i32) << 16) | ((d[p + 3] as i32) << 24)
}

impl Wad {
    pub fn new() -> Wad {
        Wad { files: Vec::new(), lumps: Vec::new(), iwad_lumps: 0 }
    }

    pub fn add_file(&mut self, path: &str) -> bool {
        let data = match std::fs::read(path) {
            Ok(d) => d,
            Err(_) => {
                eprintln!(" couldn't open {}", path);
                return false;
            }
        };
        let fi = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = match path.rfind('/') { Some(p) => &path[p + 1..], None => path };
            let stem = match base.find('.') { Some(p) => &base[..p], None => base };
            let name = upper_name(stem.as_bytes());
            let len = data.len();
            self.files.push(data);
            self.lumps.push(Lump { name, file: fi, pos: 0, len });
            return true;
        }
        if data.len() < 12 {
            crate::fatal(&format!("Wad file {} is too short", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            crate::fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = rd32(&data, 4);
        let dir = rd32(&data, 8) as usize;
        if id == b"PWAD" && n > 4046 {
            crate::fatal("Too many lumps in PWAD");
        }
        for i in 0..(n as usize) {
            let e = dir + i * 16;
            if e + 16 > data.len() {
                break;
            }
            let pos = rd32(&data, e) as usize;
            let len = rd32(&data, e + 4) as usize;
            let name = upper_name(&data[e + 8..e + 16]);
            self.lumps.push(Lump { name, file: fi, pos, len });
        }
        self.files.push(data);
        true
    }

    pub fn num_lumps(&self) -> usize {
        self.lumps.len()
    }

    pub fn check_num_for_name(&self, name: &str) -> i32 {
        let n = upper_name(name.as_bytes());
        let mut i = self.lumps.len();
        while i > 0 {
            i -= 1;
            if self.lumps[i].name == n {
                return i as i32;
            }
        }
        -1
    }

    pub fn get_num_for_name(&self, name: &str) -> usize {
        let i = self.check_num_for_name(name);
        if i < 0 {
            crate::fatal(&format!("W_GetNumForName: {} not found!", name));
        }
        i as usize
    }

    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        if l.pos + l.len > f.len() {
            crate::fatal(&format!("W_ReadLump: only read part of lump {}", name_str(&l.name)));
        }
        &f[l.pos..l.pos + l.len]
    }

    pub fn lump_len(&self, i: usize) -> usize {
        self.lumps[i].len
    }

    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        let i = self.get_num_for_name(name);
        self.lump(i)
    }
}
