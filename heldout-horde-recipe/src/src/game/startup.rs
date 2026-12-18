//! Command line handling and choosing what to begin with (chapter 01 §1).
use super::*;

impl Game {
    /// 01 §1.1 steps 3–5. Call once after `Game::new`.
    pub fn d_startup(&mut self) {
        let o = &self.opts;
        self.nomonsters = o.has("-nomonsters");
        self.respawnparm = o.has("-respawn");
        self.fastparm = o.has("-fast");
        if o.has("-altdeath") {
            self.deathmatch = 2;
        } else if o.has("-deathmatch") {
            self.deathmatch = 1;
        }
        self.nodrawers = o.has("-nodraw");
        if let Some(d) = o.value("-savedir") {
            self.savegame_dir = d;
        }
        if let Some(i) = o.check("-dup") {
            if let Some(v) = o.args.get(i + 1) {
                let n: i32 = v.chars().next().and_then(|c| c.to_digit(10)).map(|d| d as i32).unwrap_or(0);
                if n < 1 {
                    self.fatal("-dup must be at least 1");
                }
                self.ticdup = n;
            }
        }
        // turbo
        if let Some(i) = o.check("-turbo") {
            let mut scale = 200;
            if let Some(v) = o.args.get(i + 1) {
                scale = atoi(v);
            }
            self.turbo_scale = scale.clamp(10, 400);
        }
        let mut startskill = 2;
        let mut startepisode = 1;
        let mut startmap = 1;
        let mut autostart = false;
        if let Some(v) = o.value("-skill") {
            if let Some(c) = v.chars().next() {
                startskill = c as i32 - '1' as i32;
                autostart = true;
            }
        }
        if let Some(v) = o.value("-episode") {
            if let Some(c) = v.chars().next() {
                startepisode = c as i32 - '0' as i32;
                startmap = 1;
                autostart = true;
            }
        }
        if let Some(i) = o.check("-warp") {
            if let Some(v) = o.args.get(i + 1) {
                if self.is_doom2() {
                    startmap = atoi(v);
                } else {
                    startepisode = v.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
                    startmap = match o.args.get(i + 2) {
                        Some(m) if !m.starts_with('-') => m.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1),
                        _ => 1,
                    };
                }
                autostart = true;
            }
        }
        if self.deathmatch != 0 {
            if o.has("-avg") {
                self.timelimit = 20;
            } else if let Some(v) = o.value("-timer") {
                self.timelimit = atoi(&v);
            }
        }
        if o.has("-solo-net") {
            self.netgame = true;
        }
        if o.has("-devparm") {
            self.devparm = true;
        }
        // the recording to play is loaded as an extra lump
        let play = o.value("-playdemo").map(|n| (n, false)).or_else(|| o.value("-timedemo").map(|n| (n, true)));
        let record = o.value("-record");
        let loadgame = o.value("-loadgame");
        if let Some((name, timed)) = play {
            let lname = name.to_ascii_lowercase();
            let file = if lname.ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
            if std::path::Path::new(&file).exists() {
                let _ = self.wad.add_file(&file);
            }
            let base = std::path::Path::new(&file).file_name().unwrap().to_string_lossy().to_string();
            let base = base.split('.').next().unwrap_or("").to_string();
            self.singledemo = true;
            self.timingdemo = timed;
            if timed {
                self.nodrawers = self.opts.has("-nodraw");
            }
            self.g_defer_play_demo(&base);
            return;
        }
        if let Some(r) = &record {
            self.g_record_demo(r);
            autostart = true;
        }
        if let Some(s) = loadgame {
            self.g_load_game(atoi(&s));
        } else if autostart || self.netgame {
            self.g_init_new(startskill, startepisode, startmap);
        } else {
            self.d_start_title();
        }
        if record.is_some() {
            self.g_begin_recording();
        }
    }
}

/// C `atoi`: leading white space, sign, digits.
pub fn atoi(s: &str) -> i32 {
    let s = s.trim_start();
    let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else {
        (false, s.strip_prefix('+').unwrap_or(s))
    };
    let mut v: i64 = 0;
    for c in rest.chars() {
        match c.to_digit(10) {
            Some(d) => v = (v * 10 + d as i64).min(1 << 40),
            None => break,
        }
    }
    (if neg { -v } else { v }) as i32
}
