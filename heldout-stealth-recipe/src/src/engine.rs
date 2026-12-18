//! The engine without any platform: input reports -> commands, tics, picture composition (01 §2-§3, 10 §0.4).
//! The SDL2 front end (main.rs) only feeds events, calls `tick_frame`, and shows `screen()`.
use crate::config::Config;
use crate::event::*;
use crate::game::cheat::Cheats;
use crate::game::types::*;
use crate::game::*;
use crate::render::{Melt, RenderInput, Renderer};
use crate::ui::finale::Finale;
use crate::ui::intermission::Intermission;
use crate::ui::menu::{Menu, MenuRequest, Settings};
use crate::ui::{Automap, Hud, StatusBar};
use crate::video::*;

const FORWARDMOVE: [i32; 2] = [0x19, 0x32];
const SIDEMOVE: [i32; 2] = [0x18, 0x28];
const ANGLETURN: [i32; 3] = [640, 1280, 320];

#[derive(Default)]
struct Input {
    keydown: Vec<bool>,
    mousebuttons: i32, joybuttons: i32, joyx: i32, joyy: i32,
    mousex: i32, mousey: i32,
    turnheld: i32,
    sendpause: bool,
    next_weapon: i32, // +1 next, -1 prev, 0 none
    dclick: [(bool, i32, i32); 2], // (state, time, clicks) forward button, strafe button
    turn_rest: i16,
}

pub struct Engine {
    pub game: Game,
    pub video: Video,
    pub renderer: Renderer,
    pub sb: StatusBar,
    pub hud: Hud,
    pub am: Automap,
    pub menu: Menu,
    pub inter: Intermission,
    pub finale: Finale,
    pub cheats: Cheats,
    pub config: Config,
    pub config_path: String,
    melt: Melt,
    pub melting: bool,
    input: Input,
    events: std::collections::VecDeque<Event>,
    /// palette number currently shown
    pub palette: usize,
    pub gamma: i32,
    wipegamestate: Option<GameState>,
    borderdrawcount: i32,
    last_menu_active: bool,
    pub quit_at: Option<std::time::Instant>,
    pub quit_now: bool,
    pub screenshot_dir: String,
    shot_count: u32,
    pub nodraw: bool,
    pub show_endoom: bool,
}

impl Engine {
    pub fn new(game: Game, config: Config, config_path: String) -> Engine {
        let wad = game.wad.clone();
        let renderer = Renderer::new(&wad, &game.assets);
        let settings = Settings {
            screenblocks: config.get("screenblocks").clamp(3, 11), detail: config.get("detaillevel").clamp(0, 1),
            mouse_sensitivity: config.get("mouse_sensitivity"), sfx_volume: config.get("sfx_volume").clamp(0, 15),
            music_volume: config.get("music_volume").clamp(0, 15), show_messages: config.get("show_messages") != 0,
            usegamma: config.get("usegamma").clamp(0, 4), joyb_fire: config.get("joyb_fire"), joyb_use: config.get("joyb_use"),
        };
        let mut e = Engine {
            sb: StatusBar::new(&wad, game.consoleplayer),
            hud: Hud::new(&wad, &game),
            am: Automap::new(&wad),
            menu: Menu::new(settings.clone()),
            inter: Intermission::new(),
            finale: Finale::new(),
            cheats: Cheats::default(),
            video: Video::new(),
            renderer, game, config, config_path,
            melt: Melt::new(), melting: false,
            input: Input { keydown: vec![false; 256], ..Default::default() },
            events: Default::default(),
            palette: 0, gamma: settings.usegamma,
            wipegamestate: Some(GameState::DemoScreen),
            borderdrawcount: 0, last_menu_active: false,
            quit_at: None, quit_now: false, screenshot_dir: ".".into(), shot_count: 0, nodraw: false, show_endoom: false,
        };
        e.renderer.set_view_size(settings.screenblocks, settings.detail);
        e.hud.show_messages = settings.show_messages;
        for i in 0..10 { e.hud.chat_macros[i] = e.config.get_str(&format!("chatmacro{}", i)); }
        e.game.sound.set_sfx_volume(settings.sfx_volume);
        e.game.sound.set_music_volume(settings.music_volume);
        e.game.sound.set_channels(e.config.get("snd_channels").max(1));
        e
    }

