//! `-uitest`: scripted scenarios that write PNG pictures of the ui.

use super::Ui;
use crate::draw::render::Renderer;
use crate::draw::video::{self, Palettes};
use crate::game::input::*;
use crate::game::setup::StartOptions;
use crate::game::*;

struct T {
    game: Game,
    r: Renderer,
    ui: Ui,
    screen: Vec<u8>,
    pal: Palettes,
    out: String,
    prefix: String,
}

impl T {
    fn tics(&mut self, n: i32, cmd: TicCmd) {
        for _ in 0..n {
            self.ui.menu_ticker(&mut self.game);
            let mut c = cmd;
            if self.game.input.sendsave {
                // let the game make the save command
                c = self.game.build_ticcmd();
            }
            self.game.ticker(c);
            self.ui.ticker(&mut self.game);
        }
    }
    fn key(&mut self, k: i32) {
        let used = self.ui.responder(&mut self.game, &mut self.r, InputEvent::KeyDown(k));
        if !used {
            self.game.input_responder(InputEvent::KeyDown(k));
        }
        let used = self.ui.responder(&mut self.game, &mut self.r, InputEvent::KeyUp(k));
        if !used {
            self.game.input_responder(InputEvent::KeyUp(k));
        }
    }
    fn keys(&mut self, s: &str) {
        for b in s.bytes() {
            self.key(b as i32);
        }
    }
    fn write(&self, name: &str, pal: usize) {
        let path = format!("{}/{}_{}.png", self.out, self.prefix, name);
        let rgb = self.pal.rgb(pal, self.ui.gamma());
        video::write_screen_png(&path, &self.screen, &rgb, 2).expect("png");
        println!("wrote {}", path);
    }
    /// Draws a picture, finishes a melt, writes it.
    fn shot(&mut self, name: &str) {
        let pal = self.ui.display(&mut self.game, &mut self.r, &mut self.screen);
        while self.ui.melt_active() {
            self.ui.melt_tick(&mut self.game, &mut self.screen, 1);
        }
        self.write(name, pal);
    }
    fn draw(&mut self) -> usize {
        let pal = self.ui.display(&mut self.game, &mut self.r, &mut self.screen);
        while self.ui.melt_active() {
            self.ui.melt_tick(&mut self.game, &mut self.screen, 1);
        }
        pal
    }
}

