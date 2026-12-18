// Execution of the recorded drawing commands of the 3D view, split by view columns over threads.
// Every thread executes all commands in their original order, but only for the columns it owns, so each pixel
// sees exactly the same sequence of writes as when drawn by one thread.
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;

pub const K_COL: u8 = 0;
pub const K_TRANS: u8 = 1;
pub const K_FUZZ: u8 = 2;
pub const K_SPAN: u8 = 3;

const SW: usize = 320;

const FUZZ: [isize; 50] = [
    1, -1, 1, -1, 1, 1, -1, 1, 1, -1, 1, 1, 1, -1, 1, 1, 1, -1, -1, -1, -1, 1, -1, -1, 1, 1, 1, 1, -1, 1, -1, 1, 1, -1, -1,
    1, 1, -1, -1, -1, -1, 1, 1, 1, 1, -1, 1, 1, -1, 1,
];

/// One drawing command. Columns: x, rows yl..=yh, a = start fraction, b = step, src = position in texture memory.
/// Spans: x..=yh in row yl, a = packed position, b = packed step, src = offset of the flat. Fuzz: a = start of the pattern.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Cmd {
    pub kind: u8,
    pub aux: u8,
    pub x: u16,
    pub yl: i16,
    pub yh: i16,
    pub a: i32,
    pub b: i32,
    pub src: usize,
    pub cmap: u32,
}

#[derive(Clone, Copy)]
pub struct Job {
    pub cmds: *const Cmd,
    pub ncmds: usize,
    pub fb: *mut u8,
    pub mem: *const u8,
    pub colormaps: *const u8,
    pub flats: *const *const u8,
    pub trans: *const u8,
    pub detailshift: i32,
    pub viewwindowx: i32,
    pub viewwindowy: i32,
    pub viewwidth: i32,
    pub mask: *mut u8,
    pub stamp: u8,
}

unsafe impl Send for Job {}
unsafe impl Sync for Job {}

/// Execute all commands for view columns lo..hi.
pub unsafe fn execute(j: &Job, lo: i32, hi: i32) {
    if j.mask.is_null() {
        execute_g::<false>(j, lo, hi)
    } else {
        execute_g::<true>(j, lo, hi)
    }
}

#[inline(always)]
unsafe fn put<const M: bool>(j: &Job, fb: *mut u8, i: usize, v: u8) {
    *fb.add(i) = v;
    if M {
        *j.mask.add(i) = j.stamp;
    }
}