    /// Store the settings in the config and write the file (01 §7.1).
    pub fn save_config(&mut self) {
        let s = self.menu.settings.clone();
        self.config.set("screenblocks", s.screenblocks); self.config.set("detaillevel", s.detail);
        self.config.set("mouse_sensitivity", s.mouse_sensitivity); self.config.set("sfx_volume", s.sfx_volume);
        self.config.set("music_volume", s.music_volume); self.config.set("show_messages", s.show_messages as i32);
        self.config.set("usegamma", s.usegamma);
        if !self.config_path.is_empty() { self.config.save(&self.config_path); }
    }

    /// A report from keyboard, mouse or joystick (01 §2.1): waits in a ring of 64.
    pub fn post_event(&mut self, ev: Event) {
        self.events.push_back(ev);
        if self.events.len() >= 64 { self.events.clear(); }
    }

    /// 01 §2.2
    pub fn process_events(&mut self) {
        if self.game.commercial() && self.game.wad.check("MAP01").is_none() { self.events.clear(); return; }
        while let Some(ev) = self.events.pop_front() { self.responder(ev); }
    }

    fn responder(&mut self, ev: Event) {
        let g = &mut self.game;
        self.menu.automap_active = self.am.is_active();
        self.menu.chat_on = self.hud.chat_open();
        if self.menu.responder(g, &ev) { self.handle_menu_requests(); return; }
        self.handle_menu_requests();
        let g = &mut self.game;
        if g.gamestate == GameState::Level {
            if let Event::KeyDown(k) = ev {
                if k == self.config.key("key_spy") && (g.deathmatch == 0 || g.demo.singledemo) {
                    loop {
                        g.displayplayer = (g.displayplayer + 1) % MAXPLAYERS;
                        if g.playeringame[g.displayplayer] || g.displayplayer == g.consoleplayer { break; }
                    }
                    return;
                }
            }
        }
        let title = g.gamestate == GameState::DemoScreen || (g.demo.playback && !g.demo.singledemo);
        if title && g.gameaction == GameAction::Nothing && !g.demo.singledemo {
            let open = match ev { Event::KeyDown(_) => true, Event::Mouse { buttons, .. } | Event::Joystick { buttons, .. } => buttons != 0, _ => false };
            if open { self.menu.open(g); }
            return;
        }
        if g.gamestate == GameState::Level {
            if self.hud.responder(g, &ev) { return; }
            if let Event::KeyDown(k) = ev { self.cheats.responder(g, k); }
            let used = self.am.responder(g, &ev);
            self.feed_automap_cheats();
            if used { return; }
        }
        let g = &mut self.game;
        if g.gamestate == GameState::Finale && self.finale.responder(g, &ev) { return; }
        match ev {
            Event::KeyDown(k) => {
                if k == KEY_PAUSE || k == self.config.key("key_pause") { self.input.sendpause = true; return; }
                if k == self.config.key("key_nextweapon") { self.input.next_weapon = 1; }
                if k == self.config.key("key_prevweapon") { self.input.next_weapon = -1; }
                if (0..256).contains(&k) { self.input.keydown[k as usize] = true; }
            }
            Event::KeyUp(k) => { if (0..256).contains(&k) { self.input.keydown[k as usize] = false; } }
            Event::Mouse { buttons, dx, dy } => {
                let sens = self.menu.settings.mouse_sensitivity;
                let newb = buttons & !self.input.mousebuttons;
                for (name, d) in [("mouseb_nextweapon", 1), ("mouseb_prevweapon", -1)] {
                    let b = self.config.get(name); if b >= 0 && newb & (1 << b) != 0 { self.input.next_weapon = d; }
                }
                self.input.mousebuttons = buttons;
                self.input.mousex = dx * (sens + 5) / 10;
                self.input.mousey = dy * (sens + 5) / 10;
            }
            Event::Joystick { buttons, x, y } => {
                let newb = buttons & !self.input.joybuttons;
                for (name, d) in [("joyb_nextweapon", 1), ("joyb_prevweapon", -1)] {
                    let b = self.config.get(name); if b >= 0 && newb & (1 << b) != 0 { self.input.next_weapon = d; }
                }
                self.input.joybuttons = buttons; self.input.joyx = x; self.input.joyy = y;
            }
        }
    }

