use std::fs;

pub struct Lump { pub name: [u8; 8], pub pos: usize, pub size: usize, pub extra: bool }

/// read-only view of a file: memory-mapped when possible
pub struct FileData { ptr: *const u8, len: usize, _vec: Vec<u8> }
unsafe impl Send for FileData {}
unsafe impl Sync for FileData {}

extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
}

impl FileData {
    fn open(path: &str) -> FileData {
        use std::os::unix::io::AsRawFd;
        let f = fs::File::open(path).unwrap_or_else(|e| crate::fatal(&format!("can't read {}: {}", path, e)));
        let len = f.metadata().map(|m| m.len() as usize).unwrap_or(0);
        if len > 0 {
            // PROT_READ = 1, MAP_PRIVATE = 2
            let p = unsafe { mmap(std::ptr::null_mut(), len, 1, 2, f.as_raw_fd(), 0) };
            if p as isize != -1 && !p.is_null() {
                return FileData { ptr: p, len, _vec: Vec::new() };
            }
        }
        let v = fs::read(path).unwrap_or_else(|e| crate::fatal(&format!("can't read {}: {}", path, e)));
        FileData { ptr: v.as_ptr(), len: v.len(), _vec: v }
    }
    #[inline(always)]
    pub fn bytes(&self) -> &[u8] { unsafe { std::slice::from_raw_parts(self.ptr, self.len) } }
}

pub struct Wad { pub file: FileData, pub extra: Vec<u8>, pub lumps: Vec<Lump>, pub filename: String }

pub fn name8(s: &str) -> [u8; 8] {
    let mut n = [0u8; 8];
    for (i, c) in s.bytes().take(8).enumerate() { n[i] = c.to_ascii_uppercase(); }
    n
}

pub fn name_from_bytes(b: &[u8]) -> [u8; 8] {
    let mut n = [0u8; 8];
    for i in 0..8.min(b.len()) { if b[i] == 0 { break; } n[i] = b[i].to_ascii_uppercase(); }
    n
}

pub fn name_str(n: &[u8; 8]) -> String {
    n.iter().take_while(|&&c| c != 0).map(|&c| c as char).collect()
}

impl Wad {
    pub fn open(path: &str) -> Wad {
        let file = FileData::open(path);
        let data = file.bytes();
        if data.len() < 12 || (&data[0..4] != b"IWAD" && &data[0..4] != b"PWAD") { crate::fatal("Wad file doesn't have IWAD or PWAD id"); }
        let n = i32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let off = i32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        let mut lumps = Vec::with_capacity(n);
        for i in 0..n {
            let e = &data[off + 16 * i..off + 16 * i + 16];
            let pos = i32::from_le_bytes(e[0..4].try_into().unwrap()) as usize;
            let size = i32::from_le_bytes(e[4..8].try_into().unwrap()) as usize;
            lumps.push(Lump { name: name_from_bytes(&e[8..16]), pos, size, extra: false });
        }
        Wad { file, extra: Vec::new(), lumps, filename: path.to_string() }
    }
    pub fn add_file_lump(&mut self, path: &str) -> bool {
        match fs::read(path) {
            Ok(d) => {
                let base = std::path::Path::new(path).file_name().unwrap().to_string_lossy().to_string();
                let stem: String = base.split('.').next().unwrap_or("").to_string();
                let pos = self.extra.len();
                let size = d.len();
                self.extra.extend_from_slice(&d);
                self.lumps.push(Lump { name: name8(&stem), pos, size, extra: true });
                true
            }
            Err(_) => false,
        }
    }
    pub fn check_num(&self, name: &str) -> i32 {
        let n = name8(name);
        for i in (0..self.lumps.len()).rev() { if self.lumps[i].name == n { return i as i32; } }
        -1
    }
    pub fn get_num(&self, name: &str) -> usize {
        let i = self.check_num(name);
        if i < 0 { crate::fatal(&format!("W_GetNumForName: {} not found!", name)); }
        i as usize
    }
    pub fn lump(&self, i: usize) -> &[u8] {
        let l = &self.lumps[i];
        let data = if l.extra { &self.extra[..] } else { self.file.bytes() };
        if l.pos + l.size > data.len() { crate::fatal("lump past end of file"); }
        &data[l.pos..l.pos + l.size]
    }
    pub fn lump_by_name(&self, name: &str) -> &[u8] { self.lump(self.get_num(name)) }
}

#[inline(always)]
pub fn rd16(b: &[u8], o: usize) -> i32 { i16::from_le_bytes([b[o], b[o + 1]]) as i32 }
#[inline(always)]
pub fn rdu16(b: &[u8], o: usize) -> i32 { u16::from_le_bytes([b[o], b[o + 1]]) as i32 }
#[inline(always)]
pub fn rd32(b: &[u8], o: usize) -> i32 { i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]]) }
