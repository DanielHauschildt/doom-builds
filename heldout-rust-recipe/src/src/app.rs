//! The main loop and the platform (01 §3.5, §3.6): headless loop, SDL2 window, audio, screenshots.
use crate::defs::*;
use crate::game::*;
use crate::input::*;

#[derive(Clone, Copy, Debug)]
pub enum Event {
    KeyDown(usize),
    KeyUp(usize),
    Mouse { buttons: [bool; 3], dx: i32, dy: i32 },
}

pub struct Platform {
    pub shots: Vec<i32>,
    pub shotdir: String,
    pub windowed: bool,
    pub shotcount: i32,
    pub mouse_sensitivity: i32,
    pub usegamma: i32,
    pub screenblocks: i32,
    pub detaillevel: i32,
    pub quit_at: Option<i32>,
    pub exit_at: Vec<i32>,
    pub script: Vec<(i32, bool, usize)>,
    pub hash: bool,
    pub wav: Option<String>,
    pub nosfx: bool,
    pub save_at: Option<i32>,
    pub livestats: Option<i32>,
    pub level_loads: u64,
    pub in_melt: bool,
    pub last_load: std::time::Duration,
    pub wavbuf: Vec<i16>,
}

impl Default for Platform {
    fn default() -> Self { Platform { shots: vec![], shotdir: ".".into(), windowed: false, shotcount: 0, mouse_sensitivity: 5, usegamma: 0, screenblocks: 9, detaillevel: 0, quit_at: None, exit_at: vec![], script: vec![], hash: std::env::var("DOOMRS_HASH").is_ok(), wav: std::env::var("DOOMRS_WAV").ok(), wavbuf: vec![], nosfx: false, save_at: std::env::var("DOOMRS_SAVE_AT").ok().and_then(|v| v.parse().ok()), livestats: None, level_loads: 0, in_melt: false, last_load: std::time::Duration::ZERO } }
}

