//! Program start and the loop of time steps, tics and pictures (chapter 01 §1, §3.5), without any window.
//! The window part (src/sys) and the headless test runner both drive this.

use crate::draw::render::Renderer;
use crate::draw::video::{self, Palettes, Screen};
use crate::game::input::{Config, InputEvent, KEY_F1};
use crate::game::setup::StartOptions;
use crate::game::{Game, GameMode, TicCmd, BT_SPECIAL};
use crate::ui::Ui;

/// Command line with the rules of chapter 01 §1.2.
pub struct Args {
    pub words: Vec<String>,
}

impl Args {
    pub fn new(raw: Vec<String>) -> Args {
        let mut words = Vec::new();
        let mut i = 0;
        let expand = |path: &str| -> Vec<String> {
            let text = match std::fs::read(path) {
                Ok(t) => String::from_utf8_lossy(&t).to_string(),
                Err(_) => crate::game::fatal(&format!("No such response file: {}", path)),
            };
            let mut out = Vec::new();
            let mut cur = String::new();
            let mut inq = false;
            let mut has = false;
            for ch in text.chars() {
                if ch == '"' {
                    inq = !inq;
                    has = true;
                } else if ch.is_whitespace() && !inq {
                    if has {
                        out.push(std::mem::take(&mut cur));
                        has = false;
                    }
                } else {
                    cur.push(ch);
                    has = true;
                }
            }
            if inq {
                crate::game::fatal("Quotes unclosed in response file");
            }
            if has {
                out.push(cur);
            }
            out
        };
        while i < raw.len() {
            let w = &raw[i];
            if let Some(p) = w.strip_prefix('@') {
                words.extend(expand(p));
            } else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
                words.extend(expand(&raw[i + 1]));
                i += 1;
            } else {
                words.push(w.clone());
            }
            i += 1;
        }
        if words.len() >= 100 {
            crate::game::fatal("Too many words in the response files");
        }
        Args { words }
    }

    pub fn check(&self, name: &str) -> Option<usize> {
        self.words.iter().position(|w| w.eq_ignore_ascii_case(name))
    }

    pub fn has(&self, name: &str) -> bool {
        self.check(name).is_some()
    }

    /// The word after the option, if any.
    pub fn value(&self, name: &str) -> Option<String> {
        let i = self.check(name)?;
        self.words.get(i + 1).cloned()
    }

    /// All words after the option up to the next one starting with '-'.
    pub fn values(&self, name: &str) -> Vec<String> {
        match self.check(name) {
            Some(i) => self.words[i + 1..].iter().take_while(|w| !w.starts_with('-')).cloned().collect(),
            None => Vec::new(),
        }
    }
}

