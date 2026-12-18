// Texts (data/texts.json) with the replacements of a DEHACKED patch.
use crate::tables::TEXTS;

#[derive(Clone)]
pub struct Texts {
    pub v: Vec<String>,
}

impl Texts {
    pub fn new() -> Texts {
        Texts { v: TEXTS.iter().map(|t| t.2.to_string()).collect() }
    }
    pub fn index_of_key(key: &str) -> Option<usize> {
        TEXTS.iter().position(|t| t.0 == key)
    }
    pub fn index_of_patch(name: &str) -> Option<usize> {
        TEXTS.iter().position(|t| t.1 == Some(name))
    }
    /// Text by its key in texts.json.
    pub fn key(&self, key: &str) -> &str {
        match Self::index_of_key(key) {
            Some(i) => &self.v[i],
            None => panic!("unknown text key {key}"),
        }
    }
    /// Text by its patch name.
    pub fn get(&self, name: &str) -> &str {
        match Self::index_of_patch(name) {
            Some(i) => &self.v[i],
            None => panic!("unknown text name {name}"),
        }
    }
    /// A patch replaces the named text and every other text with the same wording.
    pub fn replace_by_name(&mut self, name: &str, new: &str) -> bool {
        let Some(i) = Self::index_of_patch(name) else { return false };
        let old = TEXTS[i].2;
        for (j, t) in TEXTS.iter().enumerate() {
            if t.2 == old {
                self.v[j] = new.to_string();
            }
        }
        true
    }
    /// Replace by original wording (the [Text] form).
    pub fn replace_by_text(&mut self, old: &str, new: &str) -> bool {
        let mut any = false;
        for (j, t) in TEXTS.iter().enumerate() {
            if t.2 == old {
                self.v[j] = new.to_string();
                any = true;
            }
        }
        any
    }
}
