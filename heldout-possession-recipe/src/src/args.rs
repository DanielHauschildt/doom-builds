//! Command line (chapter 01 §1.2).
pub struct Args { pub words: Vec<String> }

impl Args {
    pub fn from_env() -> Args {
        let raw: Vec<String> = std::env::args().skip(1).collect();
        let mut words = Vec::new();
        let mut i = 0;
        while i < raw.len() {
            let w = &raw[i];
            if let Some(f) = w.strip_prefix('@') { words.extend(read_response(f)); }
            else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() { words.extend(read_response(&raw[i + 1])); i += 1; }
            else { words.push(w.clone()); }
            i += 1;
        }
        if words.len() >= 100 { crate::fatal("too many arguments"); }
        Args { words }
    }
    pub fn check(&self, name: &str) -> Option<usize> { self.words.iter().position(|w| w.eq_ignore_ascii_case(name)) }
    pub fn has(&self, name: &str) -> bool { self.check(name).is_some() }
    pub fn value(&self, name: &str) -> Option<&str> {
        let i = self.check(name)?;
        self.words.get(i + 1).map(|s| s.as_str())
    }
    /// All words after the option up to the next one starting with '-'.
    pub fn list(&self, name: &str) -> Vec<String> {
        let Some(i) = self.check(name) else { return vec![] };
        self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}

fn read_response(f: &str) -> Vec<String> {
    let Ok(text) = std::fs::read_to_string(f) else { crate::fatal(&format!("No such response file: {}", f)) };
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inq = false;
    let mut has = false;
    for c in text.chars() {
        if inq {
            if c == '"' { inq = false; } else { cur.push(c); }
        } else if c == '"' { inq = true; has = true; }
        else if c.is_whitespace() { if has { out.push(std::mem::take(&mut cur)); has = false; } }
        else { cur.push(c); has = true; }
    }
    if inq { crate::fatal("Quotes unclosed in response file"); }
    if has { out.push(cur); }
    out
}
