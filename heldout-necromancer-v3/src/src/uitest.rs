//! Scripted UI run: drives menus, automap, cheats, intermission, finale and save/load without a window.
//! `UITEST_OUT=<dir> cargo test ui_ -- --nocapture` also writes every checkpoint as a PPM picture.
use crate::game::*;
use crate::menu::*;

struct Ui { g: Box<Game>, n: usize }
impl Ui {
    fn new(iwad: &str) -> Option<Ui> {
        let dir = std::env::var("IWADS").unwrap_or("/home/doombuild12/spec/iwads".into());
        let path = format!("{}/{}", dir, iwad);
        let mut wad = crate::wad::Wad::new();
        if wad.add_file(&path).is_err() { eprintln!("{} not found, skipped", path); return None; }
        Some(Ui { g: Box::new(Game::new(wad, &path, None, false)), n: 0 })
    }
    fn tics(&mut self, n: i32) {
        for _ in 0..n {
            self.g.build_ticcmd();
            self.g.run_tic();
            self.g.gametic += 1;
            self.g.update_sounds();
            self.g.display();
            self.g.disp.melt = None;
        }
    }
    fn key(&mut self, k: i32) { self.g.key_event(true, k); self.g.key_event(false, k); self.tics(1); }
    fn text(&mut self, s: &str) { for c in s.bytes() { self.key(c as i32); } }
    /// Hold "use" for a moment, as the intermission and text screens expect.
    fn press_use(&mut self, wait: i32) {
        self.g.key_event(true, ' ' as i32);
        self.tics(3);
        self.g.key_event(false, ' ' as i32);
        self.tics(wait);
    }
    fn shot(&mut self, name: &str) {
        self.n += 1;
        let Ok(dir) = std::env::var("UITEST_OUT") else { return };
        let pal = self.g.gfx.rgb_palette();
        let mut out = b"P6\n320 200\n255\n".to_vec();
        for &p in &self.g.gfx.screens[0] { out.extend_from_slice(&pal[p as usize * 3..p as usize * 3 + 3]); }
        std::fs::write(format!("{}/{:02}-{}.ppm", dir, self.n, name), out).unwrap();
    }
}

#[test]
fn ui_doom1() {
    let Some(mut u) = Ui::new("freedoom1.wad") else { return };
    u.g.start_title();
    u.tics(5);
    assert_eq!(u.g.gamestate, GS_DEMOSCREEN);
    u.shot("title");
    u.key(KEY_ESCAPE);
    assert!(u.g.menuactive);
    u.shot("mainmenu");
    u.key(KEY_ENTER);
    u.shot("episodes");
    u.key(KEY_ENTER);
    u.shot("skill");
    u.key(KEY_ENTER);
    u.tics(40);
    assert_eq!((u.g.gamestate, u.g.gameepisode, u.g.gamemap, u.g.gameskill), (GS_LEVEL, 1, 1, 2));
    assert!(!u.g.menuactive);
    u.shot("e1m1");
    u.text("iddqd");
    u.tics(2);
    u.shot("iddqd");
    u.text("idkfa");
    u.tics(2);
    let p = &u.g.players[0];
    assert!(p.cheats & CF_GODMODE != 0 && p.armorpoints == 200 && p.cards.iter().all(|&c| c));
    u.shot("idkfa");
    u.g.key_event(true, KEY_UP);
    u.tics(30);
    u.g.key_event(false, KEY_UP);
    u.tics(40);
    u.key(KEY_TAB);
    u.tics(3);
    assert!(u.g.automapactive);
    u.shot("automap");
    u.key(KEY_TAB);
    u.key(KEY_ESCAPE);
    let frozen = u.g.hash_line().split_once("R=").unwrap().1.to_string();
    u.key(KEY_DOWN);
    u.shot("menu-in-level");
    u.key(KEY_ENTER);
    u.shot("options");
    // the game is paused while the menu is open (ALL covers gametic, so compare up to it)
    let now = u.g.hash_line().split_once("R=").unwrap().1.to_string();
    assert_eq!(frozen.split(" ALL").next(), now.split(" ALL").next());
    u.key(KEY_ESCAPE);
    u.key(KEY_F1);
    u.shot("help");
    u.key(KEY_ESCAPE);
    u.key(KEY_F1 + 9);
    u.shot("quit");
    u.key('n' as i32);
    assert!(!u.g.quit);
    u.g.exit_level();
    u.tics(3);
    assert_eq!(u.g.gamestate, GS_INTERMISSION);
    u.tics(60);
    u.shot("intermission-count");
    u.press_use(20);
    u.shot("intermission-done");
    u.press_use(30);
    u.shot("intermission-next");
    u.tics(200);
    assert_eq!((u.g.gamestate, u.g.gamemap), (GS_LEVEL, 2));
    u.shot("e1m2");
    for (cheat, name) in [("idclev18", "victory1"), ("idclev38", "victory3")] {
        u.text(cheat);
        u.tics(30);
        assert_eq!(u.g.gamemap, 8);
        u.g.exit_level();
        u.tics(400);
        assert_eq!(u.g.gamestate, GS_FINALE);
        u.shot(name);
        u.tics(6000);
        u.shot(name);
        u.g.defered_init_new(2, 1, 1);
        u.tics(5);
        assert_eq!(u.g.gamestate, GS_LEVEL);
    }
}

