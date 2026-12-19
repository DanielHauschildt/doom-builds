// Window, input, time, the main loop (chapter 01 §3.5).
use crate::defs::*;
use crate::game::*;

pub struct IoState {
    pub netcmds: [TicCmd; 4],
    pub solo_net: bool,
    pub log_events: bool,
    pub turbo: i32,
    pub devparm: bool,
    pub playdemo_parm: bool,
    pub singletics: bool,
    pub shot_tics: Vec<i32>,
    pub video: Option<Video>,
    pub nosound: bool,
    pub scale: i32,
    pub mouse_buttons: i32,
    pub start_ms: u64,
    pub maketic_time: i32,
    pub cmd_queue: Vec<TicCmd>,
    pub quit_now: bool,
    pub script: Vec<(i32, i32, i32)>,
    pub exit_after: i32,
    pub savedir: String,
    pub exit_at: Vec<i32>,
}

impl IoState {
    pub fn new() -> IoState {
        IoState {
            netcmds: [TicCmd::default(); 4],
            solo_net: false,
            log_events: false,
            turbo: 100,
            devparm: false,
            playdemo_parm: false,
            singletics: false,
            shot_tics: Vec::new(),
            video: None,
            nosound: false,
            scale: 3,
            mouse_buttons: 0,
            start_ms: 0,
            maketic_time: 0,
            cmd_queue: Vec::new(),
            quit_now: false,
            script: Vec::new(),
            exit_after: -1,
            savedir: String::new(),
            exit_at: Vec::new(),
        }
    }
}

pub fn now_ms() -> u64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => d.as_millis() as u64,
        Err(_) => 0,
    }
}

unsafe extern "C" {
    fn SDL_Init(flags: u32) -> i32;
    fn SDL_Quit();
    fn SDL_GetTicks() -> u32;
    fn SDL_Delay(ms: u32);
    fn SDL_CreateWindow(title: *const u8, x: i32, y: i32, w: i32, h: i32, flags: u32) -> *mut u8;
    fn SDL_CreateRenderer(win: *mut u8, index: i32, flags: u32) -> *mut u8;
    fn SDL_RenderSetLogicalSize(ren: *mut u8, w: i32, h: i32) -> i32;
    fn SDL_CreateTexture(ren: *mut u8, format: u32, access: i32, w: i32, h: i32) -> *mut u8;
    fn SDL_UpdateTexture(tex: *mut u8, rect: *const u8, pixels: *const u32, pitch: i32) -> i32;
    fn SDL_RenderClear(ren: *mut u8) -> i32;
    fn SDL_RenderCopy(ren: *mut u8, tex: *mut u8, src: *const u8, dst: *const u8) -> i32;
    fn SDL_RenderPresent(ren: *mut u8);
    fn SDL_PollEvent(ev: *mut u8) -> i32;
    fn SDL_SetRelativeMouseMode(on: i32) -> i32;
    fn SDL_OpenAudioDevice(dev: *const u8, capture: i32, want: *const u8, have: *mut u8, allowed: i32) -> u32;
    fn SDL_PauseAudioDevice(dev: u32, pause: i32);
    fn SDL_QueueAudio(dev: u32, data: *const i16, len: u32) -> i32;
    fn SDL_GetQueuedAudioSize(dev: u32) -> u32;
    fn SDL_SetHint(name: *const u8, value: *const u8) -> i32;
}

pub struct Video {
    pub ren: *mut u8,
    pub tex: *mut u8,
    pub pixels: Vec<u32>,
    pub mouse_grabbed: bool,
}

