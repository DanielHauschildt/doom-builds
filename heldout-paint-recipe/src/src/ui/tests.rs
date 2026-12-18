use super::*;
use crate::game::*;

fn pal(g: &Game) -> Vec<u8> {
    g.wad.lump_by_name("PLAYPAL")[..768].to_vec()
}

fn shot(ui: &mut Ui, g: &mut Game, r: &mut Renderer, s: &Settings, view: u8, name: &str) {
    let mut f = Frame::new(320, 200);
    ui.draw(g, r, s, view, 1, None, &mut f);
    // finish any melt
    let mut n = 0;
    while ui.melting() && n < 200 {
        ui.draw(g, r, s, view, 1, None, &mut f);
        n += 1;
    }
    let _ = std::fs::create_dir_all("target/ui-shots");
    png::write_indexed(&format!("target/ui-shots/{}.png", name), f.w, f.h, &f.pixels, &pal(g)).unwrap();
}

#[test]
fn screenshots() {
    let path = "/home/doombuild103/spec/iwads/freedoom1.wad";
    if !std::path::Path::new(path).exists() {
        return;
    }
    let mut g = crate::headless::load_game(&["x".into(), "-iwad".into(), path.into()]);
    let mut s = Settings::default();
    let mut r = Renderer::new(&g);
    let mut ui = Ui::new(&g, &s);
    // title page
    g.start_title();
    g.ticker(&[TicCmd::default(); 4]);
    ui.ticker(&mut g);
    shot(&mut ui, &mut g, &mut r, &s, 0, "title");
    g.init_new(2, 1, 1);
    for _ in 0..40 {
        g.ticker(&[TicCmd::default(); 4]);
        ui.ticker(&mut g);
    }
    let cp = g.consoleplayer;
    g.players[cp].message = Some("Picked up a clip.".into());
    g.players[cp].storm = 42;
    // paint some squares near the player
    if let Some(mo) = g.players[cp].mo {
        let (x, y) = (g.mo(mo).x >> 20, g.mo(mo).y >> 20);
        for dy in -6..6 {
            for dx in -6..6 {
                if let Some(i) = g.paint.index(x + dx, y + dy) {
                    g.paint.color[i] = if dx < 0 { paint::YOURS } else { paint::THEIRS };
                }
            }
        }
    }
    g.ticker(&[TicCmd::default(); 4]);
    ui.ticker(&mut g);
    shot(&mut ui, &mut g, &mut r, &s, 0, "level_hud");
    g.paint.countdown = Some(1000);
    g.players[cp].covered_flash = 30;
    shot(&mut ui, &mut g, &mut r, &s, 0, "all_clear");
    g.paint.countdown = None;
    g.players[cp].covered_flash = 0;
    s.screenblocks = 7;
    shot(&mut ui, &mut g, &mut r, &s, 0, "level_small");
    s.screenblocks = 9;
    shot(&mut ui, &mut g, &mut r, &s, 1, "level_640");
    // automap
    for l in g.level.lines.iter_mut().take(200) {
        l.flags |= 256;
    }
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_TAB));
    ui.am.reveal_all = true;
    g.ticker(&[TicCmd::default(); 4]);
    ui.ticker(&mut g);
    shot(&mut ui, &mut g, &mut r, &s, 0, "automap");
    shot(&mut ui, &mut g, &mut r, &s, 2, "automap_640");
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_TAB));
    // menus
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_ESCAPE));
    shot(&mut ui, &mut g, &mut r, &s, 0, "menu_main");
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(b'o' as i32));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_ENTER));
    shot(&mut ui, &mut g, &mut r, &s, 0, "menu_options");
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_BACKSPACE));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(b's' as i32));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_ENTER));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_ENTER));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(b'a' as i32));
    shot(&mut ui, &mut g, &mut r, &s, 0, "menu_save");
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_ESCAPE));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_ESCAPE));
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_F10));
    shot(&mut ui, &mut g, &mut r, &s, 0, "menu_quit");
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(b'n' as i32));
    assert!(!ui.menu_active());
    // cheats
    for &k in b"idkfa" {
        ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(k as i32));
    }
    assert!(g.players[cp].weaponowned[WP_BFG] && g.players[cp].storm == 100 && g.players[cp].cards[0]);
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_TAB));
    for &k in b"iddt" {
        ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(k as i32));
    }
    assert_eq!(ui.am.cheating, 1);
    ui.responder(&mut g, &mut s, 0, &InputEvent::KeyDown(KEY_TAB));
    // intermission
    g.exit_level();
    for _ in 0..300 {
        g.ticker(&[TicCmd::default(); 4]);
        ui.ticker(&mut g);
    }
    assert_eq!(g.gamestate, GameState::Intermission);
    shot(&mut ui, &mut g, &mut r, &s, 0, "intermission");
    let mut c = TicCmd::default();
    c.buttons = BT_ATTACK;
    g.ticker(&[c; 4]);
    ui.ticker(&mut g);
    for _ in 0..3 {
        g.ticker(&[TicCmd::default(); 4]);
        ui.ticker(&mut g);
    }
    g.ticker(&[c; 4]);
    ui.ticker(&mut g);
    for _ in 0..2 {
        g.ticker(&[TicCmd::default(); 4]);
        ui.ticker(&mut g);
    }
    shot(&mut ui, &mut g, &mut r, &s, 0, "intermission_map");
    // finale text
    g.gamemap = 8;
    g.start_finale();
    for _ in 0..400 {
        g.ticker(&[TicCmd::default(); 4]);
        ui.ticker(&mut g);
    }
    shot(&mut ui, &mut g, &mut r, &s, 0, "finale");
}
