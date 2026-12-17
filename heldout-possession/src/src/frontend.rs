//! Drives the game: headless (state hash, video files) or in the SDL window (ch01 §3.5).
use crate::cheats::{CheatResult, Cheats};
use crate::event::*;
use crate::fixed::Rng;
use crate::game::*;
use crate::gameloop::*;
use crate::render::{border::Melt, Renderer};
use crate::sound::SoundSystem;
use crate::ui::{self, MenuAction, Settings, Ui, UiCtx, ViewRenderer, ViewWindow};
use crate::video::Video;
use crate::wad::Wad;
use std::io::Write;

pub struct Outputs {
    pub statehash: Option<std::io::BufWriter<std::fs::File>>,
    pub statehash_name: String,
    pub statedump: Option<i32>,
    pub maxtics: Option<i32>,
    pub videoout: Option<std::io::BufWriter<std::fs::File>>,
    pub framedump: Option<(i32, String)>,
    pub audioout: Option<(String, Vec<i16>)>,
}

/// The renderer as the UI sees it.
pub struct RAdapter {
    pub r: Renderer,
    pub wad: Wad,
    pub commercial: bool,
    pub melt: Option<Melt>,
}

impl ViewRenderer for RAdapter {
    fn set_view_size(&mut self, blocks: i32, detail: i32) {
        self.r.set_view_size(blocks, detail);
    }
    fn window(&self) -> ViewWindow {
        ViewWindow {
            x: self.r.viewwindowx,
            y: self.r.viewwindowy,
            width: self.r.scaledviewwidth,
            height: self.r.viewheight,
            columns: self.r.viewwidth,
        }
    }
    fn render_player_view(&mut self, w: &World, player: usize, v: &mut Video) {
        let vp = Renderer::view_params(w, player);
        self.r.render_player_view(w, &vp, v);
    }
    fn fill_back_screen(&mut self, v: &mut Video) {
        self.r.fill_back_screen(&self.wad, self.commercial, v);
    }
    fn draw_view_border(&mut self, v: &mut Video) {
        self.r.draw_view_border(v);
    }
    fn video_erase(&mut self, v: &mut Video, ofs: usize, count: usize) {
        Renderer::video_erase(v, ofs, count);
    }
    fn wipe_start(&mut self, v: &mut Video) {
        self.melt = Some(Melt::start(v));
    }
    fn wipe_end(&mut self, v: &mut Video, rng: &mut Rng) {
        if let Some(m) = &mut self.melt {
            m.end_screen(v, rng);
        }
    }
}

pub struct Front {
    pub ui: Ui,
    pub settings: Settings,
    pub rend: RAdapter,
    pub video: Video,
    pub sound: SoundSystem,
    pub cheats: Cheats,
    /// real-time steps for the menu's waits
    pub time: i32,
    pub quit: bool,
    pub savedir: std::path::PathBuf,
}

impl Front {
    pub fn new(g: &Game) -> Front {
        let playpal = g.wad.lump_by_name("PLAYPAL").to_vec();
        let colormap = g.wad.lump_by_name("COLORMAP").to_vec();
        let video = Video::new(playpal, colormap);
        let r = Renderer::new(&g.wad, &g.assets, &g.w.info);
        let mut settings = crate::config::to_settings(&g.cfg);
        if g.args.has("-videoout") || g.args.has("-framedump") || g.args.has("-statehash") {
            // TEST-INTERFACE §5: defaults, whatever the settings file says
            let d = crate::config::to_settings(&crate::config::Config::default());
            settings = d;
        }
        if let Some(v) = g.args.value("-screenblocks").and_then(|v| v.parse().ok()) {
            settings.screenblocks = v;
        }
        if let Some(v) = g.args.value("-detail").and_then(|v| v.parse().ok()) {
            settings.detaillevel = v;
        }
        let mut sound = SoundSystem::new(&g.wad, &g.w.info, settings.snd_channels.max(1) as usize);
        sound.set_sfx_volume(settings.sfx_volume);
        sound.set_music_volume(settings.music_volume);
        if g.nodraw {
            sound.sfx_enabled = false;
            sound.music_enabled = false;
        }
        let mut ui = Ui::new(g.w.opts.consoleplayer);
        ui.set_view_size_needed();
        Front {
            ui,
            settings,
            rend: RAdapter { r, wad: g.wad.clone(), commercial: g.commercial(), melt: None },
            video,
            sound,
            cheats: Cheats::new(&g.w.info),
            time: 0,
            quit: false,
            savedir: std::path::PathBuf::from(&g.savedir),
        }
    }