    fn handle_menu_requests(&mut self) {
        for r in self.menu.take_requests() {
            let g = &mut self.game;
            match r {
                MenuRequest::NewGame { skill, episode } => g.defered_init_new(skill, episode, 1),
                MenuRequest::LoadGame(slot) => { let p = g.save_path(slot); g.load_game(&p); }
                MenuRequest::SaveGame(slot, desc) => g.save_game(slot, &desc),
                MenuRequest::EndGame => { g.gameaction = GameAction::Nothing; g.start_title(); }
                MenuRequest::Quit { wait } => {
                    if wait { self.quit_at = Some(std::time::Instant::now() + std::time::Duration::from_millis(1500)); } else { self.quit_now = true; }
                }
                MenuRequest::ChangeViewSize(n) => { let d = self.menu.settings.detail; self.renderer.set_view_size(n, d); self.borderdrawcount = 3; }
                MenuRequest::ChangeDetail(d) => { let n = self.menu.settings.screenblocks; self.renderer.set_view_size(n, d); self.borderdrawcount = 3; }
                MenuRequest::Gamma(v) => { self.gamma = v; self.palette = 0; }
                MenuRequest::SfxVolume(v) => g.sound.set_sfx_volume(v),
                MenuRequest::MusicVolume(v) => g.sound.set_music_volume(v),
                MenuRequest::MouseSensitivity(_) => {}
                MenuRequest::ShowMessages(b) => self.hud.show_messages = b,
                MenuRequest::Message { text, priority } => {
                    let cp = g.consoleplayer; g.players[cp].message = Some(text); self.hud.message_priority = priority;
                }
                MenuRequest::Screenshot => g.gameaction = GameAction::Screenshot,
            }
        }
    }

    fn key_held(&self, name: &str) -> bool { let k = self.config.key(name); k >= 0 && self.input.keydown[k as usize] }
    fn mouse_held(&self, name: &str) -> bool { let b = self.config.get(name); b >= 0 && b < 31 && self.input.mousebuttons & (1 << b) != 0 }
    fn joy_held(&self, name: &str) -> bool { let b = self.config.get(name); b >= 0 && b < 31 && self.input.joybuttons & (1 << b) != 0 }

