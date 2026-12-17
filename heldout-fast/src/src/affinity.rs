// Keep the picture pipeline inside one L3 domain (CCD); the game thread gets a core of its own.
extern "C" {
    fn sched_setaffinity(pid: i32, size: usize, mask: *const u8) -> i32;
    fn sched_getcpu() -> i32;
}

fn parse_list(s: &str) -> Vec<usize> {
    let mut v = Vec::new();
    for part in s.trim().split(',') {
        if part.is_empty() { continue; }
        let mut it = part.split('-');
        let a: usize = match it.next().and_then(|x| x.parse().ok()) { Some(a) => a, None => continue };
        let b: usize = it.next().and_then(|x| x.parse().ok()).unwrap_or(a);
        for c in a..=b { v.push(c); }
    }
    v
}

fn read(path: String) -> Option<String> { std::fs::read_to_string(path).ok() }

pub struct Plan { pub main: Vec<usize>, pub others: Vec<usize> }

/// CPUs for the game thread and for all other threads, or None if the topology is unknown
pub fn plan() -> Option<Plan> {
    let cpu = unsafe { sched_getcpu() };
    if cpu < 0 { return None; }
    let dom = parse_list(&read(format!("/sys/devices/system/cpu/cpu{}/cache/index3/shared_cpu_list", cpu))?);
    if dom.len() < 4 { return None; }
    let main_core = parse_list(&read(format!("/sys/devices/system/cpu/cpu{}/topology/thread_siblings_list", dom[0]))?);
    let others: Vec<usize> = dom.iter().copied().filter(|c| !main_core.contains(c)).collect();
    if others.is_empty() { return None; }
    Some(Plan { main: vec![main_core[0]], others })
}

pub fn pin(cpus: &[usize]) {
    let mut mask = [0u8; 128];
    for &c in cpus { if c < 1024 { mask[c / 8] |= 1 << (c % 8); } }
    unsafe { sched_setaffinity(0, 128, mask.as_ptr()); }
}