    fn phase(g: &Game) -> ui::Phase {
        match g.phase {
            Phase::Level => ui::Phase::Level,
            Phase::Intermission => ui::Phase::Intermission,
            Phase::Finale => ui::Phase::Finale,
            Phase::DemoScreen => ui::Phase::Title,
        }
    }

    /// Call `f` with the UI context.
    fn with_ctx<R>(&mut self, g: &mut Game, f: impl FnOnce(&mut Ui, &mut World, &mut UiCtx) -> R) -> R {
        let page = if g.phase == Phase::DemoScreen { Some(g.pagename.clone()) } else { None };
        let savedir = self.savedir.clone();
        let mut ctx = UiCtx {
            wad: &g.wad,
            settings: &mut self.settings,
            phase: Self::phase(g),
            gametic: g.gametic,
            time: self.time,
            paused: g.paused,
            usergame: g.usergame,
            demoplayback: g.playback.is_some(),
            singledemo: g.singledemo,
            devparm: g.args.has("-devparm"),
            save_dir: &savedir,
            page: page.as_deref(),
        };
        let r = f(&mut self.ui, &mut g.w, &mut ctx);
        crate::config::from_settings(&mut g.cfg, &self.settings);
        r
    }

    /// Carry out what the UI asked for.
    pub fn handle_actions(&mut self, g: &mut Game) {
        loop {
            let acts = self.ui.take_actions();
            if acts.is_empty() {
                break;
            }
            for a in acts {
                match a {
                    MenuAction::NewGame { skill, episode } => g.pending = Pending::NewGame { skill, episode, map: 1 },
                    MenuAction::LoadGame { slot } => g.pending = Pending::LoadGame(g.save_path(slot as i32)),
                    MenuAction::SaveGame { slot, description } => {
                        g.input.sendsave = true;
                        g.input.savegameslot = slot as i32;
                        g.savedescription = description;
                    }
                    MenuAction::EndGame => {
                        g.playback = None;
                        g.start_title();
                    }
                    MenuAction::Quit { .. } => self.quit = true,
                    MenuAction::ScreenShot => g.pending = Pending::Screenshot,
                    MenuAction::SfxVolume(v) => self.sound.set_sfx_volume(v),
                    MenuAction::MusicVolume(v) => self.sound.set_music_volume(v),
                    MenuAction::Gamma(_) => {}
                    MenuAction::CheatKey(k) => self.cheat_key(g, k),
                    MenuAction::ChangeMusic { name, looping } => self.sound.start_music(&name, looping),
                    MenuAction::IntermissionDone => {
                        g.world_done();
                    }
                    MenuAction::FinaleDone => {
                        g.pending = Pending::WorldDone;
                    }
                }
            }
        }
    }

    fn cheat_key(&mut self, g: &mut Game, k: i32) {
        match self.cheats.responder(&mut g.w, k) {
            CheatResult::None => {}
            CheatResult::NewGame { episode, map } => {
                g.pending = Pending::NewGame { skill: g.w.opts.skill, episode, map };
            }
            CheatResult::Music(name) => self.sound.start_music(&name, true),
        }
    }

