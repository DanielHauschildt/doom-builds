//! Single-producer, multi-consumer job ring without system calls on the hot path.
//! Consumers take tickets in order and wait (spin, then sleep briefly) on their own slot.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU64, Ordering};

#[repr(align(128))]
struct Slot<T> {
    /// ticket number + 1 of the job in the slot, or 0 if empty
    stamp: AtomicU64,
    val: UnsafeCell<Option<T>>,
}

pub struct Ring<T> {
    slots: Box<[Slot<T>]>,
    next_ticket: AtomicU64,
    /// number of jobs once the producer is done (u64::MAX before); written once
    end: AtomicU64,
    produced: UnsafeCell<u64>,
}

unsafe impl<T: Send> Sync for Ring<T> {}

fn backoff(spins: &mut u32) {
    *spins += 1;
    if *spins < 2000 {
        std::hint::spin_loop();
    } else {
        std::thread::sleep(std::time::Duration::from_micros(20));
    }
}

impl<T> Ring<T> {
    pub fn new(n: usize) -> Ring<T> {
        let slots = (0..n).map(|_| Slot { stamp: AtomicU64::new(0), val: UnsafeCell::new(None) }).collect();
        Ring { slots, next_ticket: AtomicU64::new(0), end: AtomicU64::new(u64::MAX), produced: UnsafeCell::new(0) }
    }

    /// Producer only: job number `seq` (0, 1, 2, ... in order).
    pub fn push(&self, seq: u64, v: T) {
        let s = &self.slots[(seq % self.slots.len() as u64) as usize];
        let mut spins = 0;
        while s.stamp.load(Ordering::Acquire) != 0 {
            backoff(&mut spins);
        }
        unsafe { *s.val.get() = Some(v) };
        s.stamp.store(seq + 1, Ordering::Release);
        unsafe { *self.produced.get() = seq + 1 };
    }

    pub fn close(&self) {
        self.end.store(unsafe { *self.produced.get() }, Ordering::Release);
    }

    /// Consumer: the next job and its number, or None when the producer is done.
    pub fn pop(&self) -> Option<(u64, T)> {
        let t = self.next_ticket.fetch_add(1, Ordering::AcqRel);
        let s = &self.slots[(t % self.slots.len() as u64) as usize];
        let mut spins = 0;
        loop {
            if s.stamp.load(Ordering::Acquire) == t + 1 {
                let v = unsafe { (*s.val.get()).take() };
                s.stamp.store(0, Ordering::Release);
                return v.map(|v| (t, v));
            }
            if self.end.load(Ordering::Acquire) <= t {
                return None;
            }
            backoff(&mut spins);
        }
    }
}
