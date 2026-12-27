//! `-livestats <n>`: measurements of real-time play in the window (not part of the game).
use std::time::{Duration, Instant};

/// CPU time of the whole process in nanoseconds: the sum over all threads of /proc/self/task/*/schedstat
/// (Linux). None where that isn't available.
pub fn process_cpu_ns() -> Option<u64> {
    let mut total = 0u64;
    let mut any = false;
    for e in std::fs::read_dir("/proc/self/task").ok()? {
        let p = e.ok()?.path().join("schedstat");
        if let Ok(s) = std::fs::read_to_string(p) {
            if let Some(v) = s.split_whitespace().next().and_then(|v| v.parse::<u64>().ok()) {
                total += v;
                any = true;
            }
        }
    }
    if any { Some(total) } else { None }
}

pub struct LiveStats {
    pub until: i32,
    pub start: Instant,
    pub cpu0: Option<u64>,
    pub tics0: i32,
    pub started: bool,
    pub ready: Vec<f64>,
    pub wake: Vec<f64>,
    pub load_ms: f64,
    pub late: u32,
    pub together: u32,
    pub dropped: u32,
}

/// The moment time step `s` begins: the first whole millisecond at which ms × 35 ÷ 1000 reaches s (01 §3.5).
pub fn due(base: Instant, s: i64) -> Instant {
    base + Duration::from_millis(((s * 1000 + 34) / 35) as u64)
}

pub fn ms(d: Duration) -> f64 { d.as_secs_f64() * 1000.0 }

impl LiveStats {
    pub fn new(until: i32, base: Instant) -> Self {
        LiveStats { until, start: base, cpu0: None, tics0: 0, started: false, ready: vec![], wake: vec![], load_ms: 0.0, late: 0, together: 0, dropped: 0 }
    }

    pub fn begin(&mut self, gametic: i32) {
        if self.started { return; }
        self.started = true;
        self.cpu0 = process_cpu_ns();
        self.tics0 = gametic;
        phases_start();
    }

    fn three(v: &mut Vec<f64>) -> String {
        if v.is_empty() { return "0 0 0".into(); }
        v.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let q = |p: f64| v[(((v.len() - 1) as f64) * p).round() as usize];
        format!("{:.3} {:.3} {:.3}", q(0.5), q(0.99), v[v.len() - 1])
    }

    pub fn print(&mut self, gametic: i32) {
        let tics = (gametic - self.tics0).max(1) as f64;
        let cpu = match (self.cpu0, process_cpu_ns()) {
            (Some(a), Some(b)) => format!("{:.4}", (b - a) as f64 / 1e6 / tics),
            _ => "n/a".into(),
        };
        println!("cpu_ms_per_tic {}", cpu);
        println!("ready_ms {}", Self::three(&mut self.ready));
        println!("wake_ms {}", Self::three(&mut self.wake));
        println!("load_ms {:.3}", self.load_ms);
        println!("late {} together {} dropped {}", self.late, self.together, self.dropped);
        phases_print(tics);
    }
}

// ---------------------------------------------------------------- phase breakdown (env LIVESTATS_PHASES=1)
pub const PHASE_NAMES: [&str; 10] = ["events", "wait", "tics", "sound", "display", "rgb", "texupdate", "present", "other", "audiofeed"];

struct Phases { last_cpu: u64, last_wall: Instant, acc: [(u64, u64, u64); 10], on: bool }

thread_local! {
    static PHASES: std::cell::RefCell<Option<Phases>> = const { std::cell::RefCell::new(None) };
}

fn thread_cpu_ns() -> u64 {
    std::fs::read_to_string("/proc/thread-self/schedstat").ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse().ok())).unwrap_or(0)
}

pub fn phases_init() {
    if std::env::var_os("LIVESTATS_PHASES").is_none() { return; }
    PHASES.with(|p| *p.borrow_mut() = Some(Phases { last_cpu: thread_cpu_ns(), last_wall: Instant::now(), acc: [(0, 0, 0); 10], on: false }));
}

/// The time since the last mark belongs to phase `i`.
pub fn mark(i: usize) {
    PHASES.with(|p| {
        if let Some(ph) = p.borrow_mut().as_mut() {
            let c = thread_cpu_ns();
            let w = Instant::now();
            if ph.on {
                ph.acc[i].0 += c - ph.last_cpu;
                ph.acc[i].1 += (w - ph.last_wall).as_nanos() as u64;
                ph.acc[i].2 += 1;
            }
            ph.last_cpu = c;
            ph.last_wall = w;
        }
    });
}

pub fn phases_start() { PHASES.with(|p| if let Some(ph) = p.borrow_mut().as_mut() { ph.on = true; }); mark(8); }

pub fn phases_print(tics: f64) {
    PHASES.with(|p| {
        if let Some(ph) = p.borrow().as_ref() {
            let mut tot = 0u64;
            for (i, (c, w, n)) in ph.acc.iter().enumerate() {
                tot += c;
                println!("phase {:10} cpu_ms_per_tic {:.4} wall_ms_per_tic {:.4} calls_per_tic {:.2}", PHASE_NAMES[i], *c as f64 / 1e6 / tics, *w as f64 / 1e6 / tics, *n as f64 / tics);
            }
            println!("phase main_thread_total cpu_ms_per_tic {:.4}", tot as f64 / 1e6 / tics);
            // CPU per thread since its start (whole run), by name
            let mut byname: std::collections::BTreeMap<String, (u64, u32)> = Default::default();
            if let Ok(rd) = std::fs::read_dir("/proc/self/task") {
                for e in rd.flatten() {
                    let name = std::fs::read_to_string(e.path().join("comm")).unwrap_or_default().trim().to_string();
                    let ns = std::fs::read_to_string(e.path().join("schedstat")).ok()
                        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse::<u64>().ok())).unwrap_or(0);
                    let en = byname.entry(name).or_default();
                    en.0 += ns;
                    en.1 += 1;
                }
            }
            for (n, (ns, c)) in byname { println!("thread {:16} x{:<3} cpu_ms_total {:.1}", n, c, ns as f64 / 1e6); }
        }
    });
}

/// Test hook (env DOOMRS_PRESENT_LOG=file): FNV-1a hash of the colors handed to SDL, as R, G, B bytes per pixel.
pub fn present_log(gametic: i32, rgb: impl Iterator<Item = u8>) {
    thread_local! { static F: std::cell::RefCell<Option<std::fs::File>> = std::cell::RefCell::new(
        std::env::var("DOOMRS_PRESENT_LOG").ok().and_then(|p| std::fs::File::create(p).ok())); }
    F.with(|f| {
        if let Some(f) = f.borrow_mut().as_mut() {
            let mut h: u64 = 0xcbf29ce484222325;
            for b in rgb { h ^= b as u64; h = h.wrapping_mul(0x100000001b3); }
            use std::io::Write;
            let _ = writeln!(f, "{} {:016x}", gametic, h);
        }
    });
}
pub fn present_log_on() -> bool { std::env::var_os("DOOMRS_PRESENT_LOG").is_some() }