unsafe fn execute_g<const M: bool>(j: &Job, lo: i32, hi: i32) {
    let cmds = std::slice::from_raw_parts(j.cmds, j.ncmds);
    let ds = j.detailshift;
    let fb = j.fb;
    let mem = j.mem;
    for c in cmds {
        match c.kind {
            K_COL => {
                let x = c.x as i32;
                if x < lo || x >= hi {
                    continue;
                }
                let mut dest = (c.yl as i32 + j.viewwindowy) as usize * SW + (j.viewwindowx + (x << ds)) as usize;
                let cm = j.colormaps.add(c.cmap as usize);
                let src = c.src as *const u8;
                let mut frac = c.a;
                let step = c.b;
                let n = (c.yh - c.yl) as usize + 1;
                if ds == 0 {
                    for _ in 0..n {
                        put::<M>(j, fb, dest, *cm.add(*src.add(((frac >> 16) & 127) as usize) as usize));
                        dest += SW;
                        frac = frac.wrapping_add(step);
                    }
                } else {
                    for _ in 0..n {
                        let v = *cm.add(*src.add(((frac >> 16) & 127) as usize) as usize);
                        put::<M>(j, fb, dest, v);
                        put::<M>(j, fb, dest + 1, v);
                        dest += SW;
                        frac = frac.wrapping_add(step);
                    }
                }
            }
            K_TRANS => {
                let x = c.x as i32;
                if x < lo || x >= hi {
                    continue;
                }
                let mut dest = (c.yl as i32 + j.viewwindowy) as usize * SW + (j.viewwindowx + (x << ds)) as usize;
                let cm = j.colormaps.add(c.cmap as usize);
                let tt = j.trans.add((c.aux as usize - 1) * 256);
                let src = c.src as *const u8;
                let mut frac = c.a;
                let n = (c.yh - c.yl) as usize + 1;
                for _ in 0..n {
                    let v = *cm.add(*tt.add(*src.offset((frac >> 16) as isize) as usize) as usize);
                    put::<M>(j, fb, dest, v);
                    if ds != 0 {
                        put::<M>(j, fb, dest + 1, v);
                    }
                    dest += SW;
                    frac = frac.wrapping_add(c.b);
                }
            }
            K_FUZZ => {
                let x = c.x as i32;
                if x < lo || x >= hi {
                    continue;
                }
                let mut dest = (c.yl as i32 + j.viewwindowy) as usize * SW + (j.viewwindowx + (x << ds)) as usize;
                let cm = j.colormaps.add(6 * 256);
                let mut fp = c.a as usize;
                let n = (c.yh - c.yl) as usize + 1;
                for _ in 0..n {
                    let off = FUZZ[fp] * SW as isize;
                    put::<M>(j, fb, dest, *cm.add(*fb.offset(dest as isize + off) as usize));
                    if ds != 0 {
                        put::<M>(j, fb, dest + 1, *cm.add(*fb.offset(dest as isize + 1 + off) as usize));
                    }
                    fp += 1;
                    if fp == 50 {
                        fp = 0;
                    }
                    dest += SW;
                }
            }
            _ => {
                // span
                let x1 = c.x as i32;
                let x2 = c.yh as i32;
                let a = if x1 > lo { x1 } else { lo };
                let b = if x2 < hi - 1 { x2 } else { hi - 1 };
                if a > b {
                    continue;
                }
                let step = c.b as u32;
                let mut pos = (c.a as u32).wrapping_add(step.wrapping_mul((a - x1) as u32));
                let cm = j.colormaps.add(c.cmap as usize);
                let flat = c.src as *const u8;
                let mut dest = (c.yl as i32 + j.viewwindowy) as usize * SW + (j.viewwindowx + (a << ds)) as usize;
                let n = (b - a + 1) as usize;
                if ds == 0 {
                    for _ in 0..n {
                        let spot = ((pos >> 4) & 0x0fc0) | (pos >> 26);
                        put::<M>(j, fb, dest, *cm.add(*flat.add(spot as usize) as usize));
                        dest += 1;
                        pos = pos.wrapping_add(step);
                    }
                } else {
                    for _ in 0..n {
                        let spot = ((pos >> 4) & 0x0fc0) | (pos >> 26);
                        let v = *cm.add(*flat.add(spot as usize) as usize);
                        put::<M>(j, fb, dest, v);
                        put::<M>(j, fb, dest + 1, v);
                        dest += 2;
                        pos = pos.wrapping_add(step);
                    }
                }
            }
        }
    }
}

struct Shared {
    gen: AtomicU64,
    done: AtomicUsize,
    next: AtomicUsize,
    nchunks: AtomicUsize,
    job: std::cell::UnsafeCell<Option<Job>>,
}
unsafe impl Sync for Shared {}
unsafe impl Send for Shared {}

pub struct Pool {
    n: usize,
    shared: Arc<Shared>,
}

fn chunk_range(j: &Job, nchunks: usize, k: usize) -> (i32, i32) {
    // boundaries on 64-byte lines of the screen, so no two threads write the same cache line
    let b = |i: usize| -> i32 {
        let sx = (64 * (5 * i / nchunks)) as i32;
        ((sx - j.viewwindowx).max(0) >> j.detailshift).min(j.viewwidth)
    };
    (b(k), b(k + 1))
}

