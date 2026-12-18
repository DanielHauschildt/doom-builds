//! The program around the game: options, time steps, commands, pictures. No SDL here.
use crate::cmd::*;
use crate::game::*;
use crate::headless::*;
use crate::input::*;
use crate::render::Renderer;
use crate::settings::Settings;
use crate::ui::{Ui, UiRequest};
use crate::video::{DisplayState, Frame};
use std::collections::VecDeque;

pub struct ScriptEvent {
    pub tic: i32,
    pub action: String,
}

pub struct Engine {
    pub game: Game,
    pub ui: Ui,
    pub renderer: Renderer,
    pub settings: Settings,
    pub config_path: String,
    pub cmd: CmdBuilder,
    pub view: u8,
    pub zoom: u8,
    pub frame: Frame,
    pub display: DisplayState,
    pub palettes: Vec<[u8; 768]>,
    pub blue_palettes: Vec<[u8; 768]>,
    pub waiting: VecDeque<TicCmd>,
    pub maketic: i64,
    pub quit: bool,
    pub quit_message: Option<String>,
    pub nodraw: bool,
    pub timedemo: bool,
    pub script: VecDeque<ScriptEvent>,
    pub shot_dir: String,
    pub shot_count: u32,
    pub devparm: bool,
    pub last_view: u8,
    pub last_displayplayer: usize,
    pub frames_drawn: u64,
    pub saving_from_cmd: bool,
    pub bot: Option<crate::bot::Bot>,
    pub stats_at_end: bool,
    pub quit_at: Option<i32>,
}

impl Engine {
    pub fn new(args: &[String]) -> Engine {
        let config_path = arg_value(args, "-config").unwrap_or_else(|| "default.cfg".to_string());
        let settings = Settings::load(&config_path);
        let mut game = load_game(args);
        game.savedir = arg_value(args, "-savedir").unwrap_or_else(|| ".".to_string());
        game.sound.sfx_volume = settings.sfx_volume.clamp(0, 15);
        game.sound.music_volume = settings.music_volume.clamp(0, 15);
        game.set_snd_channels(settings.snd_channels.max(1) as usize);
        game.nodraw = has_arg(args, "-nodraw");
        let mut turbo = 100;
        if let Some(i) = args.iter().position(|a| a.eq_ignore_ascii_case("-turbo")) {
            turbo = match args.get(i + 1) {
                None => 200,
                Some(v) => v.parse::<i32>().unwrap_or(0),
            }
            .clamp(10, 400);
        }
        let mut cmd = CmdBuilder::new(turbo);
        if let Some(d) = arg_value(args, "-dup") {
            let d: i32 = d.parse().unwrap_or(0);
            if d < 1 {
                fatal("-dup must be at least 1");
            }
            cmd.ticdup = d;
            game.dup = d;
        }
        let renderer = Renderer::new(&game);
        let ui = Ui::new(&game, &settings);
        let view = arg_value(args, "-view").and_then(|v| v.parse::<u8>().ok()).map(|v| v.min(3)).unwrap_or(if game.variant_on { 1 } else { 0 });
        // palettes
        let pl = game.wad.check_num("PLAYPAL").map(|l| game.wad.lump(l).to_vec()).unwrap_or_default();
        let mut palettes = Vec::new();
        for p in 0..14 {
            let mut a = [0u8; 768];
            if pl.len() >= (p + 1) * 768 {
                a.copy_from_slice(&pl[p * 768..(p + 1) * 768]);
            }
            palettes.push(a);
        }
        let mut blue_palettes = Vec::new();
        for p in 0..9 {
            let mut a = palettes[0];
            let k = p as f32 / 9.0;
            for c in 0..256 {
                let r = a[c * 3] as f32;
                let g = a[c * 3 + 1] as f32;
                let b = a[c * 3 + 2] as f32;
                a[c * 3] = (r * (1.0 - k)) as u8;
                a[c * 3 + 1] = (g * (1.0 - k) + 40.0 * k) as u8;
                a[c * 3 + 2] = (b + (255.0 - b) * k) as u8;
            }
            blue_palettes.push(a);
        }
        let mut e = Engine {
            game,
            ui,
            renderer,
            settings,
            config_path,
            cmd,
            view,
            zoom: 1,
            frame: Frame::new(320, 200),
            display: DisplayState::default(),
            palettes,
            blue_palettes,
            waiting: VecDeque::new(),
            maketic: 0,
            quit: false,
            quit_message: None,
            nodraw: has_arg(args, "-nodraw"),
            timedemo: false,
            script: VecDeque::new(),
            shot_dir: arg_value(args, "-shotdir").unwrap_or_else(|| ".".to_string()),
            shot_count: 0,
            devparm: has_arg(args, "-devparm"),
            last_view: 255,
            last_displayplayer: 99,
            frames_drawn: 0,
            saving_from_cmd: false,
            bot: arg_value(args, "-bot").map(|s| crate::bot::Bot::new(s.parse().unwrap_or(1))),
            stats_at_end: has_arg(args, "-paintstats"),
            quit_at: arg_value(args, "-quitat").and_then(|v| v.parse().ok()),
        };
        if let Some(b) = e.bot.as_mut() {
            b.giveup_at = arg_value(args, "-botgiveup").and_then(|v| v.parse().ok());
            b.dive_mode = has_arg(args, "-botdive");
            b.no_use = has_arg(args, "-botnouse");
            b.painter = has_arg(args, "-botpainter");
        }
        e.start(args);
        e
    }

