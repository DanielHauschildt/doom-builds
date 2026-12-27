//! SDL2 window, keyboard/mouse and audio output.
use crate::app::Event;
use crate::defs::*;
use crate::game::*;
use sdl2::keyboard::Scancode as S;
use std::collections::VecDeque;

fn map_scancode(s: S) -> Option<usize> {
    Some(match s {
        S::Escape => 1, S::Num1 => 2, S::Num2 => 3, S::Num3 => 4, S::Num4 => 5, S::Num5 => 6, S::Num6 => 7, S::Num7 => 8,
        S::Num8 => 9, S::Num9 => 10, S::Num0 => 11, S::Minus => 12, S::Equals => 13, S::Backspace => 14, S::Tab => 15,
        S::Q => 16, S::W => 17, S::E => 18, S::R => 19, S::T => 20, S::Y => 21, S::U => 22, S::I => 23, S::O => 24, S::P => 25,
        S::LeftBracket => 26, S::RightBracket => 27, S::Return | S::KpEnter => 28, S::LCtrl | S::RCtrl => 29,
        S::A => 30, S::S => 31, S::D => 32, S::F => 33, S::G => 34, S::H => 35, S::J => 36, S::K => 37, S::L => 38,
        S::Semicolon => 39, S::Apostrophe => 40, S::Grave => 41, S::LShift | S::RShift => 54, S::Backslash => 43,
        S::Z => 44, S::X => 45, S::C => 46, S::V => 47, S::B => 48, S::N => 49, S::M => 50, S::Comma => 51, S::Period => 52,
        S::Slash => 53, S::KpMultiply => 55, S::LAlt | S::RAlt => 56, S::Space => 57, S::CapsLock => 58,
        S::F1 => 59, S::F2 => 60, S::F3 => 61, S::F4 => 62, S::F5 => 63, S::F6 => 64, S::F7 => 65, S::F8 => 66, S::F9 => 67, S::F10 => 68,
        S::Pause => 69, S::ScrollLock => 70, S::Home => 71, S::Up => 72, S::PageUp => 73, S::KpMinus => 74, S::Left => 75,
        S::Kp5 => 76, S::Right => 77, S::KpPlus => 78, S::End => 79, S::Down => 80, S::PageDown => 81, S::Insert => 82,
        S::Delete => 83, S::F11 => 87, S::F12 => 88, S::PrintScreen => 126,
        _ => return None,
    })
}