/// SDL key code to the game's key code.
fn sdl_key(sym: i32) -> i32 {
    use crate::input::*;
    match sym {
        8 => KEY_BACKSPACE,
        9 | 13 | 27 | 32..=126 => {
            if sym >= b'A' as i32 && sym <= b'Z' as i32 {
                sym + 32
            } else {
                sym
            }
        }
        127 => KEY_DEL,
        0x4000004F => KEY_RIGHTARROW,
        0x40000050 => KEY_LEFTARROW,
        0x40000051 => KEY_DOWNARROW,
        0x40000052 => KEY_UPARROW,
        0x4000003A..=0x40000043 => KEY_F1 + (sym - 0x4000003A),
        0x40000044 => KEY_F11,
        0x40000045 => KEY_F12,
        0x400000E0 | 0x400000E4 => KEY_RCTRL,
        0x400000E1 | 0x400000E5 => KEY_RSHIFT,
        0x400000E2 | 0x400000E6 => KEY_RALT,
        0x40000048 => KEY_PAUSE,
        0x40000058 => KEY_ENTER,
        0x4000004A => KEY_HOME,
        0x4000004D => KEY_END,
        0x4000004B => KEY_PGUP,
        0x4000004E => KEY_PGDN,
        0x40000049 => KEY_INS,
        0x40000039 => KEY_CAPSLOCK,
        0x40000047 => KEY_SCRLCK,
        0x40000046 => KEY_PRTSCR,
        0x40000056 => KEY_MINUS,
        0x40000057 => b'+' as i32,
        0x40000055 => b'*' as i32,
        0x40000059..=0x40000061 => b'1' as i32 + (sym - 0x40000059),
        0x40000062 => b'0' as i32,
        _ => -1,
    }
}

fn rd_i32(b: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([b[o], b[o + 1], b[o + 2], b[o + 3]])
}

impl Game {
    pub fn init_subsystems(&mut self, args: &crate::Args) {
        self.m_load_defaults(args);
        let tb = self.io.turbo;
        self.set_turbo(tb);
        self.r_init_data();
        self.ui_init();
        self.s_init();
        self.m_init();
        if let Some(v) = args.val("-shot") {
            self.io.shot_tics = v.split(',').map(|s| s.parse::<i32>().unwrap_or(-1)).collect();
        }
        if let Some(v) = args.val("-exitlevel") {
            self.io.exit_at = v.split(',').map(|s| s.parse::<i32>().unwrap_or(-1)).collect();
        }
        if let Some(v) = args.val("-savedir") {
            self.io.savedir = v;
        }
        if let Some(v) = args.val("-exitafter") {
            self.io.exit_after = v.parse::<i32>().unwrap_or(-1);
        }
        if let Some(f) = args.val("-inputscript") {
            self.load_input_script(&f);
        }
        self.io.nosound = args.check("-nosound") > 0 || args.check("-nosfx") > 0;
        self.io.scale = 3;
        if let Some(v) = args.val("-scale") {
            self.io.scale = v.parse::<i32>().unwrap_or(3).max(1).min(8);
        }
    }

    /// Test input: lines "tic down|up key" (key: a character or a name such as esc, enter, up, f1).
    fn load_input_script(&mut self, file: &str) {
        use crate::input::*;
        let text = match std::fs::read_to_string(file) {
            Ok(t) => t,
            Err(_) => crate::fatal(&format!("Couldn't read {}", file)),
        };
        for line in text.lines() {
            let w: Vec<&str> = line.split_whitespace().collect();
            if w.len() < 3 {
                continue;
            }
            let tic = w[0].parse::<i32>().unwrap_or(0);
            let t = if w[1] == "up" { EV_KEYUP } else { EV_KEYDOWN };
            let k = match w[2] {
                "esc" => KEY_ESCAPE,
                "enter" => KEY_ENTER,
                "up" => KEY_UPARROW,
                "down" => KEY_DOWNARROW,
                "left" => KEY_LEFTARROW,
                "right" => KEY_RIGHTARROW,
                "ctrl" => KEY_RCTRL,
                "shift" => KEY_RSHIFT,
                "alt" => KEY_RALT,
                "space" => b' ' as i32,
                "tab" => KEY_TAB,
                "backspace" => KEY_BACKSPACE,
                "pause" => KEY_PAUSE,
                s if s.len() > 1 && s.starts_with('f') => KEY_F1 + s[1..].parse::<i32>().unwrap_or(1) - 1,
                s => s.as_bytes()[0] as i32,
            };
            let k = if k == KEY_F1 + 10 { KEY_F11 } else if k == KEY_F1 + 11 { KEY_F12 } else { k };
            self.io.script.push((tic, t, k));
        }
    }