/// Minimal PNG writer (stored deflate blocks).
pub fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) -> std::io::Result<()> {
    fn crc32(data: &[u8]) -> u32 {
        let mut c = 0xffff_ffffu32;
        for &b in data {
            c ^= b as u32;
            for _ in 0..8 { c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }; }
        }
        !c
    }
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend_from_slice(data);
        out.extend_from_slice(&body);
        out.extend_from_slice(&crc32(&body).to_be_bytes());
    }
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]);
    }
    let mut z = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, b) in blocks.iter().enumerate() {
        z.push((i == blocks.len() - 1) as u8);
        z.extend_from_slice(&(b.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(b.len() as u16)).to_le_bytes());
        z.extend_from_slice(b);
    }
    let (mut a, mut bb) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; bb = (bb + a) % 65521; }
    z.extend_from_slice(&((bb << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out)
}

impl Game {
    /// Settings file (01 §8). Only the settings this engine uses are read; keys keep their defaults.
    pub fn load_config(&mut self, args: &crate::Args) {
        let path = args.value("-config").unwrap_or_else(|| "default.cfg".to_string());
        let text = match std::fs::read_to_string(&path) { Ok(t) => t, Err(_) => return };
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let (name, val) = match (it.next(), it.next()) { (Some(n), Some(v)) => (n, v), _ => continue };
            let v = if let Some(h) = val.strip_prefix("0x") { i32::from_str_radix(h, 16).ok() }
                else if val.len() > 1 && val.starts_with('0') { i32::from_str_radix(&val[1..], 8).ok() }
                else { val.parse().ok() };
            let v = match v { Some(v) => v, None => continue };
            match name {
                "mouse_sensitivity" => self.platform.mouse_sensitivity = v,
                "sfx_volume" => self.sound.sfx_volume = v,
                "music_volume" => self.sound.music_volume = v,
                "show_messages" => self.ui.hu.show_messages = v != 0,
                "screenblocks" => self.platform.screenblocks = v,
                "detaillevel" => self.platform.detaillevel = v,
                "snd_channels" => { self.sound.numchannels = v.max(1) as usize; self.sound.channels = vec![None; v.max(1) as usize]; }
                "usegamma" => self.platform.usegamma = v,
                _ => {}
            }
        }
    }

    pub fn init_display(&mut self, args: &crate::Args) {
        if let Ok(s) = std::env::var("DOOMRS_SHOTS") {
            self.platform.shots = s.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        }
        self.platform.quit_at = std::env::var("DOOMRS_QUIT_AT").ok().and_then(|v| v.parse().ok());
        if let Ok(s) = std::env::var("DOOMRS_EXIT_AT") { self.platform.exit_at = s.split(',').filter_map(|x| x.trim().parse().ok()).collect(); }
        if let Ok(s) = std::env::var("DOOMRS_INPUT") {
            // "tic:d29,tic:u29": key down / up by scan code at a game tic (headless testing)
            for item in s.split(',') {
                let mut it = item.split(':');
                if let (Some(t), Some(k)) = (it.next(), it.next()) {
                    if let (Ok(t), Ok(sc)) = (t.parse(), k[1..].parse()) { self.platform.script.push((t, k.starts_with('d'), sc)); }
                }
            }
        }
        if let Ok(d) = std::env::var("DOOMRS_SHOTDIR") { self.platform.shotdir = d; }
        self.platform.nosfx = args.has("-nosound") || args.has("-nosfx");
        self.platform.livestats = args.value("-livestats").and_then(|v| v.parse().ok());
        self.platform.windowed = !(self.opts.nodraw || args.has("-nowindow"));
        if self.platform.wav.is_some() { self.sound.enabled = true; }
        self.r_init();
        let (b, d) = (self.platform.screenblocks.clamp(3, 11), self.platform.detaillevel.clamp(0, 1));
        self.ui.menu.screensize = b - 3;
        self.ui.menu.detail = d;
        self.r_set_view_size(b, d);
    }

    /// The picture with the current palette as RGB.
    pub fn screen_rgb(&self, pixels: &[u8]) -> Vec<u8> {
        let pal = self.wad.lump_name("PLAYPAL");
        let base = (self.ui.disp.palette.clamp(0, 13) as usize) * 768;
        let g = self.platform.usegamma.clamp(0, 4) as usize;
        let mut out = Vec::with_capacity(pixels.len() * 3);
        for &p in pixels {
            for c in 0..3 {
                out.push(crate::info::GAMMATABLE[g][pal[base + p as usize * 3 + c] as usize] as u8);
            }
        }
        out
    }

    /// Writes the mixed sound of a headless run (testing).
    pub fn write_wav(&mut self) {
        let path = match &self.platform.wav { Some(p) => p.clone(), None => return };
        let data = &self.platform.wavbuf;
        let mut out = Vec::new();
        let n = (data.len() * 2) as u32;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + n).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&self.sound.output_rate.to_le_bytes());
        out.extend_from_slice(&(self.sound.output_rate * 4).to_le_bytes());
        out.extend_from_slice(&4u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&n.to_le_bytes());
        for v in data { out.extend_from_slice(&v.to_le_bytes()); }
        let _ = std::fs::write(path, out);
    }

    pub fn save_shot(&mut self, path: &str) {
        let rgb = self.screen_rgb(&self.r.screen);
        if let Err(e) = write_png(path, 320, 200, &rgb) { eprintln!("screenshot {}: {}", path, e); }
    }

    fn after_display(&mut self) {
        if self.platform.shots.contains(&self.gametic) {
            let p = format!("{}/shot{:06}.png", self.platform.shotdir, self.gametic);
            self.save_shot(&p);
        }
        if self.ui.screenshot_wanted {
            self.ui.screenshot_wanted = false;
            let mut n = self.platform.shotcount;
            while n < 100 && std::path::Path::new(&format!("ironhell{:02}.png", n)).exists() { n += 1; }
            self.platform.shotcount = n + 1;
            self.save_shot(&format!("ironhell{:02}.png", n));
        }
    }

    /// One report (01 §2.2).
    pub fn responder(&mut self, ev: Event) {
        if self.m_responder(ev) { return; }
        if let Event::KeyDown(SC_F12) = ev {
            if self.gamestate == GameState::Level && (self.opts.deathmatch == 0 || self.opts.singledemo) {
                loop {
                    self.displayplayer = (self.displayplayer + 1) % MAXPLAYERS;
                    if self.playeringame[self.displayplayer] || self.displayplayer == self.consoleplayer { break; }
                }
                self.st_view_changed();
                return;
            }
        }
        if self.gameaction == GameAction::Nothing && !self.opts.singledemo && (self.demoplayback || self.gamestate == GameState::DemoScreen) {
            let open = match ev { Event::KeyDown(_) => true, Event::Mouse { buttons, .. } => buttons.iter().any(|&b| b), _ => false };
            if open { self.m_start_control_panel(); }
            return;
        }
        if self.gamestate == GameState::Level {
            if let Event::KeyDown(sc) = ev { self.cheat_key(sc); }
            if self.am_responder(ev) { return; }
        }
        if self.gamestate == GameState::Finale {
            if let Event::KeyDown(_) = ev { if self.f_responder_key() { return; } }
        }
        match ev {
            Event::KeyDown(SC_PAUSE) => self.sendpause = true,
            Event::KeyDown(sc) => self.input.keydown[sc] = true,
            Event::KeyUp(sc) => self.input.keydown[sc] = false,
            Event::Mouse { buttons, dx, dy } => {
                for i in 0..3 { self.input.mousebuttons[i] = buttons[i]; }
                let s = self.platform.mouse_sensitivity + 5;
                self.input.mousex = dx * s / 10;
                self.input.mousey = dy * s / 10;
            }
        }
    }

    fn run_one_tic(&mut self, cmd: TicCmd) {
        if self.platform.save_at == Some(self.gametic) { self.savegameslot = 5; self.savedescription = "test".into(); self.sendsave = true; }
        if let Some(t) = self.platform.exit_at.iter().position(|&t| t == self.gametic) {
            let _ = t;
            if self.gamestate == GameState::Level { self.exit_level(); }
        }
        self.local_cmd = cmd;
        self.ticker();
        if self.platform.hash && self.gamestate == GameState::Level {
            let p = &self.players[0];
            let (x, y, z, a) = p.mo.map(|m| { let o = &self.mobjs[m]; (o.x, o.y, o.z, o.angle) }).unwrap_or_default();
            eprintln!("H {} {} {} {} {} {} {} {} {}", self.gametic, self.leveltime, x, y, z, a, p.health, self.rng.prndindex, self.mobjs.len());
        }
        self.gametic += 1;
    }

    pub fn run(&mut self) {
        let mut paced = false;
        if self.platform.windowed && !self.opts.timedemo {
            crate::platform::run_sdl(self);
            // no window could be opened: keep the clock of 01 §3.5 without one
            paced = true;
        }
        // without a clock (01 §3.6), or without a window
        let mut first = true;
        loop {
            let evs: Vec<_> = self.platform.script.iter().filter(|e| e.0 == self.gametic).cloned().collect();
            for (_, down, sc) in evs { self.responder(if down { Event::KeyDown(sc) } else { Event::KeyUp(sc) }); }
            self.m_ticker();
            let cmd = self.build_ticcmd();
            if paced {
                while crate::now_tics() < self.gametic as i64 { std::thread::sleep(std::time::Duration::from_millis(2)); }
            }
            self.run_one_tic(cmd);
            if first { first = false; continue; }
            if self.opts.nodraw { continue; }
            self.update_sounds();
            if self.platform.wav.is_some() {
                let frames = self.sound.output_rate as usize / 35;
                let mut buf = std::mem::take(&mut self.platform.wavbuf);
                self.mix_sound(frames, &mut buf);
                self.platform.wavbuf = buf;
            }
            if self.d_display() {
                let mut tmp = Vec::new();
                while !self.melt_step(1, &mut tmp) {}
            }
            // without a clock one tic passes per picture
            let t = self.gametic as i64;
            self.dev_dots(t);
            self.after_display();
            if self.ui.menu.quit_pending { crate::finish("", 0); }
            if self.platform.quit_at.map_or(false, |q| self.gametic >= q) { crate::finish("", 0); }
        }
    }

    /// Real-time loop helpers used by the SDL platform.
    pub fn rt_run_tics(&mut self, queue: &mut std::collections::VecDeque<(TicCmd, i64)>, ran: &mut Vec<i64>) {
        ran.clear();
        while let Some((c, s)) = queue.pop_front() { self.run_one_tic(c); ran.push(s); }
    }
    pub fn rt_after_display(&mut self) { self.after_display(); }
}
