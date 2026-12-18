//! The two random sequences (02 §9).
use crate::tables::RNDTABLE;

#[derive(Clone, Default)]
pub struct Random { pub prnd: usize, pub rnd: usize }

impl Random {
    /// Game draw.
    #[inline]
    pub fn p(&mut self) -> i32 { self.prnd = (self.prnd + 1) & 0xff; RNDTABLE[self.prnd] as i32 }
    /// Display draw.
    #[inline]
    pub fn m(&mut self) -> i32 { self.rnd = (self.rnd + 1) & 0xff; RNDTABLE[self.rnd] as i32 }
    pub fn clear(&mut self) { self.prnd = 0; self.rnd = 0; }
    /// Spread: (first - second) << n
    #[inline]
    pub fn spread(&mut self, n: u32) -> i32 { let a = self.p(); let b = self.p(); (a - b) << n }
}
