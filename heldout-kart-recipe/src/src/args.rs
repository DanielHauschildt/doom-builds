//! Chapter 01 §1.2: the command line.
pub struct Args {
    pub words: Vec<String>,
}

fn split_words(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut inq = false;
    let mut has = false;
    for c in text.chars() {
        if c == '"' {
            inq = !inq;
            has = true;
        } else if c.is_whitespace() && !inq {
            if has {
                out.push(std::mem::take(&mut cur));
                has = false;
            }
        } else {
            cur.push(c);
            has = true;
        }
    }
    if inq {
        crate::fatal("Quotes unclosed in response file");
    }
    if has {
        out.push(cur);
    }
    out
}

impl Args {
    pub fn from_env() -> Args {
        let raw: Vec<String> = std::env::args().collect();
        let mut words = vec![raw[0].clone()];
        let mut i = 1;
        while i < raw.len() {
            let w = &raw[i];
            let file = if let Some(f) = w.strip_prefix('@') {
                Some(f.to_string())
            } else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
                i += 1;
                Some(raw[i].clone())
            } else {
                None
            };
            match file {
                Some(f) => {
                    let text = std::fs::read_to_string(&f)
                        .unwrap_or_else(|_| crate::fatal(&format!("No such response file: {}", f)));
                    words.extend(split_words(&text));
                }
                None => words.push(w.clone()),
            }
            i += 1;
        }
        if words.len() > 100 {
            crate::fatal("Too many arguments");
        }
        Args { words }
    }

    pub fn find(&self, name: &str) -> Option<usize> {
        self.words.iter().skip(1).position(|w| w.eq_ignore_ascii_case(name)).map(|i| i + 1)
    }
    pub fn has(&self, name: &str) -> bool {
        self.find(name).is_some()
    }
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.find(name)?;
        self.words.get(i + 1).cloned()
    }
    /// all following words up to the next one beginning with '-'
    pub fn values(&self, name: &str) -> Vec<String> {
        let Some(i) = self.find(name) else { return vec![] };
        self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect()
    }
}