    /// G_BuildTiccmd (01 §2.5).
    pub fn build_ticcmd(&mut self) -> TicCmd {
        let mut cmd = TicCmd::default();
        let scale = self.game.opts.turbo_scale;
        let fwd = [FORWARDMOVE[0] * scale / 100, FORWARDMOVE[1] * scale / 100];
        let side = [SIDEMOVE[0] * scale / 100, SIDEMOVE[1] * scale / 100];
        let strafe = self.key_held("key_strafe") || self.mouse_held("mouseb_strafe") || self.joy_held("joyb_strafe");
        let speed = (self.key_held("key_speed") || self.mouse_held("mouseb_speed") || self.joy_held("joyb_speed") || self.config.get("joyb_speed") >= 20) as usize;
        let (right, left) = (self.key_held("key_right") || self.mouse_held("mouseb_turnright"), self.key_held("key_left") || self.mouse_held("mouseb_turnleft"));
        let (joyr, joyl) = (self.input.joyx > 0, self.input.joyx < 0);
        if right || left || joyr || joyl { self.input.turnheld += 1; } else { self.input.turnheld = 0; }
        let tspeed = if self.input.turnheld < 6 { 2 } else { speed };
        let (mut forward, mut sidemove, mut turn) = (0i32, 0i32, 0i32);
        if strafe {
            if right { sidemove += side[speed]; } if left { sidemove -= side[speed]; }
            if joyr { sidemove += side[speed]; } if joyl { sidemove -= side[speed]; }
        } else {
            if right { turn -= ANGLETURN[tspeed]; } if left { turn += ANGLETURN[tspeed]; }
            if joyr { turn -= ANGLETURN[tspeed]; } if joyl { turn += ANGLETURN[tspeed]; }
        }
        if self.key_held("key_up") { forward += fwd[speed]; }
        if self.key_held("key_down") { forward -= fwd[speed]; }
        if self.input.joyy < 0 { forward += fwd[speed]; }
        if self.input.joyy > 0 { forward -= fwd[speed]; }
        if self.key_held("key_straferight") || self.mouse_held("mouseb_straferight") || self.joy_held("joyb_straferight") { sidemove += side[speed]; }
        if self.key_held("key_strafeleft") || self.mouse_held("mouseb_strafeleft") || self.joy_held("joyb_strafeleft") { sidemove -= side[speed]; }
        cmd.chatchar = self.hud.dequeue_chat_char();
        if self.key_held("key_fire") || self.mouse_held("mouseb_fire") || self.joy_held("joyb_fire") { cmd.buttons |= BT_ATTACK; }
        if self.key_held("key_use") || self.mouse_held("mouseb_use") || self.joy_held("joyb_use") { cmd.buttons |= BT_USE; self.input.dclick[0].2 = 0; }
        // weapon
        if self.input.next_weapon != 0 && self.game.gamestate == GameState::Level {
            let w = self.next_weapon(self.input.next_weapon);
            cmd.buttons |= BT_CHANGE | ((w as u8) << BT_WEAPONSHIFT);
        } else {
            for i in 0..8 {
                if self.key_held(&format!("key_weapon{}", i + 1)) { cmd.buttons |= BT_CHANGE | ((i as u8) << BT_WEAPONSHIFT); break; }
            }
        }
        self.input.next_weapon = 0;
        if self.mouse_held("mouseb_forward") { forward += fwd[speed]; }
        if self.mouse_held("mouseb_backward") { forward -= fwd[speed]; }
        // double clicks
        if self.config.get("dclick_use") != 0 {
            let states = [self.mouse_held("mouseb_forward"), self.mouse_held("mouseb_strafe") || self.joy_held("joyb_strafe")];
            for k in 0..2 {
                let d = &mut self.input.dclick[k];
                if states[k] != d.0 && d.1 > 1 {
                    d.0 = states[k];
                    if d.0 { d.2 += 1; }
                    if d.2 == 2 { cmd.buttons |= BT_USE; d.2 = 0; } else { d.1 = 0; }
                } else {
                    d.1 += 1;
                    if d.1 > 20 { d.2 = 0; d.0 = false; }
                }
            }
        }
        forward += self.input.mousey;
        if strafe { sidemove += self.input.mousex * 2; } else { turn -= self.input.mousex * 8; }
        self.input.mousex = 0; self.input.mousey = 0;
        let maxplmove = fwd[1];
        forward = forward.clamp(-maxplmove, maxplmove);
        sidemove = sidemove.clamp(-maxplmove, maxplmove);
        cmd.forwardmove = forward as i8;
        cmd.sidemove = sidemove as i8;
        cmd.angleturn = turn as i16;
        if self.input.sendpause { self.input.sendpause = false; cmd.buttons = BT_SPECIAL | BTS_PAUSE; }
        if self.game.send_save {
            self.game.send_save = false;
            cmd.buttons = BT_SPECIAL | BTS_SAVEGAME | ((self.game.savegameslot as u8) << BTS_SAVESHIFT);
        }
        if self.game.demo.recording {
            cmd.angleturn = crate::game::demo::round_turn(&mut self.input.turn_rest, cmd.angleturn);
        }
        self.game.demo.quit_key_held = self.key_held("key_demo_quit");
        cmd
    }

    /// 01 §2.6
    fn next_weapon(&self, dir: i32) -> i32 {
        const ORDER: [i32; 9] = [WP_FIST, WP_CHAINSAW, WP_PISTOL, WP_SHOTGUN, WP_SUPERSHOTGUN, WP_CHAINGUN, WP_MISSILE, WP_PLASMA, WP_BFG];
        let g = &self.game;
        let p = &g.players[g.consoleplayer];
        let cur = if p.pendingweapon != WP_NOCHANGE { p.pendingweapon } else { p.readyweapon };
        let start = ORDER.iter().position(|&w| w == cur).unwrap_or(0) as i32;
        let mut i = start;
        loop {
            i = (i + dir).rem_euclid(9);
            if i == start { break; }
            let w = ORDER[i as usize];
            let ok = p.weaponowned[w as usize]
                && !(w == WP_SUPERSHOTGUN && !g.commercial())
                && !((w == WP_PLASMA || w == WP_BFG) && g.edition == Edition::Shareware)
                && !(w == WP_FIST && p.weaponowned[WP_CHAINSAW as usize] && p.powers[PW_STRENGTH] == 0);
            if ok { break; }
        }
        match ORDER[i as usize] { WP_CHAINSAW => 0, WP_SUPERSHOTGUN => 2, w => w }
    }

