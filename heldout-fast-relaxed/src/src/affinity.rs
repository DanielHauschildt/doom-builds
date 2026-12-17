//! CPU placement: the game thread gets a core of its own (its SMT sibling stays free),
//! the drawing threads share the rest.

unsafe extern "C" {
    fn sched_getaffinity(pid: i32, size: usize, mask: *mut u64) -> i32;
    fn sched_setaffinity(pid: i32, size: usize, mask: *const u64) -> i32;
}

pub type CpuSet = [u64; 16];

pub fn allowed() -> Option<CpuSet> {
    let mut m = [0u64; 16];
    let r = unsafe { sched_getaffinity(0, std::mem::size_of::<CpuSet>(), m.as_mut_ptr()) };
    (r == 0).then_some(m)
}

pub fn set(m: &CpuSet) {
    unsafe { sched_setaffinity(0, std::mem::size_of::<CpuSet>(), m.as_ptr()) };
}

pub fn count(m: &CpuSet) -> usize {
    m.iter().map(|w| w.count_ones() as usize).sum()
}

fn siblings(cpu: usize) -> Vec<usize> {
    cpu_list(&format!("/sys/devices/system/cpu/cpu{}/topology/thread_siblings_list", cpu), cpu)
}

/// CPUs sharing the last-level cache with `cpu`.
fn l3_mates(cpu: usize) -> Vec<usize> {
    cpu_list(&format!("/sys/devices/system/cpu/cpu{}/cache/index3/shared_cpu_list", cpu), cpu)
}

fn cpu_list(p: &str, cpu: usize) -> Vec<usize> {
    let mut v = Vec::new();
    if let Ok(s) = std::fs::read_to_string(p) {
        for part in s.trim().split(',') {
            let mut it = part.split('-');
            let a: Option<usize> = it.next().and_then(|x| x.parse().ok());
            let b: Option<usize> = it.next().and_then(|x| x.parse().ok());
            match (a, b) {
                (Some(a), Some(b)) => v.extend(a..=b),
                (Some(a), None) => v.push(a),
                _ => {}
            }
        }
    }
    if v.is_empty() {
        v.push(cpu);
    }
    v
}

/// Returns (cpu set for the game thread, cpu set for the drawing threads), if there are enough CPUs.
pub fn split() -> Option<(CpuSet, CpuSet)> {
    let all = allowed()?;
    if count(&all) < 4 {
        return None;
    }
    let first = (0..1024).find(|&c| all[c / 64] >> (c % 64) & 1 != 0)?;
    let mut main = [0u64; 16];
    main[first / 64] |= 1 << (first % 64);
    // keep the drawing threads off the game thread's core and, if there are enough other
    // CPUs, off its whole L3 cache (drawing would push the game data out of it)
    let without = |cpus: Vec<usize>| {
        let mut rest = all;
        for c in cpus {
            if c < 1024 {
                rest[c / 64] &= !(1 << (c % 64));
            }
        }
        rest
    };
    let rest = without(l3_mates(first));
    if count(&rest) >= 8 {
        return Some((main, rest));
    }
    let rest = without(siblings(first));
    (count(&rest) > 0).then_some((main, rest))
}
