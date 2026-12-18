// Development aid: with DOOM_SAMPLE=<file>, the instruction pointer is sampled 10000 times per second of CPU time and
// written to the file at exit (resolve with addr2line).
use std::sync::atomic::{AtomicUsize, Ordering};

const N: usize = 1 << 20;
static mut BUF: [usize; N] = [0; N];
static POS: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct SigAction {
    handler: usize,
    mask: [u64; 16],
    flags: i32,
    restorer: usize,
}
#[repr(C)]
struct ITimerVal {
    interval: [i64; 2],
    value: [i64; 2],
}
extern "C" {
    fn sigaction(sig: i32, act: *const SigAction, old: *mut SigAction) -> i32;
    fn setitimer(which: i32, new: *const ITimerVal, old: *mut ITimerVal) -> i32;
}

extern "C" fn handler(_sig: i32, _info: usize, ctx: *const u8) {
    let rip = unsafe { *(ctx.add(168) as *const usize) };
    let p = POS.fetch_add(1, Ordering::Relaxed);
    if p < N {
        unsafe { BUF[p] = rip };
    }
}

pub fn start() {
    if std::env::var("DOOM_SAMPLE").is_err() {
        return;
    }
    let act = SigAction { handler: handler as usize, mask: [0; 16], flags: 4 /* SA_SIGINFO */ | 0x10000000 /* SA_RESTART */, restorer: 0 };
    unsafe {
        sigaction(27 /* SIGPROF */, &act, std::ptr::null_mut());
        let t = ITimerVal { interval: [0, 100], value: [0, 100] };
        setitimer(2 /* ITIMER_PROF */, &t, std::ptr::null_mut());
    }
}

pub fn dump() {
    if let Ok(path) = std::env::var("DOOM_SAMPLE") {
        let n = POS.load(Ordering::Relaxed).min(N);
        let mut s = String::new();
        // base address of the executable for position independent code
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let base = maps.lines().next().and_then(|l| l.split('-').next()).and_then(|h| usize::from_str_radix(h, 16).ok()).unwrap_or(0);
        for i in 0..n {
            s.push_str(&format!("{:x}\n", unsafe { BUF[i] } - base));
        }
        let _ = std::fs::write(path, s);
    }
}
