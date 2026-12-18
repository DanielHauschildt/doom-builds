// WAD files and lumps (chapter 03 §1).
use std::collections::HashMap;

pub struct Lump {
    pub name: [u8; 8],
    pub file: usize,
    pub pos: usize,
    pub size: usize,
}

pub struct Wad {
    pub files: Vec<std::sync::Arc<FileData>>,
    pub lumps: Vec<Lump>,
    map: HashMap<[u8; 8], usize, NameHash>,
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

impl Wad {
    pub fn new() -> Self {
        Wad { files: Vec::new(), lumps: Vec::new(), map: HashMap::default() }
    }

    pub fn add_file(&mut self, path: &str) -> bool {
        // files are read once per process and shared by all game copies
        static CACHE: std::sync::Mutex<Option<HashMap<String, std::sync::Arc<FileData>>>> = std::sync::Mutex::new(None);
        let cached = CACHE.lock().unwrap().get_or_insert_with(HashMap::new).get(path).cloned();
        let data = match cached {
            Some(d) => d,
            None => match FileData::open(path) {
                Some(d) => {
                    let d = std::sync::Arc::new(d);
                    CACHE.lock().unwrap().get_or_insert_with(HashMap::new).insert(path.to_string(), d.clone());
                    d
                }
                None => {
                    eprintln!(" couldn't open {}", path);
                    return false;
                }
            },
        };
        let fidx = self.files.len();
        let lower = path.to_ascii_lowercase();
        if !lower.ends_with("wad") {
            // single lump
            let base = path.rsplit('/').next().unwrap_or(path);
            let stem = base.split('.').next().unwrap_or(base);
            let size = data.len();
            self.lumps.push(Lump { name: name8(stem), file: fidx, pos: 0, size });
            self.files.push(data);
            self.rebuild_map();
            return true;
        }
        if data.len() < 12 {
            crate::fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let id = &data[0..4];
        if id != b"IWAD" && id != b"PWAD" {
            crate::fatal(&format!("Wad file {} doesn't have IWAD or PWAD id", path));
        }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        for i in 0..n {
            let e = off + 16 * i;
            if e + 16 > data.len() {
                break;
            }
            let pos = i32::from_le_bytes(data[e..e + 4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(data[e + 4..e + 8].try_into().unwrap()) as usize;
            let name = name_from_bytes(&data[e + 8..e + 16]);
            self.lumps.push(Lump { name, file: fidx, pos, size });
        }
        self.files.push(data);
        self.rebuild_map();
        true
    }

    fn rebuild_map(&mut self) {
        self.map.clear();
        for (i, l) in self.lumps.iter().enumerate() {
            self.map.insert(l.name, i); // last wins
        }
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
        let f = &self.files[l.file];
        if l.pos + l.size > f.len() {
            crate::fatal(&format!("W_ReadLump: only read {} of {} on lump {}", f.len().saturating_sub(l.pos), l.size, i));
        }
        &f[l.pos..l.pos + l.size]
    }

    /// Bytes of the lump's file from the lump's start to the end of the file (for reads past a lump's end).
    pub fn lump_tail(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let f = &self.files[l.file];
        &f[l.pos.min(f.len())..]
    }

    pub fn lump_by_name(&self, name: &str) -> &[u8] {
        self.lump(self.get_num(name))
    }
    pub fn len(&self) -> usize { self.lumps.len() }
}

#[inline]
pub fn rd16(b: &[u8], o: usize) -> i16 { i16::from_le_bytes([b[o], b[o + 1]]) }
#[inline]
pub fn rdu16(b: &[u8], o: usize) -> u16 { u16::from_le_bytes([b[o], b[o + 1]]) }
#[inline]
pub fn rd32(b: &[u8], o: usize) -> i32 { i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }

/// A fast hash for 8-byte lump names.
#[derive(Default, Clone, Copy)]
pub struct NameHash;
pub struct NameHasher(u64);
impl std::hash::BuildHasher for NameHash {
    type Hasher = NameHasher;
    fn build_hasher(&self) -> NameHasher {
        NameHasher(0)
    }
}
impl std::hash::Hasher for NameHasher {
    fn finish(&self) -> u64 {
        let x = self.0.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        x ^ (x >> 29)
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(8)) ^ b as u64;
        }
    }
}

/// A file's bytes, mapped into memory when possible.
pub struct FileData {
    ptr: *const u8,
    len: usize,
    _owned: Option<Vec<u8>>,
}
unsafe impl Send for FileData {}
unsafe impl Sync for FileData {}

extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
}

impl FileData {
    pub fn open(path: &str) -> Option<FileData> {
        use std::os::unix::io::AsRawFd;
        let f = std::fs::File::open(path).ok()?;
        let len = f.metadata().ok()?.len() as usize;
        if len > 0 {
            // PROT_READ = 1, MAP_PRIVATE = 2
            let p = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0) };
            if p as isize != -1 && !p.is_null() {
                return Some(FileData { ptr: p, len, _owned: None });
            }
        }
        let v = std::fs::read(path).ok()?;
        Some(FileData { ptr: v.as_ptr(), len: v.len(), _owned: Some(v) })
    }
}

impl std::ops::Deref for FileData {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        if self.len == 0 {
            return &[];
        }
        unsafe { std::slice::from_raw_parts(self.ptr, self.len) }
    }
}