fn work(s: &Shared) {
    let j = unsafe { (*s.job.get()).unwrap() };
    let nchunks = s.nchunks.load(Ordering::Relaxed);
    loop {
        let k = s.next.fetch_add(1, Ordering::Relaxed);
        if k >= nchunks {
            break;
        }
        let (lo, hi) = chunk_range(&j, nchunks, k);
        unsafe { execute(&j, lo, hi) };
    }
}

extern "C" {
    fn sched_getcpu() -> i32;
    fn sched_setaffinity(pid: i32, cpusetsize: usize, mask: *const u64) -> i32;
}

fn parse_list(s: &str) -> Vec<usize> {
    let mut v = Vec::new();
    for part in s.trim().split(',') {
        if let Some((a, b)) = part.split_once('-') {
            if let (Ok(a), Ok(b)) = (a.parse::<usize>(), b.parse::<usize>()) {
                v.extend(a..=b);
            }
        } else if let Ok(a) = part.parse::<usize>() {
            v.push(a);
        }
    }
    v
}

/// CPUs to use: the current one first, then the other physical cores sharing its L3 cache, then the rest.
fn cpu_order() -> Vec<usize> {
    let cur = unsafe { sched_getcpu() }.max(0) as usize;
    let read = |p: String| std::fs::read_to_string(p).unwrap_or_default();
    let primary = |c: usize| {
        let sib = parse_list(&read(format!("/sys/devices/system/cpu/cpu{}/topology/thread_siblings_list", c)));
        sib.first().map(|&f| f == c).unwrap_or(true)
    };
    let mut order = vec![cur];
    let l3 = parse_list(&read(format!("/sys/devices/system/cpu/cpu{}/cache/index3/shared_cpu_list", cur)));
    for c in l3 {
        if c != cur && primary(c) && !order.contains(&c) {
            order.push(c);
        }
    }
    let n = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1);
    for c in 0..n {
        if primary(c) && !order.contains(&c) {
            order.push(c);
        }
    }
    order
}

fn pin(cpu: usize) {
    let mut mask = [0u64; 16];
    if cpu < 1024 {
        mask[cpu / 64] |= 1 << (cpu % 64);
        unsafe { sched_setaffinity(0, std::mem::size_of_val(&mask), mask.as_ptr()) };
    }
}

impl Pool {
    pub fn new(n: usize) -> Pool {
        let order = if n > 1 { cpu_order() } else { Vec::new() };
        if n > 1 {
            pin(order[0]);
        }
        let n = n.max(1);
        let shared = Arc::new(Shared {
            gen: AtomicU64::new(0),
            done: AtomicUsize::new(0),
            next: AtomicUsize::new(0),
            nchunks: AtomicUsize::new(1),
            job: std::cell::UnsafeCell::new(None),
        });
        for i in 1..n {
            let s = shared.clone();
            let cpu = order.get(i).copied();
            std::thread::spawn(move || {
                if let Some(c) = cpu {
                    pin(c);
                }
                let mut seen = 0u64;
                loop {
                    let mut spins = 0u32;
                    loop {
                        let g = s.gen.load(Ordering::Acquire);
                        if g != seen {
                            seen = g;
                            break;
                        }
                        spins = spins.wrapping_add(1);
                        if spins < 1_000_000 {
                            std::hint::spin_loop();
                        } else {
                            std::thread::yield_now();
                        }
                    }
                    work(&s);
                    s.done.fetch_add(1, Ordering::AcqRel);
                }
            });
        }
        Pool { n, shared }
    }

    pub fn run(&mut self, job: &Job) {
        if self.n == 1 {
            unsafe { execute(job, 0, job.viewwidth) };
            return;
        }
        let s = &self.shared;
        unsafe { *s.job.get() = Some(*job) };
        let nchunks = self.n.min(5);
        s.nchunks.store(nchunks, Ordering::Relaxed);
        s.next.store(0, Ordering::Relaxed);
        s.done.store(0, Ordering::Relaxed);
        s.gen.fetch_add(1, Ordering::Release);
        work(s);
        while s.done.load(Ordering::Acquire) != self.n - 1 {
            std::hint::spin_loop();
        }
    }
}
