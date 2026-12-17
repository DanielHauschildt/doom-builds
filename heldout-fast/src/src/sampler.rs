// Development aid: SIGPROF sampling profiler (enabled with DOOMSAMPLE=<file>).
use std::sync::atomic::{AtomicUsize, Ordering};

const MAX: usize = 1 << 20;
static mut SAMPLES: [usize; MAX] = [0; MAX];
static COUNT: AtomicUsize = AtomicUsize::new(0);

#[repr(C)]
struct SigAction { handler: usize, mask: [u64; 16], flags: i32, restorer: usize }
#[repr(C)]
struct TimeVal { sec: i64, usec: i64 }
#[repr(C)]
struct ITimerVal { interval: TimeVal, value: TimeVal }

extern "C" {
    fn sigaction(sig: i32, act: *const SigAction, old: *mut SigAction) -> i32;
    fn setitimer(which: i32, new: *const ITimerVal, old: *mut ITimerVal) -> i32;
}

extern "C" fn handler(_sig: i32, _info: *mut u8, uc: *mut u8) {
    let rip = unsafe { *(uc.add(168) as *const usize) };
    let i = COUNT.fetch_add(1, Ordering::Relaxed);
    if i < MAX { unsafe { SAMPLES[i] = rip; } }
}

pub fn start() {
    if std::env::var("DOOMSAMPLE").is_err() { return; }
    let act = SigAction { handler: handler as usize, mask: [0; 16], flags: 4 | 0x10000000, restorer: 0 }; // SA_SIGINFO | SA_RESTART
    unsafe {
        sigaction(27, &act, std::ptr::null_mut()); // SIGPROF
        let t = ITimerVal { interval: TimeVal { sec: 0, usec: 100 }, value: TimeVal { sec: 0, usec: 100 } };
        setitimer(2, &t, std::ptr::null_mut()); // ITIMER_PROF
    }
}

pub fn finish() {
    let Ok(f) = std::env::var("DOOMSAMPLE") else { return };
    unsafe {
        let t = ITimerVal { interval: TimeVal { sec: 0, usec: 0 }, value: TimeVal { sec: 0, usec: 0 } };
        setitimer(2, &t, std::ptr::null_mut());
    }
    let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
    let exe = std::env::current_exe().unwrap().to_string_lossy().to_string();
    let base = maps.lines().find(|l| l.ends_with(&exe)).and_then(|l| usize::from_str_radix(l.split('-').next().unwrap(), 16).ok()).unwrap_or(0);
    let n = COUNT.load(Ordering::Relaxed).min(MAX);
    let mut out = String::new();
    for i in 0..n { out.push_str(&format!("{:x}\n", unsafe { SAMPLES[i] }.wrapping_sub(base))); }
    std::fs::write(f, out).ok();
}
