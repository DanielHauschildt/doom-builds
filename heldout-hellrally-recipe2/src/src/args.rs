//! Command line (chapter 01 §1.2).
pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(mut words: Vec<String>) -> Args {
        // response files
        let mut out = Vec::new();
        let mut i = 0;
        while i < words.len() {
            let w = words[i].clone();
            let file = if let Some(f) = w.strip_prefix('@') {
                Some(f.to_string())
            } else if w.eq_ignore_ascii_case("-response") && i + 1 < words.len() {
                i += 1;
                Some(words[i].clone())
            } else {
                None
            };
            match file {
                Some(f) => {
                    let text = std::fs::read_to_string(&f).unwrap_or_else(|_| crate::fatal(&format!("No such response file: {}", f)));
                    let mut cur = String::new();
                    let mut inq = false;
                    let mut has = false;
                    for ch in text.chars() {
                        if ch == '"' {
                            inq = !inq;
                            has = true;
                        } else if ch.is_whitespace() && !inq {
                            if has {
                                out.push(std::mem::take(&mut cur));
                                has = false;
                            }
                        } else {
                            cur.push(ch);
                            has = true;
                        }
                    }
                    if inq {
                        crate::fatal("Quotes unclosed in response file");
                    }
                    if has {
                        out.push(cur);
                    }
                }
                None => out.push(w),
            }
            i += 1;
        }
        if out.len() >= 100 {
            crate::fatal("Too many words in the command line");
        }
        words = out;
        Args { words }
    }
    pub fn index(&self, name: &str) -> Option<usize> {
        self.words.iter().skip(1).position(|w| w.eq_ignore_ascii_case(name)).map(|i| i + 1)
    }
    pub fn has(&self, name: &str) -> bool {
        self.index(name).is_some()
    }
    /// The value after an option (None if the option is missing or nothing follows).
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.index(name)?;
        self.words.get(i + 1).cloned()
    }
    pub fn values(&self, name: &str) -> Vec<String> {
        let Some(i) = self.index(name) else { return vec![] };
        self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}
