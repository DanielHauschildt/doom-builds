//! Development aid: a tiny SIGPROF sampling profiler (enabled with DOOMSAMPLE=<file>).
//! Writes one instruction address per sample (relative to the executable's load address).

use std::sync::atomic::{AtomicUsize, Ordering};

#[repr(C)]
struct SigAction {
    handler: usize,
    flags: u64,
    restorer: usize,
    mask: [u64; 16],
}
#[repr(C)]
struct ItimerVal {
    i_sec: i64,
    i_usec: i64,
    v_sec: i64,
    v_usec: i64,
}
unsafe extern "C" {
    fn sigaction(sig: i32, act: *const SigAction, old: *mut SigAction) -> i32;
    fn setitimer(which: i32, new: *const ItimerVal, old: *mut ItimerVal) -> i32;
}

const N: usize = 1 << 20;
static mut BUF: [usize; N] = [0; N];
static COUNT: AtomicUsize = AtomicUsize::new(0);

extern "C" fn handler(_sig: i32, _info: *mut u8, ctx: *mut u8) {
    let rip = unsafe { *(ctx.add(168) as *const usize) };
    let i = COUNT.fetch_add(1, Ordering::Relaxed);
    if i < N {
        unsafe { (*std::ptr::addr_of_mut!(BUF))[i] = rip };
    }
}

pub fn start() {
    let act = SigAction { handler: handler as *const () as usize, flags: 4 | 0x10000000 /* SA_SIGINFO|SA_RESTART */, restorer: 0, mask: [0; 16] };
    unsafe {
        sigaction(14, &act, std::ptr::null_mut());
        let t = ItimerVal { i_sec: 0, i_usec: 100, v_sec: 0, v_usec: 100 };
        setitimer(0, &t, std::ptr::null_mut());
    }
}

pub fn finish(path: &str) {
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    let exe = std::env::current_exe().unwrap().to_string_lossy().to_string();
    let base = maps
        .lines()
        .find(|l| l.ends_with(&exe))
        .and_then(|l| usize::from_str_radix(l.split('-').next().unwrap(), 16).ok())
        .unwrap_or(0);
    let n = COUNT.load(Ordering::Relaxed).min(N);
    let mut s = String::new();
    for i in 0..n {
        let a = unsafe { (*std::ptr::addr_of!(BUF))[i] };
        s.push_str(&format!("{:x}\n", a.wrapping_sub(base)));
    }
    let _ = std::fs::write(path, s);
}
