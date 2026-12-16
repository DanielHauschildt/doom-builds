//! UI strings and the DEHACKED subset of spec ch15.
use crate::game::Game;
use crate::strings_data::DEFAULT_STRINGS;
use std::collections::HashMap;

pub struct Strings(HashMap<&'static str, String>);

impl Default for Strings {
    fn default() -> Self {
        Strings(DEFAULT_STRINGS.iter().map(|&(k, v)| (k, v.to_string())).collect())
    }
}

impl Strings {
    pub fn get(&self, name: &str) -> &str {
        self.0.get(name).map(|s| s.as_str()).unwrap_or("")
    }
    fn set(&mut self, name: &str, v: String) {
        if let Some(s) = self.0.get_mut(name) {
            *s = v;
        }
    }
}

#[derive(PartialEq)]
enum Block {
    Skip,
    Frame(usize),
    Pars,
    Strings,
}

pub fn apply(g: &mut Game, text: &[u8]) {
    let text: String = text.iter().map(|&b| b as char).collect();
    let mut block = Block::Skip;
    let mut lines = text.lines();
    while let Some(raw) = lines.next() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.eq_ignore_ascii_case("[PARS]") {
            block = Block::Pars;
            continue;
        }
        if line.eq_ignore_ascii_case("[STRINGS]") {
            block = Block::Strings;
            continue;
        }
        if line.starts_with('[') {
            block = Block::Skip;
            continue;
        }
        if block == Block::Pars && line.to_ascii_lowercase().starts_with("par") {
            let body = line.split('#').next().unwrap_or("");
            let n: Vec<i32> = body.split_whitespace().skip(1).map_while(|t| t.parse().ok()).collect();
            match n[..] {
                [e, m, s] if (1..=4).contains(&e) && (1..=9).contains(&m) => g.pars[e as usize][m as usize] = s,
                [m, s] if (1..=32).contains(&m) => g.cpars[m as usize - 1] = s,
                _ => {}
            }
            continue;
        }
        let Some((key, val)) = line.split_once('=') else {
            // a block header such as "Frame 47"
            let mut w = line.split_whitespace();
            block = match (w.next(), w.next().and_then(|n| n.parse::<usize>().ok())) {
                (Some("Frame"), Some(n)) if n < g.states.len() => Block::Frame(n),
                _ => Block::Skip,
            };
            continue;
        };
        let (key, val) = (key.trim(), val.trim());
        match block {
            Block::Frame(n) => {
                let Ok(v) = val.parse::<i32>() else { continue };
                let st = &mut g.states[n];
                match key {
                    "Sprite number" => st.sprite = v,
                    "Sprite subnumber" => st.frame = v,
                    "Duration" => st.tics = v,
                    "Next frame" => st.next = v as usize,
                    "Unknown 1" => st.misc1 = v,
                    "Unknown 2" => st.misc2 = v,
                    _ => {}
                }
            }
            Block::Strings => {
                let mut v = val.to_string();
                while v.ends_with('\\') {
                    v.pop();
                    match lines.next() {
                        Some(l) => v.push_str(l.trim()),
                        None => break,
                    }
                }
                g.strings.set(key, v.replace("\\n", "\n"));
            }
            _ => {}
        }
    }
}
