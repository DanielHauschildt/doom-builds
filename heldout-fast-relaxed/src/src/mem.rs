//! The "arena": one contiguous address range holding every WAD file (each followed by 1024
//! zero bytes) and then the composite texture blocks. WAD files are memory-mapped into it
//! (no copy; pages are read only when touched).

use std::os::fd::AsRawFd;
use std::sync::Mutex;

unsafe extern "C" {
    fn mmap(addr: *mut u8, len: usize, prot: i32, flags: i32, fd: i32, off: i64) -> *mut u8;
}
const PROT_READ: i32 = 1;
const PROT_WRITE: i32 = 2;
const MAP_PRIVATE: i32 = 2;
const MAP_FIXED: i32 = 0x10;
const MAP_ANONYMOUS: i32 = 0x20;
const MAP_NORESERVE: i32 = 0x4000;
const CAP: usize = 1 << 34;

struct Region {
    base: usize,
    len: usize,
}

static REGION: Mutex<Region> = Mutex::new(Region { base: 0, len: 0 });

fn region() -> std::sync::MutexGuard<'static, Region> {
    let mut r = REGION.lock().unwrap();
    if r.base == 0 {
        let p = unsafe { mmap(std::ptr::null_mut(), CAP, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0) };
        if p as isize == -1 || p.is_null() {
            crate::wad::fatal("can't reserve memory");
        }
        r.base = p as usize;
    }
    r
}

/// Adds a file to the arena; returns its bytes and its arena offset.
pub fn add_file(path: &str) -> std::io::Result<(&'static [u8], u32)> {
    let mut f = std::fs::File::open(path)?;
    let size = f.metadata()?.len() as usize;
    let mut r = region();
    let start = r.len;
    if start + size + 1024 + (1 << 26) > CAP {
        crate::wad::fatal("out of arena memory");
    }
    let dst = (r.base + start) as *mut u8;
    let mapped = size > 0 && start % 4096 == 0 && {
        let p = unsafe { mmap(dst, size, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_FIXED, f.as_raw_fd(), 0) };
        p == dst
    };
    if !mapped {
        use std::io::Read;
        let buf = unsafe { std::slice::from_raw_parts_mut(dst, size) };
        f.read_exact(buf)?;
    }
    // the bytes after the file are zero: rest of the file's last page (kernel) or fresh anonymous memory
    r.len = start + size + 1024;
    Ok((unsafe { std::slice::from_raw_parts(dst, size) }, start as u32))
}

/// Appends bytes; returns their arena offset.
pub fn append(b: &[u8]) -> u32 {
    let mut r = region();
    let start = r.len;
    if start + b.len() > CAP {
        crate::wad::fatal("out of arena memory");
    }
    unsafe { std::ptr::copy_nonoverlapping(b.as_ptr(), (r.base + start) as *mut u8, b.len()) };
    r.len += b.len();
    start as u32
}

/// Appends zeros (already zero in fresh memory).
pub fn append_zeros(n: usize) -> u32 {
    let mut r = region();
    let start = r.len;
    r.len += n;
    start as u32
}

/// The whole arena as filled so far.
pub fn arena() -> &'static [u8] {
    let r = region();
    unsafe { std::slice::from_raw_parts(r.base as *const u8, r.len) }
}