    /// The game loop's requests to UI and sound.
    pub fn handle_game_events(&mut self, g: &mut Game) {
        let evs = std::mem::take(&mut g.ui_events);
        for e in evs {
            match e {
                UiEvent::StartIntermission => {
                    self.ui.level_completed();
                    let wm = &g.wminfo;
                    let mut s = ui::IntermissionStart {
                        episode: wm.epsd + 1,
                        last_map: wm.last + 1,
                        next_map: wm.next + 1,
                        didsecret: wm.didsecret,
                        maxkills: wm.maxkills,
                        maxitems: wm.maxitems,
                        maxsecret: wm.maxsecret,
                        partime: wm.partime,
                        pnum: wm.pnum,
                        ..Default::default()
                    };
                    for i in 0..MAXPLAYERS {
                        let p = &wm.plyr[i];
                        s.players[i] = ui::WbPlayer {
                            in_game: p.in_game,
                            kills: p.skills,
                            items: p.sitems,
                            secrets: p.ssecret,
                            time: p.stime,
                            frags: p.frags,
                        };
                    }
                    self.ui.start_intermission(&mut g.w, &s);
                    let mus = if g.commercial() { "dm2int" } else { "inter" };
                    self.sound.start_music(mus, true);
                }
                UiEvent::StartFinale => {
                    self.ui.level_completed();
                    let fs = ui::FinaleStart { episode: g.w.opts.episode, map: g.w.opts.map };
                    self.ui.start_finale(&mut g.w, fs);
                }
                UiEvent::LevelStarted => {
                    self.ui.level_started(&g.w);
                    self.ui.world_done();
                }
                UiEvent::AutomapClose => self.ui.game_started(),
                UiEvent::PlayerSpawned => self.ui.player_spawned(&mut g.w),
                UiEvent::StopAllSounds => self.sound.stop_all(),
                UiEvent::PauseMusic(p) => {
                    if p {
                        self.sound.pause_music()
                    } else {
                        self.sound.resume_music()
                    }
                }
                UiEvent::Message(m) => {
                    let cp = g.w.opts.consoleplayer;
                    g.w.players[cp].message = Some(m);
                }
            }
        }
        if g.w.hud_start_request {
            g.w.hud_start_request = false;
            self.ui.player_spawned(&mut g.w);
        }
        if g.w.automap_close_request {
            g.w.automap_close_request = false;
        }
        if let Some((m, l)) = g.music_request.take() {
            self.sound.start_music(&m, l);
        }
        self.handle_actions(g);
    }

    /// One complete tic: game, events, phase tickers. Returns false at the end of the program.
    pub fn run_tic(&mut self, g: &mut Game, cmd: TicCmd, out: &mut Outputs) -> bool {
        g.menuactive = self.ui.menu_active();
        let ok = g.tic(cmd);
        self.handle_game_events(g);
        if !ok {
            return false;
        }
        match g.phase {
            Phase::Level => self.with_ctx(g, |u, w, c| u.level_ticker(w, c)),
            Phase::Intermission => self.with_ctx(g, |u, w, c| u.intermission_ticker(w, c)),
            Phase::Finale => self.with_ctx(g, |u, w, c| u.finale_ticker(w, c)),
            Phase::DemoScreen => {}
        }
        self.handle_actions(g);
        after_tic(g, out);
        g.end_tic();
        self.sound.handle_events(&mut g.w);
        !(g.quit_requested || self.quit)
    }

    /// Draw one picture. Returns true if it began with a melt (the melt state is in `rend.melt`).
    pub fn draw(&mut self, g: &mut Game) -> bool {
        if self.rend.r.begin_frame() {
            self.rend.r.fill_back_screen(&self.rend.wad, self.rend.commercial, &mut self.video);
        }
        let video = &mut self.video;
        let rend = &mut self.rend;
        let page = if g.phase == Phase::DemoScreen { Some(g.pagename.clone()) } else { None };
        let savedir = self.savedir.clone();
        let mut ctx = UiCtx {
            wad: &g.wad,
            settings: &mut self.settings,
            phase: Self::phase(g),
            gametic: g.gametic,
            time: self.time,
            paused: g.paused,
            usergame: g.usergame,
            demoplayback: g.playback.is_some(),
            singledemo: g.singledemo,
            devparm: g.args.has("-devparm"),
            save_dir: &savedir,
            page: page.as_deref(),
        };
        // a size change requested in the drawer takes effect at once
        let melt = self.ui.drawer(&mut g.w, &mut ctx, rend, video);
        rend.r.apply_mapped(&mut g.w.level);
        if rend.r.begin_frame() {
            rend.r.fill_back_screen(&rend.wad, rend.commercial, video);
        }
        melt
    }

    /// Finish a melt at once (headless). The final picture is the new one.
    pub fn finish_melt(&mut self, g: &mut Game) {
        if let Some(mut m) = self.rend.melt.take() {
            while !m.step(&mut self.video, 1) {}
            let _ = g;
        }
    }

    pub fn rgb_palette(&self) -> [u8; 768] {
        self.video.palette_rgb(self.settings.usegamma.clamp(0, 4) as usize)
    }
}