    fn video_init(&mut self) {
        unsafe {
            let flags = if self.io.nosound { 0x20 } else { 0x20 | 0x10 };
            if SDL_Init(flags) != 0 {
                crate::fatal("SDL_Init failed");
            }
            SDL_SetHint(b"SDL_RENDER_SCALE_QUALITY\0".as_ptr(), b"nearest\0".as_ptr());
            let sc = self.io.scale;
            let win = SDL_CreateWindow(b"Hellgate\0".as_ptr(), 0x2FFF0000u32 as i32, 0x2FFF0000u32 as i32, 320 * sc, 240 * sc, 0x20);
            if win.is_null() {
                crate::fatal("SDL_CreateWindow failed");
            }
            let mut ren = SDL_CreateRenderer(win, -1, 0x4);
            if ren.is_null() {
                ren = SDL_CreateRenderer(win, -1, 0);
            }
            if ren.is_null() {
                crate::fatal("SDL_CreateRenderer failed");
            }
            SDL_RenderSetLogicalSize(ren, 320, 240);
            let tex = SDL_CreateTexture(ren, 0x16362004, 1, 320, 200);
            if tex.is_null() {
                crate::fatal("SDL_CreateTexture failed");
            }
            self.io.video = Some(Video { ren, tex, pixels: vec![0u32; 320 * 200], mouse_grabbed: false });
            if !self.io.nosound {
                let mut want = [0u8; 32];
                want[0..4].copy_from_slice(&44100i32.to_le_bytes());
                want[4..6].copy_from_slice(&0x8010u16.to_le_bytes());
                want[6] = 2;
                want[8..10].copy_from_slice(&512u16.to_le_bytes());
                let mut have = [0u8; 32];
                let dev = SDL_OpenAudioDevice(std::ptr::null(), 0, want.as_ptr(), have.as_mut_ptr(), 0);
                if dev != 0 {
                    self.snd.device = dev;
                    self.snd.enabled = true;
                    SDL_PauseAudioDevice(dev, 0);
                }
            }
        }
    }

    pub fn shutdown(&mut self) {
        if self.io.video.is_some() {
            unsafe {
                SDL_Quit();
            }
        }
    }

    fn present(&mut self) {
        let pal = self.current_palette_rgb();
        let mut lut = [0u32; 256];
        for i in 0..256 {
            lut[i] = 0xff00_0000 | (pal[i * 3] as u32) << 16 | (pal[i * 3 + 1] as u32) << 8 | pal[i * 3 + 2] as u32;
        }
        let grab = self.gamestate == GS_LEVEL && !self.menuactive && !self.paused && !self.demoplayback && self.inp.ctl.use_mouse;
        if let Some(v) = self.io.video.as_mut() {
            for i in 0..320 * 200 {
                v.pixels[i] = lut[self.r.screen[i] as usize];
            }
            unsafe {
                if grab != v.mouse_grabbed {
                    v.mouse_grabbed = grab;
                    SDL_SetRelativeMouseMode(grab as i32);
                }
                SDL_UpdateTexture(v.tex, std::ptr::null(), v.pixels.as_ptr(), 320 * 4);
                SDL_RenderClear(v.ren);
                SDL_RenderCopy(v.ren, v.tex, std::ptr::null(), std::ptr::null());
                SDL_RenderPresent(v.ren);
            }
        }
    }