    /// One tic (01 §3.1) with the local command.
    pub fn run_tic(&mut self, local: TicCmd) {
        let mut cmds = [TicCmd::default(); MAXPLAYERS];
        for i in 0..MAXPLAYERS { cmds[i] = self.game.players[i].cmd; }
        let cp = self.game.consoleplayer;
        cmds[cp] = local;
        cmds[cp].consistancy = self.game.players[cp].cmd.consistancy;
        self.game.ticker(&cmds);
        self.handle_ui_events();
        if self.game.demo.exit_request.is_some() { return; }
        let g = &mut self.game;
        match g.gamestate {
            GameState::Level => { self.sb.ticker(g); self.am.ticker(g); self.hud.ticker(g); self.feed_automap_cheats(); }
            GameState::Intermission => self.inter.ticker(g),
            GameState::Finale => self.finale.ticker(g),
            GameState::DemoScreen => {}
        }
        self.handle_ui_events();
        self.game.gametic += 1;
    }

    fn handle_ui_events(&mut self) {
        let evs = std::mem::take(&mut self.game.ui_events);
        for e in evs {
            match e {
                UiEvent::StartIntermission => { self.am.close(); self.sb.stop(); self.inter.start(&mut self.game); }
                UiEvent::StartFinale => { self.am.close(); self.finale.start(&mut self.game); }
                UiEvent::LevelStart => {
                    self.input.keydown.iter_mut().for_each(|k| *k = false);
                    self.input.mousebuttons = 0; self.input.joybuttons = 0; self.input.joyx = 0; self.input.joyy = 0;
                    self.input.mousex = 0; self.input.mousey = 0; self.input.sendpause = false; self.game.send_save = false;
                    self.wipegamestate = None;
                    if self.am.is_active() { self.am.close(); }
                }
                UiEvent::PlayerSpawned(_) => { self.sb.start(&self.game); self.hud.start(&mut self.game); }
                UiEvent::Screenshot => self.screenshot(),
                UiEvent::AutomapStop => { if self.game.gamestate == GameState::Level { self.am.close(); } else { self.am.close_for_new_game(); } }
            }
        }
    }

    /// Closing the automap feeds key 0 to the cheats (10 §3).
    fn feed_automap_cheats(&mut self) {
        for _ in 0..self.am.take_cheat_feeds() { self.cheats.responder(&mut self.game, 0); }
    }

    /// Write the current screen as a PNG.
    pub fn screenshot(&mut self) {
        let path = format!("{}/shot{:04}.png", self.screenshot_dir, self.shot_count);
        self.shot_count += 1;
        self.write_png(&path);
    }
    pub fn write_png(&self, path: &str) {
        let mut rgb = vec![0u8; SCREENWIDTH * SCREENHEIGHT * 3];
        self.rgb_frame(&mut rgb, 3);
        crate::ui::debug::write_png(path, SCREENWIDTH, SCREENHEIGHT, &rgb);
    }

    /// Convert the screen to RGB (bpp 3) or BGRA/RGBX (bpp 4) through palette and gamma.
    pub fn rgb_frame(&self, out: &mut [u8], bpp: usize) {
        let pal = &self.renderer.playpal()[self.palette * 768..self.palette * 768 + 768];
        let gam = &crate::tables::GAMMA[self.gamma.clamp(0, 4) as usize];
        let mut lut = [[0u8; 3]; 256];
        for c in 0..256 { for k in 0..3 { lut[c][k] = gam[pal[c * 3 + k] as usize]; } }
        for (i, &c) in self.video.screens[0].iter().enumerate() {
            let o = &mut out[i * bpp..i * bpp + 3];
            o.copy_from_slice(&lut[c as usize]);
        }
    }

