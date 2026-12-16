// IWAD DEHACKED subset (spec ch15)
use crate::game::Game;

impl Game {
    pub fn apply_dehacked(&mut self, text: &str) {
        #[derive(PartialEq)]
        enum Block { None, Frame(usize), Pars, Strings, Skip }
        let mut block = Block::None;
        let lines: Vec<&str> = text.split('\n').collect();
        let mut i = 0;
        while i < lines.len() {
            let raw = lines[i].trim_end_matches('\r');
            i += 1;
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            // header detection
            let lower = line.to_ascii_lowercase();
            if !line.contains('=') || lower.starts_with("[") || lower.starts_with("par ") {
                let mut words = line.split_whitespace();
                let first = words.next().unwrap_or("");
                match first.to_ascii_lowercase().as_str() {
                    "frame" => {
                        if let Some(Ok(n)) = words.next().map(|w| w.parse::<usize>()) { block = Block::Frame(n); continue; }
                    }
                    "[pars]" => { block = Block::Pars; continue; }
                    "[strings]" => { block = Block::Strings; continue; }
                    "par" if block == Block::Pars => {
                        let nums: Vec<i32> = line.split('#').next().unwrap().split_whitespace().skip(1).filter_map(|w| w.parse().ok()).collect();
                        if nums.len() == 3 {
                            let (e, m, s) = (nums[0], nums[1], nums[2]);
                            if (0..4).contains(&e) && (0..10).contains(&m) { self.pars[e as usize][m as usize] = s; }
                        } else if nums.len() == 2 {
                            let (m, s) = (nums[0], nums[1]);
                            if (1..=32).contains(&m) { self.cpars[(m - 1) as usize] = s; }
                        }
                        continue;
                    }
                    "patch" | "doom" => continue,
                    _ => {}
                }
                if !line.contains('=') {
                    // any other header: skip its block
                    block = Block::Skip;
                    continue;
                }
            }
            let (k, v) = match line.split_once('=') { Some((k, v)) => (k.trim(), v.trim()), None => continue };
            match block {
                Block::Frame(n) => {
                    if n >= self.states.len() { continue; }
                    let val: i32 = match v.parse() { Ok(x) => x, Err(_) => continue };
                    let st = &mut self.states[n];
                    match k.to_ascii_lowercase().as_str() {
                        "sprite number" => st.sprite = val,
                        "sprite subnumber" => st.frame = val,
                        "duration" => st.tics = val,
                        "next frame" => st.nextstate = val,
                        "unknown 1" => st.misc1 = val,
                        "unknown 2" => st.misc2 = val,
                        _ => {}
                    }
                }
                Block::Strings => {
                    let name = k.to_string();
                    let mut value = String::new();
                    let mut cur = v.to_string();
                    loop {
                        if cur.ends_with('\\') {
                            cur.pop();
                            value.push_str(&cur);
                            if i < lines.len() {
                                cur = lines[i].trim_end_matches('\r').trim_start().to_string();
                                i += 1;
                                continue;
                            }
                            break;
                        } else {
                            value.push_str(&cur);
                            break;
                        }
                    }
                    let value = value.replace("\\n", "\n");
                    if crate::strings::STRING_NAMES.contains(&name.as_str()) {
                        self.strings.insert(name, value);
                    }
                }
                _ => {}
            }
        }
    }
}