    /// Reads SDL's events into the game's report ring.
    fn poll_events(&mut self) {
        use crate::input::*;
        // one script tic per command, so a press and a release never fall into the same command
        let first = if self.io.script.is_empty() { i32::MAX } else { self.io.script[0].0 };
        while !self.io.script.is_empty() && self.io.script[0].0 <= self.gametic && self.io.script[0].0 == first {
            let (_, t, k) = self.io.script.remove(0);
            self.post_event(Event { type_: t, data1: k, data2: 0, data3: 0 });
        }
        if self.io.video.is_none() {
            return;
        }
        let mut buf = [0u8; 64];
        let mut mdx = 0;
        let mut mdy = 0;
        let mut moved = false;
        let mut buttons_changed = false;
        loop {
            let r = unsafe { SDL_PollEvent(buf.as_mut_ptr()) };
            if r == 0 {
                break;
            }
            let t = u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]);
            match t {
                0x100 => self.post_event(Event { type_: EV_QUIT, data1: 0, data2: 0, data3: 0 }),
                0x300 | 0x301 => {
                    let repeat = buf[13] != 0;
                    let k = sdl_key(rd_i32(&buf, 20));
                    if k >= 0 && !(repeat && t == 0x301) {
                        let ty = if t == 0x300 { EV_KEYDOWN } else { EV_KEYUP };
                        self.post_event(Event { type_: ty, data1: k, data2: 0, data3: 0 });
                    }
                }
                0x400 => {
                    mdx += rd_i32(&buf, 28);
                    mdy += rd_i32(&buf, 32);
                    moved = true;
                }
                0x401 | 0x402 => {
                    let b = buf[16] as i32;
                    let bit = match b {
                        1 => 0,
                        2 => 2,
                        3 => 1,
                        _ => b - 1,
                    };
                    if bit >= 0 && bit < 8 {
                        if t == 0x401 {
                            self.io.mouse_buttons |= 1 << bit;
                        } else {
                            self.io.mouse_buttons &= !(1 << bit);
                        }
                        buttons_changed = true;
                    }
                }
                _ => {}
            }
        }
        let grabbed = match self.io.video.as_ref() {
            Some(v) => v.mouse_grabbed,
            None => false,
        };
        if (moved && grabbed) || buttons_changed {
            let (dx, dy) = if grabbed { (mdx * 4, -mdy * 4) } else { (0, 0) };
            let b = self.io.mouse_buttons;
            self.post_event(Event { type_: EV_MOUSE, data1: b, data2: dx, data3: dy });
        }
    }

    fn pump_audio(&mut self) {
        if !self.snd.enabled {
            return;
        }
        let dev = self.snd.device;
        let queued = unsafe { SDL_GetQueuedAudioSize(dev) } as usize / 4;
        let target = 44100 / 35 * 3;
        if queued >= target {
            return;
        }
        let n = target - queued;
        let mut mix = vec![0i32; n * 2];
        self.mix_sfx(&mut mix, n);
        self.mix_music(&mut mix, n);
        let out: Vec<i16> = mix.iter().map(|&v| v.max(-32768).min(32767) as i16).collect();
        unsafe {
            SDL_QueueAudio(dev, out.as_ptr(), (out.len() * 2) as u32);
        }
    }

    pub fn wait_pumping_audio(&mut self, ms: u64) {
        if self.io.video.is_none() {
            return;
        }
        let end = now_ms() + ms;
        while now_ms() < end {
            self.pump_audio();
            unsafe {
                SDL_Delay(5);
            }
        }
    }

    fn shot_due(&mut self) -> bool {
        let g = self.gametic;
        let n = self.io.shot_tics.len();
        self.io.shot_tics.retain(|&t| t > g);
        n != self.io.shot_tics.len()
    }

    fn time_step(&self) -> i32 {
        let ms = now_ms().wrapping_sub(self.io.start_ms);
        (ms * 35 / 1000) as i32
    }

    /// Handles reports and makes commands for every new time step (chapter 01 §3.5).
    fn make_commands(&mut self) {
        let now = self.time_step();
        while self.io.maketic_time < now {
            self.io.maketic_time += 1;
            self.poll_events();
            self.process_events();
            if self.io.cmd_queue.len() > 2 {
                continue;
            }
            let c = self.build_ticcmd();
            self.io.cmd_queue.push(c);
        }
    }

    /// Test option `-exitlevel t1,t2,..`: exits the level when the game clock reaches each tic.
    fn test_exits(&mut self) {
        let g = self.gametic;
        if self.io.exit_at.contains(&g) && self.gamestate == GS_LEVEL {
            self.exit_level();
        }
    }

    fn run_queued_tics(&mut self) {
        let cmds = std::mem::take(&mut self.io.cmd_queue);
        for c in cmds.iter() {
            let cp = self.consoleplayer;
            self.io.netcmds[cp] = *c;
            self.test_exits();
            self.run_tic();
            if self.io.exit_after >= 0 && self.gametic >= self.io.exit_after {
                self.quit_game();
            }
        }
    }

    fn display_and_melt(&mut self) {
        if self.nodrawers {
            return;
        }
        let melt = self.d_display();
        if !melt && self.shot_due() {
            self.screenshot();
        }
        if !melt {
            self.present();
            return;
        }
        // the melt
        let mut last = self.time_step();
        loop {
            let mut now;
            loop {
                now = self.time_step();
                if now != last {
                    break;
                }
                self.pump_audio();
                unsafe {
                    SDL_Delay(1);
                }
            }
            let tics = now - last;
            last = now;
            let done = self.wipe_do_melt(tics);
            self.m_drawer();
            self.pump_audio();
            if self.io.video.is_none() {
                // headless screenshots: finish at once
                self.wipe_do_melt(1000);
                if self.shot_due() {
                    self.screenshot();
                }
                break;
            }
            self.present();
            if done {
                break;
            }
        }
        // time during the melt makes no commands
        self.io.maketic_time = self.time_step();
    }

    pub fn main_loop(&mut self) {
        let windowed = !self.nodrawers && self.io.shot_tics.is_empty();
        if windowed {
            self.video_init();
        }
        self.io.start_ms = now_ms();
        self.io.maketic_time = 0;
        if self.io.singletics {
            loop {
                self.poll_events();
                self.process_events();
                let c = self.build_ticcmd();
                let cp = self.consoleplayer;
                self.io.netcmds[cp] = c;
                self.test_exits();
                self.run_tic();
                self.s_update_sounds();
                if windowed || !self.io.shot_tics.is_empty() {
                    self.display_and_melt();
                }
                self.pump_audio();
            }
        }
        // the first group of tics, not drawn
        let mut first = true;
        loop {
            self.make_commands();
            if self.io.cmd_queue.is_empty() {
                self.pump_audio();
                if windowed {
                    unsafe {
                        SDL_Delay(1);
                    }
                } else {
                    // without a window the game runs as fast as possible
                    self.io.start_ms = self.io.start_ms.wrapping_sub(1000);
                }
                continue;
            }
            self.run_queued_tics();
            if first {
                first = false;
                continue;
            }
            self.s_update_sounds();
            if windowed || !self.io.shot_tics.is_empty() {
                self.display_and_melt();
            }
            self.pump_audio();
        }
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for i in 0..256u32 {
        let mut c = i;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        table[i as usize] = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data.iter() {
        crc = table[((crc ^ b as u32) & 0xff) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
    let n = data.len() as u32;
    out.extend_from_slice(&n.to_be_bytes());
    let mut c: Vec<u8> = Vec::new();
    c.extend_from_slice(kind);
    c.extend_from_slice(data);
    out.extend_from_slice(&c);
    out.extend_from_slice(&crc32(&c).to_be_bytes());
}

/// Encodes an 8-bit indexed picture as an RGB PNG (stored deflate blocks).
pub fn encode_png(pix: &[u8], w: usize, h: usize, pal: &[u8]) -> Vec<u8> {
    let mut raw: Vec<u8> = Vec::new();
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let c = pix[y * w + x] as usize;
            raw.push(pal[c * 3]);
            raw.push(pal[c * 3 + 1]);
            raw.push(pal[c * 3 + 2]);
        }
    }
    let mut z: Vec<u8> = vec![0x78, 0x01];
    let mut i = 0;
    while i < raw.len() {
        let n = (raw.len() - i).min(65535);
        let last = if i + n >= raw.len() { 1u8 } else { 0u8 };
        z.push(last);
        z.push((n & 0xff) as u8);
        z.push((n >> 8) as u8);
        z.push((!n & 0xff) as u8);
        z.push(((!n >> 8) & 0xff) as u8);
        z.extend_from_slice(&raw[i..i + n]);
        i += n;
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &c in raw.iter() {
        a = (a + c as u32) % 65521;
        b = (b + a) % 65521;
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut ihdr: Vec<u8> = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    png_chunk(&mut out, b"IHDR", &ihdr);
    png_chunk(&mut out, b"IDAT", &z);
    png_chunk(&mut out, b"IEND", &[]);
    out
}

impl Game {
    /// RGB of the palette in effect after the gamma curve, with the lowest two bits cleared (chapter 09 §1.3).
    pub fn current_palette_rgb(&self) -> Vec<u8> {
        let p = self.ui.palette.max(0) as usize;
        let g = self.ui.usegamma.max(0).min(4) as usize;
        let mut out = vec![0u8; 768];
        for i in 0..768 {
            let v = self.r.playpal[p * 768 + i] as usize;
            out[i] = crate::tables::GAMMATABLE[g * 256 + v] & !3;
        }
        out
    }
}