    fn start(&mut self, args: &[String]) {
        let g = &mut self.game;
        g.respawnparm = has_arg(args, "-respawn");
        g.fastparm = has_arg(args, "-fast");
        g.nomonsters = has_arg(args, "-nomonsters");
        if has_arg(args, "-deathmatch") {
            g.deathmatch = 1;
        }
        if has_arg(args, "-altdeath") {
            g.deathmatch = 2;
        }
        if has_arg(args, "-solo-net") {
            g.solo_net = true;
            g.netgame = true;
        }
        if let Some(t) = arg_value(args, "-timer") {
            g.timelimit = t.parse().unwrap_or(0);
        }
        if has_arg(args, "-avg") {
            g.timelimit = 20;
        }
        let first_digit = |s: &str| s.chars().next().and_then(|c| c.to_digit(10)).map(|d| d as i32).unwrap_or(0);
        let mut skill = 2;
        let mut episode = 1;
        let mut map = 1;
        let mut autostart = false;
        if let Some(s) = arg_value(args, "-skill") {
            skill = first_digit(&s) - 1;
            autostart = true;
        }
        if let Some(s) = arg_value(args, "-episode") {
            episode = first_digit(&s);
            map = 1;
            autostart = true;
        }
        if let Some(i) = args.iter().position(|a| a.eq_ignore_ascii_case("-warp")) {
            if let Some(a1) = args.get(i + 1).filter(|v| !v.starts_with('-')) {
                if g.commercial {
                    map = a1.parse().unwrap_or(1);
                } else {
                    episode = first_digit(a1);
                    map = args.get(i + 2).filter(|v| !v.starts_with('-')).map(|v| first_digit(v)).unwrap_or(1);
                }
                autostart = true;
            }
        }
        let record = arg_value(args, "-record");
        if let Some(r) = &record {
            let maxdemo = arg_value(args, "-maxdemo").and_then(|v| v.parse().ok());
            g.record_demo(r, maxdemo);
            autostart = true;
        }
        if let Some(d) = arg_value(args, "-playdemo") {
            g.demo.singledemo = true;
            g.defer_play_demo(&demo_lump_name(&d));
        } else if let Some(d) = arg_value(args, "-timedemo") {
            g.demo.singledemo = true;
            g.demo.timedemo = true;
            self.timedemo = true;
            g.defer_play_demo(&demo_lump_name(&d));
        } else if let Some(s) = arg_value(args, "-loadgame") {
            g.loadgame_slot = first_digit(&s);
            g.gameaction = GameAction::LoadGame;
        } else if autostart || g.netgame {
            g.init_new(skill, episode, map);
        } else {
            g.start_title();
        }
        if record.is_some() {
            g.begin_recording();
        }
        if let Some(path) = arg_value(args, "-script") {
            self.load_script(&path);
        }
    }

