// Frame-indexed ring of slots: item n goes to slot n % cap. Waiting spins (then yields), no syscalls in the common case.
use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU64, Ordering};

pub struct Ring<T> {
    slots: Vec<(AtomicU64, UnsafeCell<Option<T>>)>,
    cap: u64,
    pub take: AtomicU64,
}

unsafe impl<T: Send> Sync for Ring<T> {}
unsafe impl<T: Send> Send for Ring<T> {}

#[inline]
pub fn backoff(spins: &mut u32) {
    *spins += 1;
    if *spins < 300 { std::hint::spin_loop(); }
    else if *spins < 330 { std::thread::yield_now(); }
    else { std::thread::sleep(std::time::Duration::from_micros(20)); }
}

impl<T> Ring<T> {
    pub fn new(cap: usize) -> Ring<T> {
        let mut slots = Vec::with_capacity(cap);
        for i in 0..cap { slots.push((AtomicU64::new(i as u64 * 2), UnsafeCell::new(None))); }
        Ring { slots, cap: cap as u64, take: AtomicU64::new(0) }
    }
    // slot state for item n: seq == 2n -> free for n, seq == 2n+1 -> holds n
    pub fn put(&self, n: u64, v: T) {
        let s = &self.slots[(n % self.cap) as usize];
        let mut spins = 0;
        while s.0.load(Ordering::Acquire) != 2 * n { backoff(&mut spins); }
        unsafe { *s.1.get() = Some(v); }
        s.0.store(2 * n + 1, Ordering::Release);
    }
    /// wait for item n; None if n >= limit (the number of items that will ever come)
    pub fn get(&self, n: u64, limit: &AtomicU64) -> Option<T> {
        let s = &self.slots[(n % self.cap) as usize];
        let mut spins = 0;
        loop {
            if s.0.load(Ordering::Acquire) == 2 * n + 1 { break; }
            if n >= limit.load(Ordering::Acquire) { return None; }
            backoff(&mut spins);
        }
        let v = unsafe { (*s.1.get()).take() };
        s.0.store(2 * (n + self.cap), Ordering::Release);
        v
    }
    /// claim the next item number (for several consumers)
    pub fn claim(&self) -> u64 { self.take.fetch_add(1, Ordering::AcqRel) }
}