/// ch01 §1.1 step 5
fn choose_beginning(g: &mut Game) {
    let a = g.args.clone();
    if let Some(d) = a.value("-playdemo") {
        g.singledemo = true;
        g.defer_play_demo(&d);
        return;
    }
    if let Some(d) = a.value("-timedemo") {
        g.singledemo = true;
        g.timingdemo = true;
        g.defer_play_demo(&d);
        return;
    }
    let mut skill = 2;
    let mut episode = 1;
    let mut map = 1;
    let mut autostart = false;
    if let Some(s) = a.value("-skill") {
        skill = s.bytes().next().map(|c| c as i32 - b'1' as i32).unwrap_or(2);
        autostart = true;
    }
    if let Some(e) = a.value("-episode") {
        episode = e.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
        map = 1;
        autostart = true;
    }
    if let Some(i) = a.check("-warp") {
        autostart = true;
        if g.commercial() {
            if let Some(m) = a.list.get(i + 1) {
                map = m.parse().unwrap_or(1);
            }
        } else if let Some(e) = a.list.get(i + 1) {
            episode = e.bytes().next().map(|c| c as i32 - b'0' as i32).unwrap_or(1);
            map = a
                .list
                .get(i + 2)
                .filter(|s| !s.starts_with('-'))
                .and_then(|s| s.bytes().next())
                .map(|c| c as i32 - b'0' as i32)
                .unwrap_or(1);
        }
    }
    if let Some(slot) = a.value("-loadgame") {
        let path = g.save_path(slot.parse().unwrap_or(0));
        g.pending = Pending::LoadGame(path);
        if let Some(r) = a.value("-record") {
            g.start_recording(&r);
        }
        return;
    }
    let record = a.value("-record");
    if autostart || record.is_some() || g.w.opts.netgame {
        g.w.opts.skill = skill;
        g.w.opts.episode = episode;
        g.w.opts.map = map;
        if let Some(r) = &record {
            g.start_recording(r);
        }
        g.init_new(skill, episode, map);
    } else {
        g.start_title();
    }
}

pub fn run(g: &mut Game, cfgpath: &str) {
    let a = g.args.clone();
    g.nodraw = a.has("-nodraw");
    let mut out = Outputs {
        statehash: a.value("-statehash").map(|f| std::io::BufWriter::new(std::fs::File::create(&f).expect("statehash file"))),
        statehash_name: a.value("-statehash").unwrap_or_else(|| "statedump".into()),
        statedump: a.value("-statedump").and_then(|v| v.parse().ok()),
        maxtics: a.value("-maxtics").and_then(|v| v.parse().ok()),
        videoout: a.value("-videoout").map(|f| std::io::BufWriter::new(std::fs::File::create(&f).expect("videoout file"))),
        framedump: a.check("-framedump").and_then(|i| {
            let t = a.list.get(i + 1)?.parse().ok()?;
            Some((t, a.list.get(i + 2)?.clone()))
        }),
        audioout: a.value("-audioout").map(|f| (f, Vec::new())),
    };
    let mut f = Front::new(g);
    choose_beginning(g);
    f.handle_game_events(g);
    let headless = g.nodraw || out.videoout.is_some() || out.framedump.is_some() || (out.statehash.is_some() && g.singledemo);
    if headless {
        run_headless(g, &mut f, &mut out);
    } else {
        run_window(g, &mut f, &mut out);
    }
    if let Some(fh) = &mut out.statehash {
        let _ = fh.flush();
    }
    if let Some(fh) = &mut out.videoout {
        let _ = fh.flush();
    }
    if let Some((name, samples)) = &out.audioout {
        let _ = crate::sound::wav::write_wav(name, samples);
    }
    g.end_recording();
    if !g.nodraw && out.videoout.is_none() && out.framedump.is_none() {
        g.cfg.save(cfgpath);
    }
}

/// After the tic's phase work: the state hash line.
pub fn after_tic(g: &mut Game, out: &mut Outputs) {
    if std::env::var("DOOMRS_TRACEPOS").is_ok() && g.phase == Phase::Level {
        if let Some(mo) = g.w.players[0].mo {
            let m = &g.w.mobjs[mo];
            let c = g.w.players[0].cmd;
            eprintln!("POS {} {} {} {} {} {}", g.gametic, m.x >> 16, m.y >> 16, c.forwardmove, c.sidemove, g.w.players[0].health);
        }
    }
    if g.phase == Phase::Level && !g.demo_ended_this_tic {
        let dump = out.statedump == Some(g.gametic);
        if out.statehash.is_some() || dump {
            let h = crate::statehash::state_line(&g.w, g.gametic, dump);
            if let Some(f) = &mut out.statehash {
                let _ = writeln!(f, "{}", h.line);
            }
            if let Some(j) = h.json {
                let _ = std::fs::write(format!("{}.{}.json", out.statehash_name, g.gametic), j);
            }
        }
    }
}