pub fn ui_test(args: &[String]) {
    let arg = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let iwad = arg("-iwad").unwrap_or_default();
    let out = arg("-uiout").unwrap_or_else(|| "/tmp/uitest".to_string());
    let _ = std::fs::create_dir_all(&out);
    let prefix = std::path::Path::new(&iwad).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let opts = StartOptions { iwad, files: vec![], gameversion: None, pack: None, nodeh: false, nosound: true };
    let mut game = Game::new(&opts);
    game.gl.savedir = out.clone();
    let r = Renderer::new(&game);
    let ui = Ui::new(&mut game, Config::defaults());
    let pal = Palettes::load(&game.wad);
    let mut t = T { game, r, ui, screen: video::new_screen(), pal, out, prefix };
    let doom2 = t.game.gamemode == GameMode::Commercial;
    let only = arg("-uionly").unwrap_or_default();
    let want = |s: &str| only.is_empty() || only.split(',').any(|o| o == s);
    let fire = TicCmd { buttons: BT_ATTACK, ..Default::default() };
    let none = TicCmd::default();

    // ---- title and menus
    if want("menu") {
        t.game.start_title();
        t.tics(2, none);
        t.shot("title");
        t.key(KEY_ESCAPE);
        t.tics(1, none);
        t.shot("menu_main");
        t.key(b'n' as i32);
        t.key(KEY_ENTER);
        t.shot("menu_episode_or_skill");
        if !doom2 {
            t.key(KEY_ENTER);
            t.shot("menu_skill");
        }
        t.key(KEY_ESCAPE);
        t.draw();
        t.key(KEY_ESCAPE);
        t.key(b'o' as i32);
        t.key(KEY_ENTER);
        t.shot("menu_options");
        t.key(b's' as i32);
        t.key(b's' as i32);
        t.key(KEY_ENTER);
        t.shot("menu_sound");
        t.key(KEY_ESCAPE);
        t.draw();
        t.key(KEY_F1);
        t.shot("help1");
        t.key(KEY_ENTER);
        t.shot("help2");
        t.key(KEY_ESCAPE);
        t.draw();
        t.key(KEY_F10);
        t.shot("quit");
        t.key(b'n' as i32);
        t.key(KEY_F3);
        t.shot("menu_load_empty");
        t.key(KEY_ESCAPE);
        t.key(KEY_F2);
        t.shot("note_save_without_game");
        t.key(b'x' as i32);
        t.draw();
        t.key(KEY_F7);
        t.draw();
    }

    // ---- a level
    if want("level") {
        t.game.init_new(2, 1, 1);
        t.tics(1, none);
        // melt frames
        t.ui.display(&mut t.game, &mut t.r, &mut t.screen);
        let mut n = 0;
        while t.ui.melt_active() {
            let done = t.ui.melt_tick(&mut t.game, &mut t.screen, 3);
            if n == 3 || n == 8 {
                t.write(&format!("melt{}", n), t.ui.palette);
            }
            n += 1;
            if done {
                break;
            }
        }
        t.tics(20, none);
        t.shot("level_start");
        // damage: red palette and face
        let c = t.game.consoleplayer;
        t.game.players[c].damagecount = 20;
        t.game.players[c].health = 45;
        if let Some(m) = t.game.players[c].mo {
            t.game.mobjs[m].health = 45;
        }
        t.game.players[c].cards[0] = true;
        t.game.players[c].cards[4] = true;
        t.game.players[c].weaponowned[2] = true;
        t.game.players[c].bonuscount = 6;
        t.tics(2, none);
        t.shot("level_hurt");
        t.game.player_message(c, "THIS IS A TEST MESSAGE");
        t.tics(1, none);
        t.shot("level_message");
        t.key(KEY_TAB);
        t.tics(1, none);
        t.shot("automap");
        t.keys("iddt");
        t.keys("iddt");
        t.key(b'g' as i32);
        t.key(b'm' as i32);
        t.tics(1, none);
        t.shot("automap_iddt2_grid");
        t.ui.responder(&mut t.game, &mut t.r, InputEvent::KeyDown(b'-' as i32));
        t.tics(30, none);
        t.ui.responder(&mut t.game, &mut t.r, InputEvent::KeyUp(b'-' as i32));
        t.shot("automap_zoomout");
        t.key(b'0' as i32);
        t.tics(1, none);
        t.shot("automap_overview");
        t.key(b'0' as i32);
        t.key(KEY_TAB);
        t.tics(1, none);
        t.shot("level_after_map");
        t.game.paused = true;
        t.shot("paused");
        t.game.paused = false;
        t.key(KEY_ESCAPE);
        t.tics(1, none);
        t.shot("level_menu");
        t.key(KEY_ESCAPE);
        t.draw();
        // view size
        t.key(KEY_MINUS);
        t.key(KEY_MINUS);
        t.tics(1, none);
        t.shot("level_small");
        t.key(KEY_EQUALS);
        t.key(KEY_EQUALS);
        t.key(KEY_EQUALS);
        t.key(KEY_EQUALS);
        t.tics(1, none);
        t.shot("level_full");
        t.key(KEY_MINUS);
        t.key(KEY_MINUS);
        t.draw();
        // save
        t.key(KEY_F2);
        t.key(KEY_ENTER);
        t.keys("ui test save");
        t.shot("menu_save_typing");
        t.key(KEY_ENTER);
        t.tics(2, none);
        t.shot("after_save");
        t.key(KEY_F3);
        t.shot("menu_load");
        t.key(KEY_ESCAPE);
        t.draw();
        // quick save question
        t.key(KEY_F6);
        t.shot("quicksave_menu");
        t.key(KEY_ENTER);
        t.keys("quick");
        t.key(KEY_ENTER);
        t.tics(2, none);
        t.key(KEY_F6);
        t.shot("quicksave_question");
        t.key(b'n' as i32);
        t.draw();
        t.key(KEY_F9);
        t.shot("quickload_question");
        t.key(KEY_ESCAPE);
        t.draw();
        // god face
        t.keys("iddqd");
        t.tics(3, none);
        t.shot("god");
    }

    // ---- intermission
    if want("inter") {
        if t.game.gamestate != GameState::Level || t.game.gamemap != 1 {
            t.game.init_new(2, 1, 1);
            t.tics(3, none);
            t.draw();
        }
        t.game.exit_level();
        t.tics(1, none);
        t.shot("inter_start");
        t.tics(200, none);
        t.shot("inter_stats");
        t.tics(1, fire);
        t.tics(2, none);
        t.tics(1, fire);
        t.tics(3, none);
        t.shot("inter_nextloc");
        t.tics(1, fire);
        t.tics(12, none);
        t.shot("next_level");
    }

    // ---- finale
    if want("finale") {
        if doom2 {
            t.game.init_new(2, 1, 30);
        } else {
            t.game.init_new(2, 1, 8);
        }
        t.tics(3, none);
        t.draw();
        t.game.exit_level();
        t.tics(2, none);
        if doom2 {
            // through the intermission
            for _ in 0..6 {
                t.tics(40, none);
                t.tics(1, fire);
            }
        }
        t.tics(300, none);
        t.shot("finale_text");
        if doom2 {
            t.tics(1, fire);
            t.tics(1, none);
            t.shot("cast_start");
            t.tics(200, none);
            t.shot("cast_later");
            t.key(b' ' as i32);
            t.tics(10, none);
            t.shot("cast_death");
        } else {
            for _ in 0..40 {
                t.tics(50, none);
                if t.game.finale.stage == 1 {
                    break;
                }
            }
            t.tics(2, none);
            t.shot("finale_end_e1");
            t.game.init_new(2, 3, 8);
            t.tics(3, none);
            t.draw();
            t.game.exit_level();
            for _ in 0..80 {
                t.tics(50, none);
                if t.game.finale.stage == 1 {
                    break;
                }
            }
            t.tics(600, none);
            t.shot("bunny_scroll");
            t.tics(600, none);
            t.shot("bunny_end");
        }
    }
    println!("ui test done, gametic {}", t.game.gametic);
}
