//! The IWAD DEHACKED lump subset (spec 15).
use crate::game::Game;

impl Game {
    pub fn load_dehacked(&mut self) {
        let Some(n) = self.wad.check_num("DEHACKED") else { return };
        let text: String = self.wad.data(n).iter().map(|&b| b as char).collect();
        let mut block = String::new();
        let mut frame: Option<usize> = None;
        let mut lines = text.lines();
        while let Some(raw) = lines.next() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') { continue; }
            let w: Vec<&str> = line.split_whitespace().collect();
            if line.starts_with('[') {
                block = line.to_ascii_uppercase();
                frame = None;
                continue;
            }
            if !line.contains('=') && !(block == "[PARS]" && w[0].eq_ignore_ascii_case("par")) {
                block = w[0].to_ascii_lowercase();
                frame = if block == "frame" { w.get(1).and_then(|s| s.parse().ok()) } else { None };
                continue;
            }
            match block.as_str() {
                "frame" => {
                    let (k, v) = line.split_once('=').unwrap();
                    let (Some(f), Ok(v)) = (frame, v.trim().parse::<i32>()) else { continue };
                    let Some(s) = self.states.get_mut(f) else { continue };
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
                "[PARS]" => {
                    let v: Vec<i32> = line.split('#').next().unwrap().split_whitespace().skip(1).filter_map(|s| s.parse().ok()).collect();
                    match v[..] {
                        [e, m, s] => self.pars.push((e, m, s)),
                        [m, s] => self.pars.push((0, m, s)),
                        _ => {}
                    }
                }
                "[STRINGS]" => {
                    let (k, v) = line.split_once('=').unwrap();
                    let mut v = v.trim().to_string();
                    while v.ends_with('\\') {
                        v.pop();
                        match lines.next() { Some(l) => v.push_str(l.trim()), None => break }
                    }
                    if let Some(s) = self.strings.get_mut(k.trim()) { *s = v.replace("\\n", "\n"); }
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    /// Spec 15 verification; skipped when the IWAD is not at hand.
    #[test]
    fn freedoom2_lump() {
        let path = std::env::var("FREEDOOM2").unwrap_or("/home/doombuild12/spec/iwads/freedoom2.wad".into());
        let mut wad = crate::wad::Wad::new();
        if wad.add_file(&path).is_err() { eprintln!("{} not found, skipped", path); return; }
        let g = crate::game::Game::new(wad, &path, None, false);
        assert_eq!((g.states[47].tics, g.states[48].tics, g.states[185].frame), (4, 3, 32773));
    }
}