    /// D_Display (10 §0.4). Returns true if a melt has started.
    pub fn display(&mut self) -> bool {
        if self.nodraw { return false; }
        let g = &self.game;
        let resized = self.renderer.apply_view_size();
        if resized { self.borderdrawcount = 3; }
        let wipe = self.wipegamestate != Some(g.gamestate);
        if wipe { let s0 = self.video.screens[0].clone(); self.video.screens[2].copy_from_slice(&s0); }
        let (vx, vy, vw, vh) = self.renderer.view_window();
        let am_open = self.am.is_active();
        let detail = self.renderer.view_size().1;
        if g.gamestate == GameState::Level && !am_open && vw < SCREENWIDTH && g.gametic != 0 {
            let (s0, s1) = { let (a, b) = self.video.screens.split_at_mut(1); (&mut a[0], &b[0]) };
            self.hud.restore_text_strips(s0, s1, vx as i32, vy as i32, vw as i32, vh as i32, detail != 0);
        }
        match g.gamestate {
            GameState::Level => {
                if g.gametic != 0 {
                    if am_open { self.am.drawer(g, &mut self.video.screens[0]); }
                    let fullscreen = vh == SCREENHEIGHT;
                    let refresh = wipe || self.am.take_bar_refresh();
                    if let Some(p) = self.sb.drawer(g, &mut self.video, fullscreen, am_open, refresh) { self.palette = p; }
                    if !am_open {
                        let dp = g.displayplayer;
                        let l = g.lvl();
                        let input = RenderInput { map: &l.map, mobjs: &l.mobjs, player: &g.players[dp], states: &g.info.states,
                            texturetranslation: &g.texturetranslation, flattranslation: &g.flattranslation, skytexture: g.skytexture, leveltime: l.leveltime };
                        self.renderer.render_player_view(&input, &mut self.video.screens[0]);
                        let seen: Vec<usize> = self.renderer.seen_lines().to_vec();
                        let m = self.game.map_mut();
                        for li in seen { m.lines[li].flags |= crate::game::level::ML_MAPPED; }
                    }
                    self.hud.drawer(&mut self.video.screens[0], am_open);
                }
            }
            GameState::Intermission => self.inter.drawer(&self.game, &mut self.video),
            GameState::Finale => self.finale.drawer(&mut self.game, &mut self.video),
            GameState::DemoScreen => {
                let name = self.game.title.pagename.clone();
                if let Some(i) = self.game.wad.check(&name) { let d = self.game.wad.data(i).to_vec(); draw_patch(&mut self.video.screens[0], 0, 0, &d); }
            }
        }
        let g = &self.game;
        if wipe && g.gamestate != GameState::Level { self.palette = 0; }
        if wipe && g.gamestate == GameState::Level { self.borderdrawcount = 3; self.renderer.fill_back_screen(g.commercial(), &mut self.video.screens[1]); }
        if resized { self.renderer.fill_back_screen(g.commercial(), &mut self.video.screens[1]); }
        let menu_active = self.menu.is_active();
        if menu_active || self.last_menu_active || !self.game.viewactive { self.borderdrawcount = 3; }
        self.last_menu_active = menu_active;
        if g.gamestate == GameState::Level && !am_open && vw < SCREENWIDTH && self.borderdrawcount > 0 {
            self.borderdrawcount -= 1;
            let (a, b) = self.video.screens.split_at_mut(1);
            self.renderer.draw_view_border(&b[0], &mut a[0]);
        }
        if g.paused {
            let y = if am_open { 4 } else { vy as i32 + 4 };
            let d = g.wad.lump("M_PAUSE").to_vec();
            draw_patch(&mut self.video.screens[0], vx as i32 + (vw as i32 - 68) / 2, y, &d);
        }
        if wipe && !self.melting && self.wipegamestate.is_some() {
            self.wipegamestate = Some(self.game.gamestate);
            let (a, b) = self.video.screens.split_at_mut(2);
            self.melt.start(&b[0], &a[0], &mut self.game.rng);
            let s2 = self.video.screens[2].clone(); self.video.screens[0].copy_from_slice(&s2);
            self.melting = true;
            self.menu.drawer(&self.game, &mut self.video);
            return true;
        }
        self.wipegamestate = Some(self.game.gamestate);
        self.menu.drawer(&self.game, &mut self.video);
        false
    }

    /// Advance a running melt by `tics`; draws the menu on top. Returns true when finished.
    pub fn melt_step(&mut self, tics: i32) -> bool {
        let done = self.melt.step(tics, &mut self.video.screens[0]);
        self.menu.drawer(&self.game, &mut self.video);
        if done { self.melting = false; }
        done
    }

    /// Sounds follow the local player (01 §3.5 step 3).
    pub fn update_sound(&mut self) {
        let lis = self.game.listener();
        let Game { sound, level, .. } = &mut self.game;
        let lvl = level.as_ref();
        let pos = |id: crate::sound::OriginId| -> Option<(crate::fixed::Fixed, crate::fixed::Fixed)> {
            let l = lvl?;
            match id >> 32 {
                0 => l.mobjs.get(id as usize).map(|m| (m.x, m.y)),
                1 => l.map.sectors.get((id & 0xffff_ffff) as usize).map(|s| s.soundorg),
                _ => None,
            }
        };
        sound.update(lis.as_ref(), &pos);
    }

