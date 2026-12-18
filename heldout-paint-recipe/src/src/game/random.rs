//! The two random sequences (chapter 02 §9).
use super::info::RNDTABLE;

#[derive(Clone, Default, Debug)]
pub struct Rng {
    pub prndindex: usize,
    pub rndindex: usize,
}

impl Rng {
    /// A draw from the game sequence.
    pub fn p_random(&mut self) -> i32 {
        self.prndindex = (self.prndindex + 1) & 0xff;
        RNDTABLE[self.prndindex] as i32
    }
    /// A display draw.
    pub fn m_random(&mut self) -> i32 {
        self.rndindex = (self.rndindex + 1) & 0xff;
        RNDTABLE[self.rndindex] as i32
    }
    /// Spread: (first - second).
    pub fn p_subrandom(&mut self) -> i32 {
        let a = self.p_random();
        let b = self.p_random();
        a - b
    }
    pub fn clear(&mut self) {
        self.prndindex = 0;
        self.rndindex = 0;
    }
}
