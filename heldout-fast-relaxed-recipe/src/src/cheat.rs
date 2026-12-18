// Cheats (chapter 01 §9).
#[derive(Clone)]
pub struct CheatState {
    /// (original code, current key sequence)
    pub codes: Vec<(&'static str, Vec<u8>)>,
    pub progress: Vec<usize>,
}
impl CheatState {
    pub fn new() -> CheatState {
        let codes: Vec<(&'static str, Vec<u8>)> =
            crate::dehacked::CHEAT_NAMES.iter().map(|&(_, c)| (c, c.as_bytes().to_vec())).collect();
        let n = codes.len();
        CheatState { codes, progress: vec![0; n] }
    }
    pub fn set_code(&mut self, orig: &str, code: Vec<u8>) {
        for c in self.codes.iter_mut() {
            if c.0 == orig {
                c.1 = code.clone();
            }
        }
    }
}