    /// The menu's skull and mouse wait move on once per time step (01 §3.5).
    pub fn menu_ticker(&mut self) { self.menu.ticker(); }
}

impl Engine {
    /// Debug commands for scripted tests (not reachable from the game's own controls):
    /// `print` prints the local player's state and the visibility; `teleport x y angle` moves the local body;
    /// `light n` sets the light of the body's sector; `dump` lists monsters with target/lastseen.
    pub fn script_exec(&mut self, w: &[String]) {
        let g = &mut self.game;
        if g.level.is_none() { return; }
        let cp = g.consoleplayer;
        match w[0].as_str() {
            "print" => {
                let Some(mo) = g.players[cp].mo else { return };
                let m = g.mo(mo).clone();
                let sec = g.map().subsectors[m.subsector].sector;
                println!("tic {} lt {} player x={} y={} z={} ang={} health={} sector={} light={} vis={} range={} weapon={} ammo={:?}",
                    g.gametic, g.lvl().leveltime, m.x >> 16, m.y >> 16, m.z >> 16, (m.angle as u64 * 360 / (1u64 << 32)), g.players[cp].health, sec,
                    g.map().sectors[sec].lightlevel, g.visibility(cp), g.sight_range(cp) >> 16, g.players[cp].readyweapon, g.players[cp].ammo);
            }
            "teleport" => {
                let Some(mo) = g.players[cp].mo else { return };
                let x = w[1].parse::<i32>().unwrap_or(0) << 16; let y = w[2].parse::<i32>().unwrap_or(0) << 16;
                let a = w.get(3).and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
                g.unset_thing_position(mo);
                { let m = g.mo_mut(mo); m.x = x; m.y = y; m.angle = ((a << 32) / 360) as u32; m.momx = 0; m.momy = 0; }
                g.set_thing_position(mo);
                let ss = g.mo(mo).subsector; let sec = g.map().subsectors[ss].sector;
                let (fh, ch) = (g.map().sectors[sec].floorheight, g.map().sectors[sec].ceilingheight);
                let m = g.mo_mut(mo); m.z = fh; m.floorz = fh; m.ceilingz = ch;
            }
            "light" => {
                let Some(mo) = g.players[cp].mo else { return };
                let ss = g.mo(mo).subsector; let sec = g.map().subsectors[ss].sector;
                g.map_mut().sectors[sec].lightlevel = w[1].parse().unwrap_or(160);
            }
            "dump" => {
                let r: Option<i32> = w.get(1).and_then(|s| s.parse().ok());
                let pm = g.players[cp].mo;
                for (i, m) in g.lvl().mobjs.iter().enumerate() {
                    if m.removed || m.flags & crate::tables::MF_COUNTS_AS_KILL == 0 { continue; }
                    let d = pm.map(|p| crate::fixed::approx_distance(m.x.wrapping_sub(g.mo(p).x), m.y.wrapping_sub(g.mo(p).y)) >> 16).unwrap_or(0);
                    if let Some(r) = r { if d > r { continue; } }
                    println!("  mobj {} type {} at ({},{}) dist {} health {} state {} target {:?} lastseen {} ambush {}",
                        i, m.typ, m.x >> 16, m.y >> 16, d, m.health, m.state, m.target, m.lastseen, m.flags & crate::tables::MF_AMBUSH != 0);
                }
            }
            "god" => { g.players[cp].cheats |= CF_GODMODE; }
            "exit" => g.exit_level(),
            "fatal" => crate::fatal("fatal error requested by script"),
            "audio" => {
                // mix some output and print its loudness (checks that sounds/music reach the mixer)
                let n: usize = w.get(1).and_then(|s| s.parse().ok()).unwrap_or(4410);
                let mut buf = vec![0i16; n * 2];
                g.sound.mixer().lock().unwrap().fill(&mut buf);
                let rms = (buf.iter().map(|&v| (v as f64) * (v as f64)).sum::<f64>() / buf.len() as f64).sqrt();
                println!("tic {} audio rms {:.1} peak {}", g.gametic, rms, buf.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0));
            }
            "secretexit" => g.secret_exit_level(),
            _ => eprintln!("unknown script command {:?}", w),
        }
    }
}
