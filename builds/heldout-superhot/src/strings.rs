//! UI strings (chapter 10 appendix A) and the DEHACKED subset of chapter 15.
use crate::game::Game;
use crate::strings_data::STRINGS;
use std::collections::HashMap;

#[derive(Default)]
pub struct Strings { over: HashMap<String, String>, pub pars1: HashMap<(i32, i32), i32>, pub pars2: HashMap<i32, i32> }
impl Strings {
    pub fn get(&self, id: &str) -> String {
        if let Some(s) = self.over.get(id) { return s.clone(); }
        match STRINGS.binary_search_by(|e| e.0.cmp(id)) { Ok(i) => STRINGS[i].1.to_string(), Err(_) => String::new() }
    }
}
fn unescape(s: &str) -> String { s.replace("\\n", "\n") }

impl Game {
    pub fn load_dehacked(&mut self) {
        let n = self.wad.check("DEHACKED");
        if n < 0 { return; }
        let text: String = self.wad.data(n as usize).iter().map(|&b| b as char).collect();
        self.apply_dehacked(&text);
    }
    fn apply_dehacked(&mut self, text: &str) {
        #[derive(PartialEq)]
        enum Sec { None, Frame(usize), Pars, Strings }
        let mut sec = Sec::None;
        let mut it = text.lines();
        while let Some(raw) = it.next() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let low = line.to_ascii_lowercase();
            if low.starts_with('[') {
                sec = match low.as_str() { "[pars]" => Sec::Pars, "[strings]" => Sec::Strings, _ => Sec::None };
                continue;
            }
            if sec == Sec::Strings {
                let Some((k, v)) = line.split_once('=') else { continue };
                let (k, mut v) = (k.trim().to_string(), v.trim().to_string());
                while v.ends_with('\\') {
                    v.pop();
                    match it.next() { Some(c) => v.push_str(c.trim()), None => break }
                }
                if STRINGS.binary_search_by(|e| e.0.cmp(&k)).is_ok() { self.strings.over.insert(k, unescape(&v)); }
                continue;
            }
            if sec == Sec::Pars {
                let l = low.split('#').next().unwrap_or("");
                let mut w = l.split_whitespace();
                if w.next() == Some("par") {
                    let v: Vec<i32> = w.filter_map(|x| x.parse().ok()).collect();
                    match v[..] { [e, m, s] => { self.strings.pars1.insert((e, m), s); } [m, s] => { self.strings.pars2.insert(m, s); } _ => {} }
                    continue;
                }
            }
            if let Some((k, v)) = line.split_once('=') {
                if let (Sec::Frame(n), Ok(v)) = (&sec, v.trim().parse::<i32>()) {
                    let Some(s) = self.states.get_mut(*n) else { continue };
                    match k.trim().to_ascii_lowercase().as_str() {
                        "sprite number" => s.sprite = v,
                        "sprite subnumber" => s.frame = v,
                        "duration" => s.tics = v,
                        "next frame" => s.next = v as usize,
                        "unknown 1" => s.misc1 = v,
                        "unknown 2" => s.misc2 = v,
                        _ => {}
                    }
                }
                continue;
            }
            let mut w = low.split_whitespace();
            sec = match (w.next(), w.next().and_then(|n| n.parse().ok())) { (Some("frame"), Some(n)) => Sec::Frame(n), _ => Sec::None };
        }
    }
}