fn find_iwad(args: &Args) -> String {
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad",
        "freedm.wad",
    ];
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().to_string());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        dirs.extend(p.split(':').map(|s| s.to_string()));
    }
    dirs.extend(["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom"].iter().map(|s| s.to_string()));
    if let Some(name) = args.value("-iwad") {
        if std::path::Path::new(&name).is_file() {
            return name;
        }
        for d in &dirs {
            let p = format!("{}/{}", d, name);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        crate::game::fatal(&format!("IWAD file '{}' not found!", name));
    }
    for d in &dirs {
        for n in names {
            let p = format!("{}/{}", d, n);
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    crate::game::fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub struct App {
    pub game: Game,
    pub renderer: Renderer,
    pub ui: Ui,
    pub screen: Screen,
    pub palettes: Palettes,
    pub palette: usize,
    pub nodraw: bool,
    pub devparm: bool,
    pub dup: i32,
    pub config_path: String,
    /// Commands made but not yet run.
    pub pending: Vec<TicCmd>,
    pub shot_dir: String,
    pub shot_count: u32,
    pub frames: u64,
    pub ticlog: bool,
}

impl App {
    pub fn new(raw: Vec<String>, nosound: bool) -> App {
        let args = Args::new(raw);
        let config_path = args.value("-config").unwrap_or_else(|| "default.cfg".to_string());
        let config = Config::load(&config_path);
        let iwad = find_iwad(&args);
        let nodraw = args.has("-nodraw");
        let opts = StartOptions {
            iwad,
            files: args.values("-file"),
            gameversion: args.value("-gameversion"),
            pack: args.value("-pack"),
            nodeh: args.has("-nodeh"),
            nosound: nosound || nodraw,
        };
        let mut game = Game::new(&opts);
        game.input = crate::game::input::InputState::from_config(&config);
        game.sound.sfx_volume = config.get("sfx_volume").clamp(0, 15);
        game.sound.music_volume = config.get("music_volume").clamp(0, 15);
        game.sound.set_channels(config.get("snd_channels").clamp(1, 32) as usize);
        game.sound.pitchshift = config.get("snd_pitchshift") != 0;
        if let Some(d) = args.value("-savedir") {
            game.gl.savedir = d;
        }
        // demo files given on the command line are added lumps
        for opt in ["-playdemo", "-timedemo"] {
            if let Some(name) = args.value(opt) {
                let file = if name.to_lowercase().ends_with(".lmp") { name.clone() } else { format!("{}.lmp", name) };
                if std::path::Path::new(&file).is_file() {
                    let _ = game.wad.add_file(&file);
                }
            }
        }
        // game options
        game.nomonsters = args.has("-nomonsters");
        game.respawnparm = args.has("-respawn");
        game.fastparm = args.has("-fast");
        if args.has("-deathmatch") {
            game.deathmatch = 1;
        }
        if args.has("-altdeath") {
            game.deathmatch = 2;
        }
        if game.gameversion == crate::game::GameVersion::V1_2 && game.deathmatch == 2 {
            game.deathmatch = 1;
        }
        if let Some(t) = args.value("-timer") {
            game.timelimit = t.parse().unwrap_or(0);
        }
        if args.has("-avg") {
            game.timelimit = 20;
        }
        if let Some(i) = args.check("-turbo") {
            let scale = match args.words.get(i + 1) {
                None => 200,
                Some(w) => w.parse::<i32>().unwrap_or(0),
            };
            game.input.set_turbo(scale.clamp(10, 400));
        }
        if args.has("-solo-net") {
            game.netgame = true;
            game.solo_net = true;
        }
        game.input.shorttics = args.has("-shorttics");
        let mut dup = 1;
        if let Some(d) = args.value("-dup") {
            dup = d.parse().unwrap_or(0);
            if dup < 1 {
                crate::game::fatal("-dup must be at least 1");
            }
        }
        game.input.ticdup = dup;
        let mut renderer = Renderer::new(&game);
        renderer.set_view_size(config.get("screenblocks").clamp(3, 11), config.get("detaillevel").clamp(0, 1));
        let ui = Ui::new(&mut game, config);
        let palettes = Palettes::load(&game.wad);
        let mut app = App {
            game,
            renderer,
            ui,
            screen: video::new_screen(),
            palettes,
            palette: 0,
            nodraw,
            devparm: args.has("-devparm"),
            dup,
            config_path,
            pending: Vec::new(),
            shot_dir: args.value("-shotdir").unwrap_or_else(|| ".".to_string()),
            shot_count: 0,
            frames: 0,
            ticlog: std::env::var("TS_TICLOG").is_ok(),
        };
        app.choose_beginning(&args);
        app
    }

    /// Chapter 01 §1.1 step 5.
    fn choose_beginning(&mut self, args: &Args) {
        let g = &mut self.game;
        let mut skill = 2;
        let mut episode = 1;
        let mut map = 1;
        let mut autostart = false;
        if let Some(s) = args.value("-skill") {
            skill = s.chars().next().map(|c| c as i32 - '0' as i32 - 1).unwrap_or(2);
            autostart = true;
        }
        if let Some(e) = args.value("-episode") {
            episode = e.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
            map = 1;
            autostart = true;
        }
        if let Some(i) = args.check("-warp") {
            if let Some(w1) = args.words.get(i + 1) {
                if g.gamemode == GameMode::Commercial {
                    map = w1.parse().unwrap_or(1);
                } else {
                    episode = w1.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
                    map = 1;
                    if let Some(w2) = args.words.get(i + 2) {
                        if !w2.starts_with('-') {
                            map = w2.chars().next().map(|c| c as i32 - '0' as i32).unwrap_or(1);
                        }
                    }
                }
                autostart = true;
            }
        }
        if let Some(r) = args.value("-record") {
            let maxdemo = args.value("-maxdemo").and_then(|m| m.parse().ok());
            g.record_demo(&r, maxdemo);
            autostart = true;
        }
        let lumpname = |d: &str| -> String {
            let file = if d.to_lowercase().ends_with(".lmp") { d.to_string() } else { format!("{}.lmp", d) };
            if std::path::Path::new(&file).is_file() {
                let base = std::path::Path::new(&file).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                base.split('.').next().unwrap_or("").to_string()
            } else {
                d.to_string()
            }
        };
        if let Some(d) = args.value("-playdemo") {
            g.gl.singledemo = true;
            g.defered_play_demo(&lumpname(&d));
        } else if let Some(d) = args.value("-timedemo") {
            g.gl.singledemo = true;
            g.gl.timingdemo = true;
            g.defered_play_demo(&lumpname(&d));
        } else if let Some(n) = args.value("-loadgame") {
            let slot = n.parse().unwrap_or(0);
            let path = g.save_game_path(slot);
            g.load_game(&path);
        } else if autostart || g.netgame {
            g.init_new(skill, episode, map);
        } else {
            g.start_title();
        }
        if g.gl.demorecording {
            g.begin_recording();
        }
    }

    /// One input report.
    pub fn event(&mut self, ev: InputEvent) {
        if let InputEvent::KeyDown(k) = ev {
            if self.devparm && k == KEY_F1 {
                self.game.gameaction = crate::game::GameAction::Screenshot;
                return;
            }
        }
        if self.ui.responder(&mut self.game, &mut self.renderer, ev) {
            return;
        }
        self.game.input_responder(ev);
    }

    /// One time step: menu animation, then one command (unless 3 wait).
    pub fn time_step(&mut self) {
        if !self.ui.melt_active() {
            self.ui.menu_ticker(&mut self.game);
        }
        if self.pending.len() < 3 {
            self.game.gl.demo_quit_held = {
                let k = self.game.input.key_demo_quit;
                k > 0 && self.game.input.gamekeydown.get(k as usize).copied().unwrap_or(false)
            };
            let mut cmd = self.game.build_ticcmd();
            cmd.chatchar = self.ui.take_chat_char();
            self.pending.push(cmd);
        }
    }

    /// Runs all waiting commands. Returns false when the program should end.
    pub fn run_tics(&mut self) -> bool {
        let cmds = std::mem::take(&mut self.pending);
        for cmd in cmds {
            for d in 0..self.dup {
                let mut c = cmd;
                if d > 0 {
                    c.chatchar = 0;
                    if c.buttons & BT_SPECIAL != 0 {
                        c.buttons = 0;
                    }
                }
                self.game.ticker(c);
                if self.game.gl.quit {
                    return false;
                }
                self.after_tic();
            }
        }
        !self.ui.quit_requested
    }

    fn after_tic(&mut self) {
        if self.ticlog {
            let g = &self.game;
            let p = &g.players[0];
            let (ang, x, y) = p.mo.map(|m| (g.mobjs[m].angle, g.mobjs[m].x >> 16, g.mobjs[m].y >> 16)).unwrap_or((0, 0, 0));
            let act = g.tb.action.map(|a| format!("{:?}#{}{}", a.kind, a.tics, if a.left_ready { "L" } else { "" })).unwrap_or("-".into());
            println!(
                "tic {} lt {} {} act {} cmd f{} s{} t{} b{} wst {} ang {:08x} anchor {:08x} pos {},{} hp {} {:?}",
                g.gametic, g.leveltime, if g.tb.last_halted { "HALT" } else if g.tb.last_waited { "WAIT" } else { "RUN " }, act, p.cmd.forwardmove, p.cmd.sidemove, p.cmd.angleturn,
                p.cmd.buttons, p.psprites[0].state, ang, g.tb.anchor, x, y, p.health, g.gamestate
            );
        }
        if self.game.gl.input_reset_request {
            self.game.gl.input_reset_request = false;
            self.game.input.reset();
        }
        self.ui.ticker(&mut self.game);
        if self.game.gl.screenshot_request {
            self.game.gl.screenshot_request = false;
            self.save_screenshot(None);
        }
    }

    /// Draws one picture into `screen`. Returns the palette to show.
    pub fn draw(&mut self) -> usize {
        self.palette = self.ui.display(&mut self.game, &mut self.renderer, &mut self.screen);
        self.frames += 1;
        self.palette
    }

    pub fn rgb_palette(&self) -> [[u8; 3]; 256] {
        self.palettes.rgb(self.palette, self.ui.gamma())
    }

    pub fn save_screenshot(&mut self, name: Option<&str>) {
        let path = match name {
            Some(n) => format!("{}/{}.png", self.shot_dir, n),
            None => {
                self.shot_count += 1;
                format!("{}/shot{:04}.png", self.shot_dir, self.shot_count)
            }
        };
        let _ = std::fs::create_dir_all(&self.shot_dir);
        let pal = self.rgb_palette();
        let _ = video::write_screen_png(&path, &self.screen, &pal, 2);
    }

    /// Writes the settings and a recording that is being made (chapter 01 §7.1).
    pub fn shutdown(&mut self) {
        let mut c = self.ui.config.clone();
        c.set("sfx_volume", self.game.sound.sfx_volume);
        c.set("music_volume", self.game.sound.music_volume);
        c.save(&self.config_path);
        crate::game::finish_demo_recording();
    }

    /// ENDOOM as plain text (chapter 01 §7.1).
    pub fn endoom_text(&self) -> String {
        let mut s = String::new();
        if let Some(l) = self.game.wad.check_num("ENDOOM") {
            let d = self.game.wad.lump(l);
            for row in 0..25 {
                let mut line = String::new();
                for col in 0..80 {
                    let c = *d.get((row * 80 + col) * 2).unwrap_or(&32);
                    line.push(if (32..127).contains(&c) { c as char } else { ' ' });
                }
                s.push_str(line.trim_end());
                s.push('\n');
            }
        }
        s
    }
}