#[test]
fn ui_doom2() {
    let Some(mut u) = Ui::new("freedoom2.wad") else { return };
    u.g.init_new(2, 1, 1);
    u.tics(10);
    u.text("idclev06");
    u.tics(10);
    u.g.exit_level();
    u.tics(50);
    u.shot("d2-intermission");
    for _ in 0..3 { u.press_use(5); }
    u.tics(200);
    assert_eq!(u.g.gamestate, GS_FINALE);
    u.shot("d2-text");
    for _ in 0..3 { u.press_use(60); }
    assert_eq!((u.g.gamestate, u.g.gamemap), (GS_LEVEL, 7));
    u.text("idclev30");
    u.tics(10);
    u.g.exit_level();
    for _ in 0..4 { u.press_use(5); }
    u.tics(3000);
    u.shot("d2-after30");
    for i in 0..4 {
        u.press_use(20 + i);
        assert!(u.g.gamestate == GS_FINALE);
        u.shot("d2-cast");
    }
}

/// Save through the menu, play on, load again: the world must be back.
#[test]
fn ui_save_load() {
    let Some(mut u) = Ui::new("freedoom2.wad") else { return };
    let dir = std::env::temp_dir().join(format!("doom-rs-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_current_dir(&dir).unwrap();
    u.g.init_new(3, 1, 2);
    u.g.key_event(true, KEY_UP);
    u.g.key_event(true, KEY_RCTRL);
    u.tics(200);
    u.g.key_event(false, KEY_UP);
    u.g.key_event(false, KEY_RCTRL);
    u.key(KEY_F1 + 1);
    u.key(KEY_ENTER);
    u.text("test");
    u.key(KEY_ENTER);
    u.tics(3);
    let snap = |g: &Game| { let p = &g.players[0]; let m = &g.mobjs[p.mo]; (m.x, m.y, m.angle, p.health, p.ammo, p.killcount, g.gamemap) };
    let a = snap(&u.g);
    u.shot("saved");
    u.g.key_event(true, KEY_DOWN);
    u.tics(60);
    u.g.key_event(false, KEY_DOWN);
    assert_ne!(a, snap(&u.g));
    u.key(KEY_F1 + 2);
    u.key(KEY_ENTER);
    u.tics(1);
    u.shot("loaded");
    let b = snap(&u.g);
    assert_eq!((a.3, a.4, a.5, a.6), (b.3, b.4, b.5, b.6));
    assert!((a.0 - b.0).abs() < 8 << 16 && (a.1 - b.1).abs() < 8 << 16 && a.2 == b.2, "{:?} {:?}", a, b);
    u.tics(200);
    std::env::set_current_dir("/").unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