    pub fn load_script(&mut self, path: &str) {
        let Ok(text) = std::fs::read_to_string(path) else { fatal(&format!("script {} not found", path)) };
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let mut it = line.splitn(2, char::is_whitespace);
            let tic: i32 = it.next().unwrap_or("0").parse().unwrap_or(0);
            let action = it.next().unwrap_or("").trim().to_string();
            self.script.push_back(ScriptEvent { tic, action });
        }
    }

    fn key_by_name(name: &str) -> i32 {
        match name {
            "up" => KEY_UPARROW,
            "down" => KEY_DOWNARROW,
            "left" => KEY_LEFTARROW,
            "right" => KEY_RIGHTARROW,
            "ctrl" | "fire" => KEY_RCTRL,
            "shift" => KEY_RSHIFT,
            "alt" => KEY_RALT,
            "space" | "use" => b' ' as i32,
            "enter" => KEY_ENTER,
            "escape" | "esc" => KEY_ESCAPE,
            "backspace" => KEY_BACKSPACE,
            "tab" => KEY_TAB,
            "pause" => KEY_PAUSE,
            "minus" => b'-' as i32,
            "equals" => b'=' as i32,
            "f1" => KEY_F1,
            "f2" => KEY_F2,
            "f3" => KEY_F3,
            "f6" => KEY_F6,
            "f9" => KEY_F9,
            "f12" => KEY_F12,
            s if s.len() == 1 => s.as_bytes()[0] as i32,
            _ => 0,
        }
    }

    /// Script actions due at the current game tic.
    fn run_script(&mut self) {
        while let Some(ev) = self.script.front() {
            if ev.tic > self.game.gametic {
                break;
            }
            let ev = self.script.pop_front().unwrap();
            let parts: Vec<&str> = ev.action.split_whitespace().collect();
            match parts.as_slice() {
                ["down", k] => self.post_event(InputEvent::KeyDown(Self::key_by_name(k))),
                ["up", k] => self.post_event(InputEvent::KeyUp(Self::key_by_name(k))),
                ["press", k] => {
                    let k = Self::key_by_name(k);
                    self.post_event(InputEvent::KeyDown(k));
                    self.post_event(InputEvent::KeyUp(k));
                }
                ["type", s] => {
                    for c in s.bytes() {
                        self.post_event(InputEvent::KeyDown(c as i32));
                        self.post_event(InputEvent::KeyUp(c as i32));
                    }
                }
                ["mouse", b, dx, dy] => {
                    let ev = InputEvent::Mouse { buttons: b.parse().unwrap_or(0), dx: dx.parse().unwrap_or(0), dy: dy.parse().unwrap_or(0) };
                    self.post_event(ev)
                }
                ["pointer", dx, dy] => self.post_event(InputEvent::MouseMotion { dx: dx.parse().unwrap_or(0), dy: dy.parse().unwrap_or(0) }),
                ["view", v] => {
                    self.view = v.parse::<u8>().unwrap_or(0).min(3);
                }
                ["shot", name] => {
                    let n = if name.starts_with('/') { name.to_string() } else { format!("{}/{}", self.shot_dir, name) };
                    self.screenshot(Some(&n));
                }
                ["splat", x, y, r, side] => {
                    let side = if *side == "theirs" { paint::THEIRS } else { paint::YOURS };
                    let (x, y, r): (i32, i32, i32) = (x.parse().unwrap_or(0), y.parse().unwrap_or(0), r.parse().unwrap_or(0));
                    let cp = self.game.consoleplayer;
                    let (px, py) = self.game.players[cp].mo.map(|m| (self.game.mobjs[m as usize].x, self.game.mobjs[m as usize].y)).unwrap_or((0, 0));
                    self.game.splat(px + (x << 16), py + (y << 16), r << 16, side, None);
                }
                ["quit"] => self.quit = true,
                ["hurt", n] => {
                    let cp = self.game.consoleplayer;
                    if let Some(mo) = self.game.players[cp].mo {
                        self.game.damage_mobj(mo, None, None, n.parse().unwrap_or(10));
                    }
                }
                ["save", slot, desc] => {
                    self.game.savedescription = desc.to_string();
                    self.cmd.sendsave = Some(slot.parse().unwrap_or(0));
                }
                ["load", slot] => {
                    self.game.loadgame_slot = slot.parse().unwrap_or(0);
                    self.game.gameaction = GameAction::LoadGame;
                }
                ["stats"] => {
                    let g = &self.game;
                    println!("tic {}: E{}M{} lt {} share {}% left {} storm {}/{} health {} tank {} covered {}", g.gametic, g.gameepisode, g.gamemap, g.leveltime, g.paint.share(), g.paint.monsters_left, g.players[0].storm, g.players[0].storm_points, g.players[0].health, g.players[0].ammo[0], g.players[0].covered);
                }
                _ => eprintln!("script: unknown action '{}'", ev.action),
            }
        }
    }

    /// A report from the platform (chapter 01 §2.2).
    pub fn post_event(&mut self, ev: InputEvent) {
        let menu = self.ui.menu_active();
        if let InputEvent::KeyDown(k) = ev {
            if !menu && self.game.gamestate == GameState::Level {
                if k == self.settings.key_spy {
                    if self.game.deathmatch == 0 || self.game.demo.singledemo {
                        let g = &mut self.game;
                        loop {
                            g.displayplayer = (g.displayplayer + 1) % 4;
                            if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer {
                                break;
                            }
                        }
                    }
                    return;
                }
                if k == self.settings.key_view {
                    self.view = (self.view + 1) % 4;
                    return;
                }
            }
        }
        let view = self.view;
        if self.ui.responder(&mut self.game, &mut self.settings, view, &ev) {
            self.handle_ui_requests();
            return;
        }
        self.handle_ui_requests();
        // title loop: nothing else
        let g = &self.game;
        if (g.gamestate == GameState::DemoScreen || g.demo.playback) && !g.demo.singledemo && g.gameaction == GameAction::Nothing {
            return;
        }
        if g.demo.playback && self.timedemo {
            return;
        }
        // views 2/3: the zoom keys
        if self.view >= 2 && self.game.gamestate == GameState::Level && !self.ui.automap_active() {
            if let InputEvent::KeyDown(k) = ev {
                if k == b'-' as i32 {
                    self.zoom = self.zoom.saturating_sub(1);
                    return;
                }
                if k == b'=' as i32 {
                    self.zoom = (self.zoom + 1).min(2);
                    return;
                }
            }
        }
        let t = self.maketic;
        self.cmd.responder(&self.settings, &ev, t);
        self.game.demo.q_held = self.cmd.gamekeydown.contains(&self.settings.key_demo_quit);
    }

    fn handle_ui_requests(&mut self) {
        // saving from the menu goes through the next command (chapter 12 §4.2)
        if self.game.gameaction == GameAction::SaveGame && !self.saving_from_cmd {
            self.game.gameaction = GameAction::Nothing;
            self.cmd.sendsave = Some(self.game.savegame_slot);
        }
        for r in std::mem::take(&mut self.ui.requests) {
            match r {
                UiRequest::Quit => self.quit = true,
                UiRequest::NextView => self.view = (self.view + 1) % 4,
                UiRequest::ZoomIn => self.zoom = (self.zoom + 1).min(2),
                UiRequest::ZoomOut => self.zoom = self.zoom.saturating_sub(1),
            }
        }
    }

    fn screen_control(&mut self) -> Option<ScreenControl> {
        let g = &self.game;
        if self.view < 2 || g.gamestate != GameState::Level || g.displayplayer != g.consoleplayer {
            return None;
        }
        let mo = g.players[g.consoleplayer].mo?;
        let m = &g.mobjs[mo as usize];
        let mut predicted = m.angle;
        for c in &self.waiting {
            predicted = predicted.wrapping_add(((c.angleturn as i32) << 16) as u32);
        }
        let up_angle = if self.ui.automap_active() || self.view == 3 { std::f64::consts::FRAC_PI_2 } else { std::f64::consts::FRAC_PI_4 };
        let aim = if self.cmd.mouse_aim {
            match self.renderer.aim_at(g, self.view, self.zoom, self.cmd.pointer.0, self.cmd.pointer.1) {
                Some(crate::render::AimTarget::Point(x, y)) => Some((x, y)),
                None => None,
            }
        } else {
            None
        };
        Some(ScreenControl { up_angle, predicted_angle: predicted, body_x: m.x, body_y: m.y, aim })
    }

    /// One time step: make one command (chapter 01 §3.5).
    pub fn make_command(&mut self) {
        self.ui.menu_ticker();
        if self.waiting.len() > 2 {
            return;
        }
        if self.cmd.mouse_aim && self.cmd.gamekeydown.contains(&self.settings.key_fire) && self.maketic - self.cmd.last_mouse_tic >= 70 {
            self.cmd.mouse_aim = false;
        }
        let sc = self.screen_control();
        let recording = self.game.demo.recording;
        let mut c = self.cmd.build(&self.game, &self.settings, sc, recording);
        if let Some(b) = self.bot.as_mut() {
            let keep = c.buttons;
            c = b.build(&self.game);
            if keep & BT_SPECIAL != 0 {
                c.buttons = keep;
            }
        }
        if self.game.paused && c.buttons & BT_SPECIAL == 0 {
            // nothing special
        }
        self.waiting.push_back(c);
        self.maketic += 1;
    }


    /// Runs all waiting commands (one tic each).
    pub fn run_tics(&mut self) {
        while let Some(c) = self.waiting.pop_front() {
            self.run_one_tic(c);
            if self.quit {
                break;
            }
        }
    }

    pub fn run_one_tic(&mut self, c: TicCmd) {
        self.run_script();
        if let Some(q) = self.quit_at {
            if self.game.gametic >= q {
                if self.game.demo.recording {
                    self.game.demo.q_held = true;
                } else {
                    self.quit = true;
                    return;
                }
            }
        }
        let mut cmds = [TicCmd::default(); 4];
        cmds[self.game.consoleplayer] = c;
        self.game.menu_active = self.ui.menu_active();
        self.game.automapactive = self.ui.automap_active();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.game.ticker(&cmds)));
        if let Err(err) = r {
            if let Some(msg) = self.game.finish_recording() {
                eprintln!("{}", msg);
            }
            std::panic::resume_unwind(err);
        }
        if self.game.gamestate == GameState::Level || self.game.gamestate == GameState::Intermission || self.game.gamestate == GameState::Finale {
            self.ui.ticker(&mut self.game);
        }
        if self.game.gamestate == GameState::Level {
            if self.view != self.last_view || self.game.displayplayer != self.last_displayplayer {
                self.game.paint.camera_reset = true;
                self.last_view = self.view;
                self.last_displayplayer = self.game.displayplayer;
            }
            self.renderer.after_tic(&self.game);
            self.game.paint.camera_reset = false;
        }
        for e in std::mem::take(&mut self.game.events) {
            match e {
                GameEvent::Quit(msg) => {
                    self.quit = true;
                    if !msg.is_empty() {
                        self.quit_message = Some(msg);
                    }
                }
                GameEvent::Screenshot => self.screenshot(None),
                GameEvent::LevelLoaded => {
                    self.waiting.clear();
                    self.cmd.clear();
                    self.game.paint.camera_reset = true;
                }
                _ => {}
            }
        }
        if self.game.game_exit_requested {
            self.quit = true;
        }
    }

    /// Draws the picture into self.frame.
    pub fn draw(&mut self) {
        if self.nodraw {
            return;
        }
        let in_level = self.game.gamestate == GameState::Level;
        if self.view >= 1 && in_level {
            self.frame.resize(640, 400);
        } else {
            self.frame.resize(320, 200);
        }
        let pointer = if self.view >= 2 && self.cmd.mouse_aim { Some(self.cmd.pointer) } else { None };
        self.display = self.ui.draw(&mut self.game, &mut self.renderer, &self.settings, self.view, self.zoom, pointer, &mut self.frame);
        if let Some((px, py)) = pointer {
            if in_level && !self.ui.menu_active() && !self.ui.automap_active() && self.frame.w == 640 {
                // the pointer: a 9x9 cross in the brightest white
                for d in -4i32..=4 {
                    for (x, y) in [(px + d, py), (px, py + d)] {
                        if (0..640).contains(&x) && (0..336).contains(&y) {
                            self.frame.pixels[y as usize * 640 + x as usize] = 4;
                        }
                    }
                }
            }
        }
        for &l in &self.ui.last_seen_lines {
            if let Some(line) = self.game.level.lines.get_mut(l) {
                line.flags |= crate::game::level::ML_MAPPED;
            }
        }
        self.frames_drawn += 1;
    }

    pub fn palette(&self) -> &[u8; 768] {
        let p = self.display.palette.min(13);
        if self.display.blue && (1..=8).contains(&p) {
            &self.blue_palettes[p]
        } else {
            &self.palettes[p]
        }
    }

    /// RGB of the current frame, scaled up to at least 640x400, with gamma.
    pub fn frame_rgb(&self) -> (usize, usize, Vec<u8>) {
        let pal = self.palette();
        let gamma = &crate::game::info::GAMMATABLE[self.settings.usegamma.clamp(0, 4) as usize];
        let f = &self.frame;
        let scale = if f.w < 640 { 2 } else { 1 };
        let (w, h) = (f.w * scale, f.h * scale);
        let mut out = vec![0u8; w * h * 3];
        for y in 0..h {
            for x in 0..w {
                let c = f.pixels[(y / scale) * f.w + x / scale] as usize;
                let o = (y * w + x) * 3;
                out[o] = gamma[pal[c * 3] as usize];
                out[o + 1] = gamma[pal[c * 3 + 1] as usize];
                out[o + 2] = gamma[pal[c * 3 + 2] as usize];
            }
        }
        (w, h, out)
    }

    pub fn screenshot(&mut self, name: Option<&str>) {
        if self.nodraw {
            return;
        }
        self.draw();
        let mut n = 0;
        while self.ui.melting() && n < 300 {
            self.draw();
            n += 1;
        }
        let (w, h, rgb) = self.frame_rgb();
        let path = match name {
            Some(n) => n.to_string(),
            None => {
                self.shot_count += 1;
                format!("{}/shot{:04}.png", self.shot_dir, self.shot_count)
            }
        };
        if let Err(e) = crate::png::write_rgb(&path, w, h, &rgb) {
            eprintln!("screenshot {}: {}", path, e);
        }
    }

    pub fn shutdown(&mut self) {
        if let Some(msg) = self.game.finish_recording() {
            self.quit_message = Some(msg);
        }
        self.settings.sfx_volume = self.game.sound.sfx_volume;
        self.settings.music_volume = self.game.sound.music_volume;
        let p = self.config_path.clone();
        self.settings.save(&p);
        if let Some(m) = &self.quit_message {
            println!("{}", m);
        }
        if self.stats_at_end {
            let g = &self.game;
            println!("end: gametic {} state {:?} E{}M{} leveltime {} share {}% left {} storm {} covered {} health {} tank {}", g.gametic, g.gamestate, g.gameepisode, g.gamemap, g.leveltime, g.paint.share(), g.paint.monsters_left, g.players[0].storm, g.players[0].covered, g.players[0].health, g.players[0].ammo[0]);
            for (k, v) in &g.pstats {
                println!("  {:<22}{}", k, v);
            }
        }
    }
}
