//! Command line (chapter 01 §1.2).
use crate::wad::fatal;

pub struct Args { pub words: Vec<String> }

fn split_words(text: &str, out: &mut Vec<String>) {
    let mut chars = text.chars().peekable();
    loop {
        while matches!(chars.peek(), Some(c) if c.is_whitespace()) { chars.next(); }
        let Some(&c) = chars.peek() else { break; };
        let mut w = String::new();
        if c == '"' {
            chars.next();
            let mut closed = false;
            for c in chars.by_ref() { if c == '"' { closed = true; break; } w.push(c); }
            if !closed { fatal("Quotes unclosed in response file"); }
        } else {
            while let Some(&c) = chars.peek() { if c.is_whitespace() { break; } w.push(c); chars.next(); }
        }
        out.push(w);
    }
}

impl Args {
    pub fn from_env() -> Args {
        let raw: Vec<String> = std::env::args().collect();
        let mut words = vec![raw[0].clone()];
        let mut i = 1;
        while i < raw.len() {
            let w = &raw[i];
            let file = if let Some(f) = w.strip_prefix('@') { Some(f.to_string()) }
                else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() { i += 1; Some(raw[i].clone()) }
                else { None };
            if let Some(f) = file {
                let Ok(text) = std::fs::read_to_string(&f) else { fatal(&format!("No such response file: {}", f)); };
                split_words(&text, &mut words);
            } else { words.push(w.clone()); }
            i += 1;
        }
        if words.len() >= 100 { fatal("Too many command line arguments"); }
        Args { words }
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        (1..self.words.len()).find(|&i| self.words[i].eq_ignore_ascii_case(name))
    }
    pub fn has(&self, name: &str) -> bool { self.check(name).is_some() }
    /// The word following the option, if any.
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.words.get(i + 1).cloned()
    }
    pub fn values_after(&self, name: &str) -> Vec<String> {
        let Some(i) = self.check(name) else { return vec![]; };
        self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}
