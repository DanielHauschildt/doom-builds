//! The command line (chapter 01 §1.2), with response files.
pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(raw: Vec<String>) -> Args {
        let mut words = Vec::new();
        let mut it = raw.into_iter();
        let mut pending: Vec<String> = Vec::new();
        loop {
            let w = if let Some(w) = pending.pop() { w } else if let Some(w) = it.next() { w } else { break };
            let file = if let Some(f) = w.strip_prefix('@') {
                Some(f.to_string())
            } else if w.eq_ignore_ascii_case("-response") {
                it.next()
            } else {
                None
            };
            match file {
                Some(f) => {
                    let text = std::fs::read_to_string(&f).unwrap_or_else(|_| crate::fatal(&format!("No such response file: {}", f)));
                    let mut ws = Vec::new();
                    let mut cur = String::new();
                    let mut inq = false;
                    let mut has = false;
                    for c in text.chars() {
                        if c == '"' {
                            inq = !inq;
                            has = true;
                        } else if c.is_whitespace() && !inq {
                            if has {
                                ws.push(std::mem::take(&mut cur));
                                has = false;
                            }
                        } else {
                            cur.push(c);
                            has = true;
                        }
                    }
                    if inq {
                        crate::fatal("unclosed quote in response file");
                    }
                    if has {
                        ws.push(cur);
                    }
                    for x in ws.into_iter().rev() {
                        pending.push(x);
                    }
                }
                None => words.push(w),
            }
            if words.len() >= 100 {
                crate::fatal("too many command line words");
            }
        }
        Args { words }
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.words.iter().skip(1).position(|w| w.eq_ignore_ascii_case(name)).map(|p| p + 1)
    }

    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }

    pub fn value(&self, name: &str) -> Option<String> {
        let p = self.check(name)?;
        self.words.get(p + 1).cloned()
    }

    /// All words after the option up to the next one starting with '-'.
    pub fn values(&self, name: &str) -> Vec<String> {
        let Some(p) = self.check(name) else { return Vec::new() };
        self.words[p + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}
