//! UI strings (spec 10 Appendix A) and the IWAD DEHACKED subset (spec 15).
use crate::tables::State;
use std::collections::HashMap;

static STRINGS: &str = include_str!("../data/strings.txt");

/// Bytes (Latin-1) are kept as chars so that every char maps to one byte.
fn unescape(s: &str) -> String {
    let mut o = String::new();
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c == '\\' {
            match it.next() {
                Some('n') => o.push('\n'),
                Some(x) => o.push(x),
                None => {}
            }
        } else {
            o.push(c)
        }
    }
    o
}

pub fn default_strings() -> HashMap<String, String> {
    let mut m = HashMap::new();
    for l in STRINGS.lines() {
        if let Some((k, v)) = l.split_once(" = \"") {
            m.insert(k.to_string(), unescape(v.strip_suffix('"').unwrap_or(v)));
        }
    }
    m
}

pub fn apply(
    lump: &[u8],
    states: &mut [State],
    strings: &mut HashMap<String, String>,
    pars: &mut [[i32; 10]; 5],
    cpars: &mut [i32; 32],
) {
    let text: String = lump.iter().filter(|&&b| b != b'\r').map(|&b| b as char).collect();
    let mut block = "";
    let mut frame = usize::MAX;
    let mut lines = text.split('\n');
    while let Some(raw) = lines.next() {
        let l = raw.trim();
        if l.is_empty() || l.starts_with('#') {
            continue;
        }
        if block == "strings" && !l.starts_with('[') {
            if let Some((k, v)) = l.split_once('=') {
                let mut v = v.trim_start().to_string();
                while v.ends_with('\\') {
                    v.pop();
                    match lines.next() {
                        Some(n) => v.push_str(n.trim()),
                        None => break,
                    }
                }
                let k = k.trim();
                if strings.contains_key(k) {
                    strings.insert(k.to_string(), unescape(&v));
                }
                continue;
            }
        }
        match l.split_once('=') {
            Some((k, v)) => {
                if block != "frame" || frame >= states.len() {
                    continue;
                }
                let Ok(v) = v.trim().parse::<i32>() else { continue };
                let s = &mut states[frame];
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
            None => {
                if block == "pars" && l.to_ascii_lowercase().starts_with("par ") {
                    let n: Vec<i32> = l.split('#').next().unwrap().split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
                    match n[..] {
                        [e, m, s] if (1..5).contains(&e) && (1..10).contains(&m) => pars[e as usize][m as usize] = s,
                        [m, s] if (1..33).contains(&m) => cpars[m as usize - 1] = s,
                        _ => {}
                    }
                    continue;
                }
                let mut w = l.split_whitespace();
                let h = w.next().unwrap().to_ascii_lowercase();
                block = match h.as_str() {
                    "frame" => {
                        frame = w.next().and_then(|x| x.parse().ok()).unwrap_or(usize::MAX);
                        "frame"
                    }
                    "[pars]" => "pars",
                    "[strings]" => "strings",
                    _ => "skip",
                };
            }
        }
    }
}