fn write_picture(f: &mut Front, g: &Game, out: &mut Outputs, tic_of_line: i32) {
    let pal = f.video.palette_rgb(0);
    let scr = &f.video.screens[0];
    if let Some(v) = &mut out.videoout {
        let mut rgb = vec![0u8; 320 * 200 * 3];
        for i in 0..64000 {
            let c = scr[i] as usize * 3;
            rgb[i * 3..i * 3 + 3].copy_from_slice(&pal[c..c + 3]);
        }
        let _ = v.write_all(&rgb);
        if let Some((_, samples)) = &mut out.audioout {
            let mut buf = vec![0i16; 630];
            f.sound.mix(&mut buf);
            samples.extend_from_slice(&buf);
        }
    }
    if let Some((t, name)) = &out.framedump {
        if *t == tic_of_line {
            let mut d = scr.clone();
            d.extend_from_slice(&pal);
            let _ = std::fs::write(name, d);
        }
    }
    let _ = g;
}

fn run_headless(g: &mut Game, f: &mut Front, out: &mut Outputs) {
    let drawing = out.videoout.is_some() || out.framedump.is_some();
    if out.audioout.is_some() {
        f.sound.music_enabled = false;
    }
    let mut tics = 0;
    loop {
        if let Some(m) = out.maxtics {
            if tics >= m {
                break;
            }
        }
        f.time += 1;
        f.ui.menu_ticker();
        let chat = f.ui.chat_char();
        let cmd = g.build_ticcmd(chat);
        let line_tic = g.gametic;
        let in_level_before = g.phase;
        let ok = f.run_tic(g, cmd, out);
        let _ = in_level_before;
        if !ok {
            break;
        }
        tics += 1;
        if drawing && tics >= 2 {
            f.sound.update(&g.w);
            let melt = f.draw(g);
            if melt {
                f.finish_melt(g);
            }
            if g.phase == Phase::Level {
                write_picture(f, g, out, line_tic);
            }
        }
    }
}

