// Ironwad: a DOOM v1.9 compatible engine for the Freedoom IWADs
#![allow(non_snake_case, clippy::all)]

mod args;
mod automap;
mod defs;
mod dehacked;
mod enemy;
mod finale;
mod g_game;
mod game;
mod hud;
mod info;
mod input;
mod inter;
mod intermission;
mod map;
mod maputl;
mod menu;
mod mobj;
mod platform;
mod pspr;
mod rdata;
mod render;
mod setup;
mod sight;
mod sound;
mod specials;
mod stbar;
mod strings;
mod tables;
mod user;
mod video;
mod wad;

use defs::*;
use game::Game;
use std::io::Write;

thread_local! {
    static SHEETDIR: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
    static SHEET: std::cell::RefCell<Vec<(i32, Vec<u8>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// write up to 16 frames as a 4x4 contact sheet
fn write_sheet(dir: &str, sheet: &mut Vec<(i32, Vec<u8>)>) {
    if sheet.is_empty() { return; }
    let (w, h) = (SCREENWIDTH * 4, SCREENHEIGHT * 4);
    let mut img = vec![0u8; w * h * 3];
    for (k, (_, rgb)) in sheet.iter().enumerate() {
        let (cx, cy) = ((k % 4) * SCREENWIDTH, (k / 4) * SCREENHEIGHT);
        for y in 0..SCREENHEIGHT {
            let d = ((cy + y) * w + cx) * 3;
            img[d..d + SCREENWIDTH * 3].copy_from_slice(&rgb[y * SCREENWIDTH * 3..(y + 1) * SCREENWIDTH * 3]);
        }
    }
    let _ = video::write_png(&format!("{}/sheet{:06}.png", dir, sheet[0].0), w, h, &img);
    sheet.clear();
}

pub fn quit(code: i32) -> ! {
    SHEETDIR.with(|d| if let Some(dir) = d.borrow().as_ref() { SHEET.with(|s| write_sheet(dir, &mut s.borrow_mut())); });
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    std::process::exit(code);
}

fn find_iwad() -> Option<String> {
    if let Some(p) = args::parm_value("-iwad") {
        return Some(p.to_string());
    }
    for n in ["freedoom2.wad", "freedoom1.wad", "doom2.wad", "doom.wad"] {
        if std::path::Path::new(n).is_file() {
            return Some(n.to_string());
        }
    }
    None
}

fn main() {
    args::init(std::env::args().collect());
    let Some(iwad) = find_iwad() else {
        eprintln!("usage: doom-rs -iwad <file.wad> [-playdemo name | -timedemo name [-nodraw] | -record name] [-skill n] [-episode n] [-warp e m]");
        quit(1);
    };
    let mut wad = wad::Wad::new();
    if let Err(e) = wad.add_file(&iwad) {
        eprintln!("cannot open IWAD {}: {}", iwad, e);
        quit(1);
    }
    for f in args::parm_values("-file") {
        if let Err(e) = wad.add_file(f) {
            eprintln!("cannot open {}: {}", f, e);
        }
    }
    let name = std::path::Path::new(&iwad).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut g = Game::new(wad, name);
    g.init();
    g.run();
}

impl Game {
    pub fn init(&mut self) {
        // DEHACKED lumps embedded in the IWAD (and PWADs), then -deh files
        let dehs: Vec<usize> = (0..self.wad.lumps.len()).filter(|&i| self.wad.lumps[i].name == "DEHACKED").collect();
        if args::check_parm("-nodeh").is_none() {
            for l in dehs {
                let text = String::from_utf8_lossy(self.wad.lump(l)).to_string();
                self.apply_dehacked(&text);
            }
        }
        for f in args::parm_values("-deh") {
            match std::fs::read(f) {
                Ok(d) => {
                    let t = String::from_utf8_lossy(&d).to_string();
                    self.apply_dehacked(&t);
                }
                Err(e) => eprintln!("cannot read {}: {}", f, e),
            }
        }
        self.rd = rdata::RenderData::init(&self.wad, &self.sprnames);
        self.p_init_pic_anims();
        self.p_init_switch_list();
        self.r_init();
        self.hu.show_messages = true;
    }

    pub fn run(&mut self) {
        self.nodrawers = args::check_parm("-nodraw").is_some();
        let mut startskill = 2;
        let mut startepisode = 1;
        let mut startmap = 1;
        let mut autostart = false;
        if let Some(s) = args::parm_value("-skill") {
            startskill = s.parse::<i32>().unwrap_or(3) - 1;
            autostart = true;
        }
        if let Some(s) = args::parm_value("-episode") {
            startepisode = s.parse().unwrap_or(1);
            startmap = 1;
            autostart = true;
        }
        let w = args::parm_values("-warp");
        if !w.is_empty() {
            if self.commercial() {
                startmap = w[0].parse().unwrap_or(1);
            } else {
                startepisode = w[0].parse().unwrap_or(1);
                startmap = w.get(1).and_then(|s| s.parse().ok()).unwrap_or(1);
            }
            autostart = true;
        }
        self.respawnparm = args::check_parm("-respawn").is_some();
        self.fastparm = args::check_parm("-fast").is_some();
        self.nomonsters = args::check_parm("-nomonsters").is_some();
        if args::check_parm("-deathmatch").is_some() { self.deathmatch = 1; }
        if args::check_parm("-altdeath").is_some() { self.deathmatch = 2; }
        self.playeringame[0] = true;

        let headless = self.nodrawers || args::check_parm("-novideo").is_some() || args::check_parm("-shotdir").is_some();
        let mut plat = None;
        if !headless {
            match platform::Platform::new("Ironwad", args::check_parm("-nosound").is_none()) {
                Ok((p, mixer)) => {
                    plat = Some(p);
                    self.snd.mixer = mixer;
                }
                Err(e) => eprintln!("video init failed ({}), running headless", e),
            }
        }
        let shotdir = args::parm_value("-shotdir").map(|s| s.to_string());
        let shotevery: i32 = args::parm_value("-shotevery").and_then(|s| s.parse().ok()).unwrap_or(35);
        if let Some(d) = &shotdir { let _ = std::fs::create_dir_all(d); }
        // -keys "tic:keycode,tic:keycode" injects key presses (for headless UI tests)
        let testkeys: Vec<(i32, i32)> = args::parm_value("-keys").map(|v| v.split(',').filter_map(|p| {
            let (a, b) = p.split_once(':')?;
            Some((a.parse().ok()?, b.parse().ok()?))
        }).collect()).unwrap_or_default();
        let botseed: u64 = args::parm_value("-bot").and_then(|s| s.parse().ok()).unwrap_or(0);
        let mut bot: u64 = botseed;
        let mut botturn: i16 = 0;
        let trace_from: i32 = args::parm_value("-trace").and_then(|s| s.parse().ok()).unwrap_or(-1);
        let testexit: i32 = args::parm_value("-testexit").and_then(|s| s.parse().ok()).unwrap_or(0);
        let montage = args::check_parm("-montage").is_some();
        SHEETDIR.with(|c| *c.borrow_mut() = if montage { shotdir.clone() } else { None });
        let maxtics: i64 = args::parm_value("-maxtics").and_then(|s| s.parse().ok()).unwrap_or(-1);

        if let Some(n) = args::parm_value("-record") {
            self.g_record_demo(n);
            autostart = true;
        }
        let singletics;
        if let Some(n) = args::parm_value("-playdemo") {
            self.singledemo = true;
            self.g_defered_play_demo(n);
            singletics = headless;
        } else if let Some(n) = args::parm_value("-timedemo") {
            self.singledemo = true;
            self.g_time_demo(n);
            singletics = true;
        } else {
            if autostart {
                self.g_init_new(startskill, startepisode, startmap);
            } else {
                self.d_start_title();
            }
            singletics = headless;
        }
        if self.demorecording {
            self.g_begin_recording();
        }
        self.starttime = std::time::Instant::now();
        let start = std::time::Instant::now();
        let mut events = Vec::new();
        loop {
            if let Some(p) = plat.as_mut() {
                p.poll(&mut events);
                if p.quit_requested {
                    if self.demorecording { self.input.quit_recording = true; } else { quit(0); }
                }
            }
            let ntics = if singletics {
                1
            } else {
                let target = (start.elapsed().as_secs_f64() * TICRATE as f64) as i64;
                let n = (target - self.gametic as i64).clamp(0, 10);
                if n == 0 {
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    // still process events so the menu responds
                    for ev in events.drain(..) { self.d_process_event(ev); }
                    continue;
                }
                n
            };
            for _ in 0..ntics {
                for &(t, k) in testkeys.iter() {
                    if t == self.gametic { events.push(input::Event::KeyDown(k)); }
                    if t + 1 == self.gametic { events.push(input::Event::KeyUp(k)); }
                }
                for ev in events.drain(..) { self.d_process_event(ev); }
                let mut cmd = self.g_build_ticcmd();
                if botseed != 0 {
                    // deterministic pseudo-random input for headless recording tests
                    bot = bot.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                    let r = (bot >> 33) as u32;
                    if self.gametic % 35 == 0 { botturn = ((r % 7) as i16 - 3) * 256; }
                    cmd.forwardmove = if r % 10 < 8 { 0x32 } else { -0x19 };
                    cmd.sidemove = ((r >> 4) % 3) as i8 * 0x18 - 0x18;
                    cmd.angleturn = botturn;
                    cmd.buttons = if (r >> 8) % 4 == 0 { BT_ATTACK } else { 0 } | if (r >> 10) % 16 == 0 { BT_USE } else { 0 };
                    if (r >> 14) % 64 == 0 { cmd.buttons |= BT_CHANGE | ((((r >> 20) % 7) as u8) << BT_WEAPONSHIFT); }
                }
                self.input.netcmds[self.consoleplayer] = cmd;
                if self.advancedemo { self.d_do_advance_demo(); }
                self.m_ticker();
                self.g_ticker();
                self.gametic += 1;
                if trace_from >= 0 && self.gametic >= trace_from {
                    let p = &self.players[self.consoleplayer];
                    eprintln!("tic {} hp {} st {:?} ammo {:?} max {:?} mo {:?} lt {}", self.gametic, p.health, p.playerstate, p.ammo, p.maxammo, p.mo, self.leveltime);
                }
                if testexit > 0 && self.gametic == testexit && self.gamestate == GameState::Level {
                    self.g_exit_level();
                }
                if let Some(d) = &shotdir {
                    // the melt wipe's M_Random calls happen on every gamestate change when drawing
                    if self.r.wipegamestate != Some(self.gamestate) {
                        self.r.wipegamestate = Some(self.gamestate);
                        for _ in 0..SCREENWIDTH { self.m_random(); }
                    }
                    if let Some(v) = args::parm_value("-viewplayer").and_then(|v| v.parse::<usize>().ok()) {
                        if v >= 1 && v <= MAXPLAYERS && self.playeringame[v - 1] { self.displayplayer = v - 1; }
                    }
                    if shotevery > 0 && self.gametic % shotevery == 0 {
                        self.d_display_nowipe();
                        let rgb = self.screen_rgb();
                        if montage {
                            let gt = self.gametic;
                            SHEET.with(|s| {
                                let mut s = s.borrow_mut();
                                s.push((gt, rgb));
                                if s.len() == 16 { write_sheet(d, &mut s); }
                            });
                        } else {
                            let _ = video::write_png(&format!("{}/f{:06}.png", d, self.gametic), SCREENWIDTH, SCREENHEIGHT, &rgb);
                        }
                    }
                }
                if maxtics >= 0 && self.gametic as i64 >= maxtics {
                    self.report_end_state();
                    if self.demorecording { self.g_check_demo_status(); }
                    quit(0);
                }
            }
            self.s_update_sounds();
            if shotdir.is_none() && !self.nodrawers {
                if let Some(p) = plat.as_mut() {
                    self.d_display(p);
                }
            }
        }
    }

    fn d_process_event(&mut self, ev: input::Event) {
        if self.m_responder(ev) { return; }
        self.g_responder(ev);
    }

    pub fn d_page_drawer(&mut self) {
        let n = self.pagename.clone();
        self.v_draw_patch(0, 0, &n);
    }

    /// draw the current frame into video.screen (no wipe)
    pub fn d_display_nowipe(&mut self) {
        match self.gamestate {
            GameState::Level => {
                if self.gametic != 0 {
                    if self.automapactive {
                        self.am_drawer();
                    } else {
                        let dp = self.displayplayer;
                        self.r_render_player_view(dp);
                    }
                    self.st_drawer();
                    self.hu_drawer();
                }
                self.video.palette = self.st_palette();
            }
            GameState::Intermission => { self.video.palette = 0; self.wi_drawer(); }
            GameState::Finale => { self.video.palette = 0; self.f_drawer(); }
            GameState::DemoScreen => { self.video.palette = 0; self.d_page_drawer(); }
        }
        if self.paused {
            self.v_draw_patch(126, 4, "M_PAUSE");
        }
        self.m_drawer();
    }

    fn d_display(&mut self, plat: &mut platform::Platform) {
        let wipe = self.r.wipegamestate != Some(self.gamestate);
        if wipe {
            self.video.wipe_start.copy_from_slice(&self.video.screen.clone());
        }
        self.d_display_nowipe();
        self.r.wipegamestate = Some(self.gamestate);
        if !wipe {
            let rgb = self.screen_rgb();
            plat.present(&rgb);
            return;
        }
        // melt wipe
        let end = self.video.screen.clone();
        self.video.wipe_end.copy_from_slice(&end);
        let mut ys = vec![0i32; SCREENWIDTH];
        ys[0] = -(self.m_random() % 16);
        for i in 1..SCREENWIDTH {
            let r = (self.m_random() % 3) - 1;
            ys[i] = ys[i - 1] + r;
            if ys[i] > 0 { ys[i] = 0; } else if ys[i] == -16 { ys[i] = -15; }
        }
        let mut last = std::time::Instant::now();
        loop {
            let mut tics = 0;
            while tics == 0 {
                let el = last.elapsed().as_secs_f64() * TICRATE as f64;
                tics = el as i32;
                if tics == 0 { std::thread::sleep(std::time::Duration::from_millis(2)); }
            }
            last = std::time::Instant::now();
            let mut done = true;
            for _ in 0..tics {
                for i in 0..SCREENWIDTH / 2 {
                    if ys[i] < 0 {
                        ys[i] += 1;
                        done = false;
                    } else if ys[i] < SCREENHEIGHT as i32 {
                        let mut dy = if ys[i] < 16 { ys[i] + 1 } else { 8 };
                        if ys[i] + dy >= SCREENHEIGHT as i32 { dy = SCREENHEIGHT as i32 - ys[i]; }
                        ys[i] += dy;
                        done = false;
                    }
                }
            }
            // compose: columns pairs; end screen revealed above ys, start screen shifted down
            for i in 0..SCREENWIDTH / 2 {
                let y0 = ys[i].max(0) as usize;
                for x in [2 * i, 2 * i + 1] {
                    for y in 0..SCREENHEIGHT {
                        let v = if y < y0 { self.video.wipe_end[y * SCREENWIDTH + x] } else { self.video.wipe_start[(y - y0) * SCREENWIDTH + x] };
                        self.video.screen[y * SCREENWIDTH + x] = v;
                    }
                }
            }
            self.m_drawer();
            let rgb = self.screen_rgb();
            plat.present(&rgb);
            if done { break; }
        }
        self.video.screen.copy_from_slice(&end);
    }
}
