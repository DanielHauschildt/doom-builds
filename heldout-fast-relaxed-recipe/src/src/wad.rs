// Game files and lumps (chapter 03 §1).
use std::collections::HashMap;

unsafe extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
}

#[derive(Clone)]
pub struct Lump {
    pub name: [u8; 8],
    pub data: &'static [u8],
    /// the lump claims more bytes than the file has
    pub truncated: bool,
}

pub struct Wad {
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize>,
}

pub fn upper_name(s: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, &c) in s.iter().take(8).enumerate() {
        if c == 0 {
            break;
        }
        n[i] = c.to_ascii_uppercase();
    }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

fn map_file(path: &str) -> Option<&'static [u8]> {
    use std::os::unix::io::AsRawFd;
    let f = std::fs::File::open(path).ok()?;
    let len = f.metadata().ok()?.len() as usize;
    if len == 0 {
        return Some(&[]);
    }
    unsafe {
        let p = mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0);
        if p as isize == -1 || p.is_null() {
            let v = std::fs::read(path).ok()?;
            return Some(Box::leak(v.into_boxed_slice()));
        }
        Some(std::slice::from_raw_parts(p, len))
    }
}

fn rd32(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}

impl Wad {
    pub fn new() -> Wad {
        Wad { lumps: Vec::new(), map: HashMap::new() }
    }

    pub fn add_file(&mut self, path: &str) -> bool {
        let data = match map_file(path) {
            Some(d) => d,
            None => {
                eprintln!(" couldn't open {}", path);
                return false;
            }
        };
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump file
            let base = path.rsplit('/').next().unwrap_or(path);
            let stem = base.split('.').next().unwrap_or(base);
            let name = upper_name(stem.as_bytes());
            self.lumps.push(Lump { name, data, truncated: false });
            return true;
        }
        if data.len() < 12 {
            crate::fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let id = &data[0..4];
        let is_pwad = id == b"PWAD";
        if id != b"IWAD" && !is_pwad {
            crate::fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = rd32(data, 4);
        let dir = rd32(data, 8) as usize;
        if is_pwad && n > 4046 {
            crate::fatal("too many lumps in PWAD");
        }
        for i in 0..n.max(0) as usize {
            let o = dir + 16 * i;
            if o + 16 > data.len() {
                crate::fatal("wad directory runs past the end of the file");
            }
            let pos = rd32(data, o) as usize;
            let size = rd32(data, o + 4) as usize;
            let name = upper_name(&data[o + 8..o + 16]);
            let (slice, trunc) = if pos.saturating_add(size) <= data.len() {
                (&data[pos..pos + size], false)
            } else {
                (&data[pos.min(data.len())..], true)
            };
            self.lumps.push(Lump { name, data: slice, truncated: trunc });
        }
        true
    }

    pub fn finish(&mut self) {
        self.map.clear();
        for (i, l) in self.lumps.iter().enumerate() {
            self.map.insert(l.name, i);
        }
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.map.get(&upper_name(name.as_bytes())).copied()
    }
    pub fn check_n(&self, name: &[u8]) -> Option<usize> {
        self.map.get(&upper_name(name)).copied()
    }
    pub fn get(&self, name: &str) -> usize {
        match self.check(name) {
            Some(i) => i,
            None => crate::fatal(&format!("W_GetNumForName: {} not found!", name)),
        }
    }
    pub fn data(&self, i: usize) -> &'static [u8] {
        let l = &self.lumps[i];
        if l.truncated {
            crate::fatal(&format!("lump {} runs past the end of its file", name_str(&l.name)));
        }
        l.data
    }
    pub fn data_by_name(&self, name: &str) -> &'static [u8] {
        self.data(self.get(name))
    }
}