fn run_window(g: &mut Game, f: &mut Front, out: &mut Outputs) {
    let mut plat = crate::platform::Platform::new(3);
    let snd = std::sync::Arc::new(std::sync::Mutex::new(std::mem::replace(
        &mut f.sound,
        SoundSystem::new(&g.wad, &g.w.info, 0),
    )));
    // the frontend keeps a handle; the audio thread mixes
    {
        let s2 = snd.clone();
        plat.start_audio(std::sync::Arc::new(std::sync::Mutex::new(move |buf: &mut [i16]| {
            if let Ok(mut s) = s2.lock() {
                s.mix(buf);
            }
        })));
    }
    let start = plat.ticks_ms();
    // scripted input for testing: DOOMRS_INPUT_SCRIPT lines "<step> down|up <key code or char>", "<step> shot <file.ppm>", "<step> quit"
    let mut script: Vec<(i64, String, String)> = std::env::var("DOOMRS_INPUT_SCRIPT")
        .ok()
        .and_then(|f| std::fs::read_to_string(f).ok())
        .map(|t| {
            t.lines()
                .filter_map(|l| {
                    let mut it = l.split_whitespace();
                    Some((it.next()?.parse().ok()?, it.next()?.to_string(), it.next().unwrap_or("").to_string()))
                })
                .collect()
        })
        .unwrap_or_default();
    script.reverse();
    let mut step_count: i64 = 0;
    let mut last_step: i64 = -1;
    let mut waiting: std::collections::VecDeque<TicCmd> = Default::default();
    let mut first = true;
    'outer: loop {
        let now_step = ((plat.ticks_ms() - start) * 35 / 1000) as i64;
        if now_step == last_step {
            std::thread::sleep(std::time::Duration::from_millis(1));
            continue;
        }
        let new_steps = now_step - last_step;
        last_step = now_step;
        for _ in 0..new_steps.min(4) {
            let (evs, quit) = plat.poll();
            if quit {
                break 'outer;
            }
            let mut evs = evs;
            step_count += 1;
            while let Some((st, what, arg)) = script.last().cloned() {
                if st > step_count {
                    break;
                }
                script.pop();
                let key = |a: &str| -> i32 { a.parse().unwrap_or_else(|_| a.bytes().next().unwrap_or(0) as i32) };
                match what.as_str() {
                    "down" => evs.push(Event::KeyDown(key(&arg))),
                    "up" => evs.push(Event::KeyUp(key(&arg))),
                    "quit" => break 'outer,
                    "shot" => {
                        let pal = f.rgb_palette();
                        let mut ppm = format!("P6 320 200 255\n").into_bytes();
                        for &c in f.video.screens[0].iter() {
                            ppm.extend_from_slice(&pal[c as usize * 3..c as usize * 3 + 3]);
                        }
                        let _ = std::fs::write(&arg, ppm);
                    }
                    _ => {}
                }
            }
            for e in evs {
                responder(g, f, &e);
            }
            f.time += 1;
            f.ui.menu_ticker();
            f.handle_actions(g);
            if waiting.len() < 3 {
                let chat = f.ui.chat_char();
                let cmd = g.build_ticcmd(chat);
                waiting.push_back(cmd);
            }
        }
        // mouse grab only while playing
        let playing = g.phase == Phase::Level && !f.ui.menu_active() && !g.paused;
        plat.set_grab(playing);
        std::mem::swap(&mut f.sound, &mut *snd.lock().unwrap());
        while let Some(cmd) = waiting.pop_front() {
            if !f.run_tic(g, cmd, out) {
                std::mem::swap(&mut f.sound, &mut *snd.lock().unwrap());
                break 'outer;
            }
        }
        if first {
            first = false;
            std::mem::swap(&mut f.sound, &mut *snd.lock().unwrap());
            continue;
        }
        f.sound.update(&g.w);
        std::mem::swap(&mut f.sound, &mut *snd.lock().unwrap());
        let melt = f.draw(g);
        if melt {
            // run the melt in real time; no tics meanwhile
            let mut m = f.rend.melt.take().unwrap();
            let mut t0 = plat.ticks_ms();
            loop {
                let t = plat.ticks_ms();
                let tics = ((t - t0) * 35 / 1000) as i32;
                if tics == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    continue;
                }
                t0 = t;
                let done = m.step(&mut f.video, tics);
                let (_, quit) = plat.poll();
                if quit {
                    break 'outer;
                }
                let pal = f.rgb_palette();
                plat.present(&f.video.screens[0], &pal);
                if done {
                    break;
                }
            }
            last_step = ((plat.ticks_ms() - start) * 35 / 1000) as i64;
        }
        let pal = f.rgb_palette();
        plat.present(&f.video.screens[0], &pal);
        if f.quit || g.quit_requested {
            break;
        }
    }
}

/// Who gets a report (ch01 §2.2).
fn responder(g: &mut Game, f: &mut Front, ev: &Event) {
    if g.ignore_input {
        return;
    }
    if f.with_ctx(g, |u, w, c| u.menu_responder(w, c, ev)) {
        f.handle_actions(g);
        return;
    }
    if g.phase == Phase::Level {
        if let Event::KeyDown(k) = *ev {
            if k == g.cfg.key_spy && (g.w.opts.deathmatch == 0 || g.singledemo) {
                let mut d = g.w.opts.displayplayer;
                loop {
                    d = (d + 1) % MAXPLAYERS;
                    if g.w.playeringame[d] || d == g.w.opts.consoleplayer {
                        break;
                    }
                }
                g.w.opts.displayplayer = d;
                return;
            }
        }
    }
    let title = g.phase == Phase::DemoScreen || (g.playback.is_some() && !g.singledemo);
    if title && g.pending == Pending::None && !g.singledemo {
        let opens = match *ev {
            Event::KeyDown(_) => true,
            Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0,
            _ => false,
        };
        if opens {
            f.ui.open_menu();
        }
        return;
    }
    if g.phase == Phase::Level {
        if f.with_ctx(g, |u, w, c| u.chat_responder(w, c, ev)) {
            return;
        }
        if let Event::KeyDown(k) = *ev {
            f.cheat_key(g, k);
        }
        if f.with_ctx(g, |u, w, c| u.automap_responder(w, c, ev)) {
            f.handle_actions(g);
            return;
        }
        f.handle_actions(g);
    }
    if g.phase == Phase::Finale && f.with_ctx(g, |u, w, c| u.finale_responder(w, c, ev)) {
        return;
    }
    g.game_responder_controls(ev);
}
