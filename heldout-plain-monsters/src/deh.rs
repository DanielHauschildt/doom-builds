//! The IWAD DEHACKED subset (spec/15).
use crate::tables::State;
use std::collections::HashMap;

#[derive(Default)]
pub struct Deh {
    pub pars1: HashMap<(i32, i32), i32>,
    pub pars2: HashMap<i32, i32>,
    pub strings: HashMap<String, String>,
    pub cheats: HashMap<String, Vec<u8>>,
}
#[derive(PartialEq)]
enum Block {
    None,
    Frame(usize),
    Pars,
    Strings,
    Cheat,
}
impl Deh {
    pub fn apply(&mut self, lump: &[u8], states: &mut [State]) {
        let text: String = lump.iter().map(|&b| b as char).collect();
        let mut block = Block::None;
        let mut lines = text.lines();
        while let Some(raw) = lines.next() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let word = line.split_whitespace().next().unwrap_or("");
            // Header? (key = value lines and par lines are never headers)
            if line.starts_with('[') {
                block = match line.to_ascii_uppercase().as_str() {
                    "[PARS]" => Block::Pars,
                    "[STRINGS]" => Block::Strings,
                    _ => Block::None,
                };
                continue;
            }
            if !line.contains('=') && !(block == Block::Pars && word.eq_ignore_ascii_case("par")) {
                let n = line.split_whitespace().nth(1).and_then(|s| s.parse::<usize>().ok());
                block = match (word, n) {
                    ("Frame", Some(n)) if n < states.len() => Block::Frame(n),
                    ("Cheat", _) => Block::Cheat,
                    _ => Block::None,
                };
                continue;
            }
            match block {
                Block::None => {}
                Block::Pars => {
                    let body = line.split('#').next().unwrap_or("");
                    let v: Vec<i32> = body.split_whitespace().skip(1).map_while(|s| s.parse().ok()).collect();
                    match v[..] {
                        [e, m, s] => {
                            self.pars1.insert((e, m), s);
                        }
                        [m, s] => {
                            self.pars2.insert(m, s);
                        }
                        _ => {}
                    }
                }
                Block::Frame(n) => {
                    let Some((k, v)) = line.split_once('=') else { continue };
                    let Ok(v) = v.trim().parse::<i32>() else { continue };
                    let s = &mut states[n];
                    match k.trim().to_ascii_lowercase().as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                Block::Strings => {
                    let Some((k, v)) = line.split_once('=') else { continue };
                    let mut val = v.trim().to_string();
                    while val.ends_with('\\') {
                        val.pop();
                        match lines.next() {
                            Some(l) => val.push_str(l.trim()),
                            None => break,
                        }
                    }
                    self.strings.insert(k.trim().to_string(), val.replace("\\n", "\n"));
                }
                Block::Cheat => {
                    if let Some((k, v)) = line.split_once('=') {
                        let v: Vec<u8> = v.trim().chars().map(|c| c as u8).take_while(|&c| c != 0xff).collect();
                        self.cheats.insert(k.trim().to_ascii_lowercase(), v);
                    }
                }
            }
        }
    }
}
