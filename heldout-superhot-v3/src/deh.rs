//! The DEHACKED subset of spec/15.
use crate::game::Game;

impl Game {
    /// Applies the patch in lump `l`
    pub fn apply_dehacked(&mut self, l: usize) {
        let text: String = self.wad.data(l).iter().map(|&b| b as char).collect();
        #[derive(PartialEq)]
        enum Block {
            Skip,
            Frame(usize),
            Pars,
            Strings,
        }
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
            if block == Block::Strings {
                let Some((k, v)) = line.split_once('=') else {
                    // "Frame 47", "Cheat 0": a block header ends the strings
                    let mut w = line.split_whitespace().skip(1);
                    let n = w.next().and_then(|n| n.parse::<usize>().ok()).filter(|_| w.next().is_none());
                    if let Some(n) = n {
                        let frame = line[..5.min(line.len())].eq_ignore_ascii_case("frame");
                        block = if frame && n < self.states.len() { Block::Frame(n) } else { Block::Skip };
                    }
                    continue;
                };
                let mut v = v.trim_start().to_string();
                while v.ends_with('\\') {
                    v.pop();
                    match lines.next() {
                        Some(n) => v.push_str(n.trim()),
                        None => break,
                    }
                }
                if let Some(s) = self.strings.get_mut(k.trim()) {
                    *s = v.replace("\\n", "\n");
                }
                continue;
            }
            if block == Block::Pars {
                let line = line.split('#').next().unwrap_or("");
                let w: Vec<&str> = line.split_whitespace().collect();
                if w.first().is_some_and(|k| k.eq_ignore_ascii_case("par")) {
                    let n: Vec<i32> = w[1..].iter().filter_map(|s| s.parse().ok()).collect();
                    match n[..] {
                        [e, m, s] if (1..=4).contains(&e) && (1..=9).contains(&m) => {
                            self.pars[e as usize][m as usize] = s
                        }
                        [m, s] if (1..=32).contains(&m) => self.cpars[m as usize - 1] = s,
                        _ => {}
                    }
                    continue;
                }
            }
            let Some((k, v)) = line.split_once('=') else {
                // "Name <number>" block header
                let mut w = line.split_whitespace();
                block = match (w.next(), w.next().and_then(|n| n.parse::<usize>().ok())) {
                    (Some(h), Some(n)) if h.eq_ignore_ascii_case("frame") && n < self.states.len() => Block::Frame(n),
                    _ => Block::Skip,
                };
                continue;
            };
            let (Block::Frame(n), Ok(v)) = (&block, v.trim().parse::<i32>()) else { continue };
            let st = &mut self.states[*n];
            match k.trim().to_ascii_lowercase().as_str() {
                "sprite number" => st.sprite = v,
                "sprite subnumber" => st.frame = v,
                "duration" => st.tics = v,
                "next frame" => st.next = v as usize,
                "unknown 1" => st.misc1 = v,
                "unknown 2" => st.misc2 = v,
                _ => {}
            }
        }
    }
}