pub fn run_sdl(g: &mut Game) {
    let fail = |what: &str, e: String| eprintln!("{}: {} (running without a window)", what, e);
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() && std::env::var_os("SDL_VIDEODRIVER").is_none() {
        return fail("SDL", "no display".into());
    }
    sdl2::hint::set("SDL_NO_SIGNAL_HANDLERS", "1");
    let sdl = match sdl2::init() { Ok(s) => s, Err(e) => return fail("SDL", e) };
    let video = match sdl.video() { Ok(v) => v, Err(e) => return fail("SDL video", e) };
    let mut canvas = match make_canvas(&video, false) { Ok(c) => c, Err(e) => return fail("SDL", e) };
    if software_gl(&canvas) {
        // OpenGL drawn by the processor (Mesa llvmpipe/softpipe, no GPU): SDL's own software renderer
        // scales the picture with a fraction of the CPU time and without the rasterizer's worker threads
        drop(canvas);
        sdl2::hint::set("SDL_FRAMEBUFFER_ACCELERATION", "0");
        canvas = match make_canvas(&video, true) { Ok(c) => c, Err(e) => return fail("SDL", e) };
    }
    canvas.set_logical_size(320, 200).ok();
    let tc = canvas.texture_creator();
    let mut tex = tc.create_texture_streaming(Output::choose_format(&canvas), 320, 200)
        .unwrap_or_else(|e| crate::fatal(&format!("SDL texture: {}", e)));
    tex.set_blend_mode(sdl2::render::BlendMode::None);
    let audio = sdl.audio().ok().and_then(|a| {
        let spec = sdl2::audio::AudioSpecDesired { freq: Some(44100), channels: Some(2), samples: Some(512) };
        a.open_queue::<i16, _>(None, &spec).ok()
    });
    let audio = if g.platform.nosfx { None } else { audio };
    if let Some(q) = &audio {
        g.sound.output_rate = q.spec().freq as u32;
        g.sound.enabled = true;
        q.resume();
    }
    let mut pump = sdl.event_pump().unwrap_or_else(|e| crate::fatal(&format!("SDL events: {}", e)));
    let mouse = sdl.mouse();
    let mut grabbed = false;
    let mut queue: VecDeque<(TicCmd, i64)> = VecDeque::new();
    let mut ran: Vec<i64> = Vec::new();
    let mut seen_loads = 0u64;
    let mut pending: VecDeque<(Option<std::time::Instant>, sdl2::event::Event)> = VecDeque::new();
    // drivers whose event wait sleeps in the system; others would poll every millisecond inside SDL
    let native_wait = matches!(video.current_video_driver(), "x11" | "wayland" | "cocoa" | "windows");
    let base = crate::start_instant();
    crate::livestats::phases_init();
    let mut stats = g.platform.livestats.map(|n| crate::livestats::LiveStats::new(n, base));
    let mut lasttime = crate::now_tics();
    let mut first = true;
    let mut mixbuf: Vec<i16> = Vec::new();

    let mut out = Output::new(g, &canvas);
    let mut present = |g: &mut Game, pixels: &[u8], canvas: &mut sdl2::render::WindowCanvas, tex: &mut sdl2::render::Texture| {
        crate::livestats::mark(8);
        out.update(g, pixels, tex);
        crate::livestats::mark(6);
        // the picture covers the whole window unless the window's shape differs from 320:200 (black bars)
        let covers = matches!(canvas.output_size(), Ok((w, h)) if w as u64 * 200 == h as u64 * 320);
        if !covers { canvas.clear(); }
        canvas.copy(tex, None, None).ok();
        canvas.present();
        crate::livestats::mark(7);
    };
    let feed_audio = |g: &mut Game, mixbuf: &mut Vec<i16>| {
        if let Some(q) = &audio {
            let want = (g.sound.output_rate as usize / 35) * 3 * 2 * 2;
            let have = q.size() as usize;
            if have < want {
                crate::livestats::mark(8);
                mixbuf.clear();
                let frames = (want - have) / 4;
                g.mix_sound(frames, mixbuf);
                q.queue_audio(mixbuf).ok();
                crate::livestats::mark(9);
            }
        }
    };

    loop {
        // wait for the next time step (01 §3.5). Reports arriving meanwhile keep their arrival time.
        let next_due = crate::livestats::due(base, lasttime + 1);
        if crate::now_tics() <= lasttime {
            feed_audio(g, &mut mixbuf);
            crate::livestats::mark(9);
            wait_until(next_due, &mut pump, native_wait, &mut pending);
        }
        crate::livestats::mark(1);
        // new time steps: reports, menu animation, one command each
        let now = crate::now_tics();
        let mut steps = now - lasttime;
        let first_step = lasttime + 1;
        lasttime = now;
        let woke = std::time::Instant::now();
        // reports that are only seen now were waiting for the first of these steps
        while let Some(ev) = pump.poll_event() { pending.push_back((None, ev)); }
        let mut step = first_step - 1;
        while steps > 0 {
            steps -= 1;
            step += 1;
            if let Some(st) = &mut stats {
                if st.started { st.wake.push(crate::livestats::ms(woke.saturating_duration_since(crate::livestats::due(base, step)))); }
            }
            // the reports that arrived before this step began, in order
            let d = crate::livestats::due(base, step);
            while let Some((t, _)) = pending.front() {
                if t.map_or(false, |t| t >= d) { break; }
                let (_, ev) = pending.pop_front().unwrap();
                handle_event(g, ev, &mut grabbed, &mouse);
            }
            if grabbed && (g.menuactive || g.gamestate != GameState::Level || g.paused) {
                grabbed = false;
                mouse.set_relative_mouse_mode(false);
            }
            if grabbed {
                let ms = pump.relative_mouse_state();
                let b = [ms.left(), ms.right(), ms.middle()];
                g.responder(Event::Mouse { buttons: b, dx: ms.x() * 4, dy: -ms.y() * 4 });
            }
            g.m_ticker();
            if queue.len() <= 2 { let c = g.build_ticcmd(); queue.push_back((c, step)); }
            else if let Some(st) = &mut stats { if st.started { st.dropped += 1; } }
        }
        crate::livestats::mark(0);
        if queue.is_empty() { continue; }
        crate::livestats::mark(8);
        g.rt_run_tics(&mut queue, &mut ran);
        crate::livestats::mark(2);
        if first { first = false; continue; }
        if let Some(st) = &mut stats { if st.started && ran.len() > 1 { st.together += ran.len() as u32 - 1; } }
        g.update_sounds();
        crate::livestats::mark(3);
        feed_audio(g, &mut mixbuf);
        crate::livestats::mark(8);
        let display_start = std::time::Instant::now();
        let melt = g.d_display();
        crate::livestats::mark(4);
        if g.platform.level_loads != seen_loads {
            // loading the level plus drawing the picture that follows, without waits and without the melt
            seen_loads = g.platform.level_loads;
            if let Some(st) = &mut stats { st.load_ms = st.load_ms.max(crate::livestats::ms(g.platform.last_load + display_start.elapsed())); }
        }
        let mut shown_ready = false;
        if melt {
            // melt: real time steps, no tics, no input
            let mut meltbuf = Vec::new();
            let mut last = crate::now_tics();
            let mut steps = 1;
            loop {
                let done = g.melt_step(steps, &mut meltbuf);
                let saved = std::mem::replace(&mut g.r.screen, std::mem::take(&mut meltbuf));
                g.m_drawer();
                let shown = std::mem::replace(&mut g.r.screen, saved);
                g.platform.in_melt = true;
                present(g, &shown, &mut canvas, &mut tex);
                g.platform.in_melt = false;
                meltbuf = shown;
                if !shown_ready {
                    shown_ready = true;
                    record_ready(&mut stats, g, &ran, base);
                }
                feed_audio(g, &mut mixbuf);
                if done { break; }
                // the next 35th of a second; reports wait until after the melt (no input is used during it)
                wait_until(crate::livestats::due(base, last + 1), &mut pump, native_wait, &mut pending);
                let now = crate::now_tics();
                steps = (now - last).max(1) as i32;
                last = now;
                for p in pending.iter_mut() { p.0 = None; }
            }
            lasttime = crate::now_tics();
        }
        g.dev_dots(crate::now_tics());
        let scr = std::mem::take(&mut g.r.screen);
        present(g, &scr, &mut canvas, &mut tex);
        g.r.screen = scr;
        if !shown_ready { record_ready(&mut stats, g, &ran, base); }
        g.rt_after_display();
        if g.ui.menu.quit_pending {
            let end = std::time::Instant::now() + std::time::Duration::from_millis(1500);
            while std::time::Instant::now() < end {
                feed_audio(g, &mut mixbuf);
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            crate::finish("", 0);
        }
    }
}

/// After a picture was handed to SDL: the ready times of the tics it shows, the start of the measurement, the end.
fn record_ready(stats: &mut Option<crate::livestats::LiveStats>, g: &mut Game, ran: &[i64], base: std::time::Instant) {
    let st = match stats { Some(s) => s, None => return };
    let now = std::time::Instant::now();
    if !st.started {
        st.begin(g.gametic);
        return;
    }
    for &s in ran {
        let r = crate::livestats::ms(now.saturating_duration_since(crate::livestats::due(base, s)));
        if r > 1000.0 / 35.0 { st.late += 1; }
        st.ready.push(r);
    }
    if g.gametic >= st.until {
        st.print(g.gametic);
        crate::finish("", 0);
    }
}

fn make_canvas(video: &sdl2::VideoSubsystem, software: bool) -> Result<sdl2::render::WindowCanvas, String> {
    let window = video.window("Ironhell", 960, 600).position_centered().resizable().build().map_err(|e| format!("window: {}", e))?;
    let cb = window.into_canvas();
    let cb = if software { cb.software() } else { cb };
    cb.build().map_err(|e| format!("canvas: {}", e))
}

/// True when the renderer is OpenGL and Mesa draws it on the processor. Mesa's software rasterizers name
/// their worker threads; there is no other way to ask without calling OpenGL directly. A choice made by
/// the user (`SDL_RENDER_DRIVER`, `SDL_FRAMEBUFFER_ACCELERATION`, `DOOMRS_KEEP_GL`) is left alone.
fn software_gl(canvas: &sdl2::render::WindowCanvas) -> bool {
    if ["SDL_RENDER_DRIVER", "SDL_FRAMEBUFFER_ACCELERATION", "DOOMRS_KEEP_GL"].iter().any(|v| std::env::var_os(v).is_some()) {
        return false;
    }
    if !canvas.info().name.starts_with("opengl") { return false; }
    let Ok(dir) = std::fs::read_dir("/proc/self/task") else { return false };
    dir.flatten().any(|t| {
        std::fs::read_to_string(t.path().join("comm"))
            .map(|c| c.starts_with("llvmpipe") || c.starts_with("softpipe"))
            .unwrap_or(false)
    })
}

/// Sleeps until `deadline`. Where the video driver can wait for events in the system, reports that arrive
/// meanwhile are taken at once and stored with their arrival time. No busy waiting.
fn wait_until(deadline: std::time::Instant, pump: &mut sdl2::EventPump, native_wait: bool,
              pending: &mut VecDeque<(Option<std::time::Instant>, sdl2::event::Event)>) {
    loop {
        let now = std::time::Instant::now();
        if now >= deadline { return; }
        let rem = deadline - now;
        if native_wait && rem >= std::time::Duration::from_millis(1) {
            if let Some(ev) = pump.wait_event_timeout(rem.as_millis() as u32) {
                let t = std::time::Instant::now();
                pending.push_back((Some(t), ev));
                while let Some(ev) = pump.poll_event() { pending.push_back((Some(t), ev)); }
            }
        } else {
            std::thread::sleep(rem);
        }
    }
}

/// One report from SDL (01 §2.2).
fn handle_event(g: &mut Game, ev: sdl2::event::Event, grabbed: &mut bool, mouse: &sdl2::mouse::MouseUtil) {
    use sdl2::event::Event as E;
    match ev {
        E::Quit { .. } => {
            if matches!(g.ui.menu.message, Some((_, crate::menu::Ask::Quit))) { crate::finish("", 0); }
            g.close_window_request();
        }
        E::KeyDown { scancode: Some(s), repeat: false, .. } => {
            if let Some(k) = map_scancode(s) { g.responder(Event::KeyDown(k)); }
        }
        E::KeyUp { scancode: Some(s), .. } => {
            if let Some(k) = map_scancode(s) { g.responder(Event::KeyUp(k)); }
        }
        E::MouseButtonDown { .. } if !*grabbed && g.gamestate == GameState::Level && !g.menuactive => {
            *grabbed = true;
            mouse.set_relative_mouse_mode(true);
        }
        _ => {}
    }
}

/// Turning the picture into colours: a table of the 256 colours of the current palette and gamma level, in the
/// byte layout of the texture, written straight into the locked texture.
struct Output {
    playpal: Vec<u8>,
    fmt: sdl2::pixels::PixelFormatEnum,
    bpp: usize,
    lut: [[u8; 4]; 256],
    key: (i32, i32),
}

impl Output {
    /// The first 32-bit format the renderer takes without converting; 24-bit RGB otherwise.
    fn choose_format(canvas: &sdl2::render::WindowCanvas) -> sdl2::pixels::PixelFormatEnum {
        use sdl2::pixels::PixelFormatEnum as F;
        let have = canvas.info().texture_formats;
        // the window's own format first (the software renderer then copies without converting), then
        // formats without alpha; the texture is drawn without blending either way
        let win = canvas.window().window_pixel_format();
        for f in [win, F::RGB888, F::BGR888, F::ARGB8888, F::ABGR8888] {
            if !matches!(f, F::RGB888 | F::BGR888 | F::ARGB8888 | F::ABGR8888) { continue; }
            if have.contains(&f) { return f; }
        }
        F::RGB24
    }

    fn new(g: &Game, canvas: &sdl2::render::WindowCanvas) -> Output {
        let fmt = Self::choose_format(canvas);
        let bpp = if fmt == sdl2::pixels::PixelFormatEnum::RGB24 { 3 } else { 4 };
        Output { playpal: g.wad.lump_name("PLAYPAL").to_vec(), fmt, bpp, lut: [[0; 4]; 256], key: (-1, -1) }
    }

    fn rgb(&self, pal: i32, gamma: i32, i: usize) -> [u8; 3] {
        let base = (pal.clamp(0, 13) as usize) * 768 + i * 3;
        let gt = &crate::info::GAMMATABLE[gamma.clamp(0, 4) as usize];
        [gt[self.playpal[base] as usize] as u8, gt[self.playpal[base + 1] as usize] as u8, gt[self.playpal[base + 2] as usize] as u8]
    }

    fn update(&mut self, g: &Game, pixels: &[u8], tex: &mut sdl2::render::Texture) {
        use sdl2::pixels::PixelFormatEnum as F;
        let key = (g.ui.disp.palette, g.platform.usegamma);
        if key != self.key {
            self.key = key;
            for i in 0..256 {
                let [r, gg, b] = self.rgb(key.0, key.1, i);
                let (r, gg, b) = (r as u32, gg as u32, b as u32);
                self.lut[i] = match self.fmt {
                    F::ARGB8888 | F::RGB888 => (0xff00_0000 | (r << 16) | (gg << 8) | b).to_ne_bytes(),
                    F::ABGR8888 | F::BGR888 => (0xff00_0000 | (b << 16) | (gg << 8) | r).to_ne_bytes(),
                    _ => [r as u8, gg as u8, b as u8, 0],
                };
            }
        }
        let (lut, bpp, fmt) = (&self.lut, self.bpp, self.fmt);
        let log = crate::livestats::present_log_on() && !g.platform.in_melt;
        tex.with_lock(None, |buf: &mut [u8], pitch: usize| {
            for (y, src) in pixels.chunks_exact(320).enumerate().take(200) {
                let row = &mut buf[y * pitch..y * pitch + 320 * bpp];
                if bpp == 4 {
                    for (d, &p) in row.chunks_exact_mut(4).zip(src) { d.copy_from_slice(&lut[p as usize]); }
                } else {
                    for (d, &p) in row.chunks_exact_mut(3).zip(src) { d.copy_from_slice(&lut[p as usize][..3]); }
                }
            }
            if log {
                // the colours as written into the texture, decoded back to R, G, B
                let mut v = Vec::with_capacity(320 * 200 * 3);
                for y in 0..200 {
                    for px in buf[y * pitch..y * pitch + 320 * bpp].chunks_exact(bpp) {
                        let rgb = match fmt {
                            F::ARGB8888 | F::RGB888 => { let u = u32::from_ne_bytes([px[0], px[1], px[2], px[3]]); [(u >> 16) as u8, (u >> 8) as u8, u as u8] }
                            F::ABGR8888 | F::BGR888 => { let u = u32::from_ne_bytes([px[0], px[1], px[2], px[3]]); [u as u8, (u >> 8) as u8, (u >> 16) as u8] }
                            _ => [px[0], px[1], px[2]],
                        };
                        v.extend_from_slice(&rgb);
                    }
                }
                crate::livestats::present_log(g.gametic, v.into_iter());
            }
        }).ok();
    }
}
