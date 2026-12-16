//! Whole-engine tests; they need the Freedoom IWADs of the specification and are skipped without them.
use crate::game::*;
use crate::input::*;
use crate::{data::*, math::*, Args};

const IWADS: &str = "/home/doombuild6/spec/iwads";
fn game(wad: &str, args: &str) -> Option<Game> {
    let p = format!("{}/{wad}.wad", std::env::var("DOOM_IWADS").unwrap_or(IWADS.into()));
    if !std::path::Path::new(&p).exists() { eprintln!("skipped: no {p}"); return None; }
    let mut a = vec!["-iwad".to_string(), p];
    a.extend(args.split_whitespace().map(String::from));
    let a = Args(a);
    let mut g = Game::new(&a);
    g.snd.enabled = true;
    g.start(&a);
    Some(g)
}
impl Game {
    fn step(&mut self, n: i32) {
        for _ in 0..n {
            self.build_ticcmd();
            if self.advancedemo { self.do_advance_demo(); }
            self.m_ticker();
            self.g_ticker();
            if self.quit { return; }
            self.gametic += 1;
            if self.displayable() { self.update_sounds(); self.display(); let mut v = vec![]; self.snd.mix(315, &mut v); }
        }
    }
    fn tap(&mut self, k: u8) { self.key_event(true, k); self.key_event(false, k); self.step(1); }
    fn typed(&mut self, s: &str) { for c in s.bytes() { self.key_event(true, c); self.key_event(false, c); } self.step(1); }
    /// Writes the frame for inspection when DOOM_SHOTS names a directory.
    fn shot(&self, name: &str) {
        if let Ok(d) = std::env::var("DOOM_SHOTS") { let mut v = self.rend.fb.clone(); v.extend_from_slice(&self.palette_rgb()); std::fs::write(format!("{d}/{name}"), v).unwrap(); }
    }
}
fn basegame() -> bool { cfg!(feature = "basegame") }

#[test]
fn spec17_idle_player_moves_world_every_8th_tic() {
    if basegame() { return; }
    let Some(mut g) = game("freedoom1", "-skill 4 -warp 1 1") else { return };
    g.step(20);
    let mons: Vec<usize> = g.live_mobjs().into_iter().filter(|&m| g.mobjs[m].player == NIL && g.mobjs[m].tics > 0).collect();
    assert!(mons.len() > 10);
    for _ in 0..40 {
        let before: Vec<_> = mons.iter().map(|&m| (g.mobjs[m].tics, g.mobjs[m].state)).collect();
        let world = g.leveltime & 7 == 0;
        g.step(1);
        let after: Vec<_> = mons.iter().map(|&m| (g.mobjs[m].tics, g.mobjs[m].state)).collect();
        assert_eq!(before != after, world, "leveltime {}", g.leveltime);
    }
    // turning alone does not move time; walking does
    while g.leveltime & 7 != 1 { g.step(1); }
    let sum = |g: &Game| mons.iter().map(|&m| g.mobjs[m].tics as i64).sum::<i64>();
    let (s, a) = (sum(&g), g.mobjs[g.players[0].mo].angle);
    g.input.down[KEY_LEFT as usize] = true; g.step(3); g.input.clear();
    assert!(sum(&g) == s && g.mobjs[g.players[0].mo].angle != a);
    g.input.down[KEY_UP as usize] = true; g.step(1); g.input.clear();
    assert_ne!(sum(&g), s);
}
#[test]
fn spec17_rocket_hangs_in_the_air() {
    if basegame() { return; }
    let Some(mut g) = game("freedoom2", "-skill 2 -warp 1 -nomonsters") else { return };
    g.step(3);
    g.typed("idkfa"); g.key_event(true, b'5'); g.step(1); g.key_event(false, b'5'); g.step(60);
    assert_eq!(g.players[0].readyweapon, WP_MISSILE);
    g.input.down[KEY_CTRL as usize] = true;
    let mut r = None;
    for _ in 0..60 { g.step(1); r = g.live_mobjs().into_iter().find(|&m| g.mobjs[m].typ == MT_ROCKET); if r.is_some() { break; } }
    g.input.clear();
    let r = r.expect("rocket");
    for _ in 0..16 {
        let (x, y, world) = (g.mobjs[r].x, g.mobjs[r].y, g.leveltime & 7 == 0);
        g.step(1);
        if g.mobj_removed(r) || g.mobjs[r].flags & MF_MISSILE == 0 { break; }
        assert_eq!((g.mobjs[r].x, g.mobjs[r].y) != (x, y), world);
    }
}
#[test]
fn saved_games_restore_the_state() {
    let Some(mut g) = game("freedoom1", "-skill 4 -warp 1 2") else { return };
    let dir = std::env::temp_dir().join(format!("doomrs{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::env::set_current_dir(&dir).unwrap();
    g.input.down[KEY_UP as usize] = true; g.step(50); g.input.clear();
    g.typed("iddqd");
    // save through the menu: F2, slot 2, name, enter
    g.tap(KEY_F1 + 1); g.tap(KEY_DOWN); g.tap(KEY_ENTER); g.typed("my save"); g.shot("save"); g.tap(KEY_ENTER);
    g.step(2);
    let p = dir.join("doomsav1.dsg");
    let d = std::fs::read(&p).expect("savegame");
    assert_eq!((&d[..8], *d.last().unwrap()), (&b"MY SAVE\0"[..], 0x1D));
    let key = |g: &Game| {
        let m = g.mobjs[g.players[0].mo];
        (g.live_mobjs().len(), m.x, m.y, m.angle, g.players[0].ammo, g.players[0].cheats, g.lines.iter().map(|l| l.special as i64).sum::<i64>())
    };
    let k = key(&g);
    g.input.down[KEY_DOWN as usize] = true; g.input.down[KEY_CTRL as usize] = true; g.step(40); g.input.clear();
    assert_ne!(key(&g), k);
    g.tap(KEY_F1 + 2); g.tap(b'2'); g.shot("load"); g.key_event(true, KEY_ENTER); g.key_event(false, KEY_ENTER);
    g.g_ticker();
    // the tic after loading has already run: positions at rest, counts and flags are unchanged
    assert_eq!((key(&g).0, key(&g).5, key(&g).6), (k.0, k.5, k.6));
    assert!((g.mobjs[g.players[0].mo].x - k.1).abs() < 16 * FRACUNIT);
    g.step(50);
    std::env::set_current_dir("/").unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
}
#[test]
fn menus_automap_and_cheats() {
    let Some(mut g) = game("freedoom1", "") else { return };
    g.step(5); g.shot("title");
    assert_eq!(g.gamestate, GameState::DemoScreen);
    g.tap(KEY_ESC); g.shot("main");
    g.tap(b'o'); g.tap(KEY_ENTER); g.shot("options");
    g.tap(KEY_BACKSPACE); g.tap(b'n'); g.tap(KEY_ENTER); g.shot("episode"); g.tap(KEY_ENTER); g.shot("skill"); g.tap(KEY_ENTER);
    assert_eq!((g.gamestate, g.gameskill, g.gameepisode, g.gamemap), (GameState::Level, 2, 1, 1));
    g.step(10);
    g.tap(KEY_TAB); assert!(g.automapactive); g.shot("automap");
    g.typed("iddt"); g.typed("iddt"); g.tap(b'g'); g.tap(b'm'); g.shot("automap2"); g.tap(b'0'); g.shot("automap3");
    g.tap(KEY_TAB); assert!(!g.automapactive);
    g.step(2); g.shot("after_automap");
    g.typed("idclip"); assert_eq!(g.players[0].cheats, CF_NOCLIP);
    g.typed("idbeholdi"); assert!(g.players[0].powers[PW_INVISIBILITY] > 0);
    g.step(5); g.shot("invis");
    g.tap(KEY_PAUSE); assert!(g.paused); g.shot("pause"); g.tap(KEY_PAUSE); assert!(!g.paused);
    g.tap(KEY_F1 + 9); g.shot("quit"); g.tap(b'n'); assert!(!g.quit && !g.menuactive);
    g.tap(b'='); g.tap(b'='); g.step(2); assert_eq!(g.rend.viewheight, 200); g.shot("full");
    g.tap(b'-'); g.tap(b'-'); g.step(2); g.shot("restored");
    g.typed("idclev34"); g.step(2);
    assert_eq!((g.gameepisode, g.gamemap), (3, 4));
}
#[test]
fn intermission_secret_exit_and_next_map() {
    let Some(mut g) = game("freedoom1", "-skill 3 -warp 1 3") else { return };
    g.step(10);
    g.secret_exit_level();
    g.step(2);
    assert_eq!(g.gamestate, GameState::Intermission);
    g.step(120); g.shot("inter1");
    for _ in 0..2 { g.input.down[b' ' as usize] = true; g.step(1); g.input.clear(); g.step(1); }
    g.step(30); g.shot("inter2");
    g.step(200);
    assert_eq!((g.gamestate, g.gamemap), (GameState::Level, 9));
    assert!(g.players[0].didsecret);
    g.exit_level(); g.step(2);
    for _ in 0..4 { g.input.down[b' ' as usize] = true; g.step(1); g.input.clear(); g.step(1); }
    g.step(200);
    assert_eq!((g.gamestate, g.gamemap), (GameState::Level, 4));
}
#[test]
fn finales() {
    for (w, a, n) in [("freedoom1", "-warp 1 8", "e1"), ("freedoom1", "-warp 3 8", "e3"), ("freedoom2", "-warp 30", "m30"), ("freedoom2", "-warp 6", "m6")] {
        let Some(mut g) = game(w, a) else { return };
        g.step(5);
        g.exit_level();
        g.step(2);
        if w == "freedoom2" { for _ in 0..4 { g.input.down[b' ' as usize] = true; g.step(1); g.input.clear(); g.step(1); } g.step(20); }
        assert_eq!(g.gamestate, GameState::Finale, "{n}");
        g.step(700); g.shot(&format!("fin_{n}_text"));
        if n == "m6" { g.tap(b' '); g.input.down[b' ' as usize] = true; g.step(2); g.input.clear(); g.step(1); assert_eq!((g.gamestate, g.gamemap), (GameState::Level, 7)); continue; }
        if n == "m30" { g.input.down[b' ' as usize] = true; g.step(1); g.input.clear(); }
        g.step(2000); g.shot(&format!("fin_{n}_a"));
        g.step(700); g.tap(b'x'); g.step(20); g.shot(&format!("fin_{n}_b"));
    }
}
#[test]
fn attract_loop_plays_the_demos() {
    let Some(mut g) = game("freedoom1", "") else { return };
    g.snd.enabled = false;
    let mut seen = vec![];
    for _ in 0..20000 {
        if g.advancedemo { g.do_advance_demo(); }
        g.g_ticker(); g.gametic += 1;
        let s = (g.demosequence, g.gamestate == GameState::Level, g.gameepisode, g.gamemap);
        if seen.last() != Some(&s) { seen.push(s); }
    }
    assert!(seen.contains(&(1, true, 1, 6)) && seen.contains(&(3, true, 2, 4)) && seen.contains(&(5, true, 3, 9)), "{seen:?}");
}
#[test]
fn every_map_loads_and_runs() {
    for (w, maps) in [("freedoom1", (1..=4).flat_map(|e| (1..=9).map(move |m| (e, m))).collect::<Vec<_>>()), ("freedoom2", (1..=32).map(|m| (1, m)).collect())] {
        let Some(mut g) = game(w, "-skill 4 -warp 1 1") else { return };
        for (e, m) in maps {
            g.init_new(3, e, m);
            let a = m as u8;
            g.input.down[KEY_UP as usize] = true; g.input.down[if a & 1 == 0 { KEY_LEFT } else { KEY_RIGHT } as usize] = true; g.input.down[KEY_CTRL as usize] = true;
            g.step(70);
            assert_eq!(g.gamestate, GameState::Level);
        }
    }
}
#[test]
fn step_count_of_the_melt() {
    let (s, e, mut o) = (vec![1u8; 64000], vec![2u8; 64000], vec![0u8; 64000]);
    let mut y = vec![-3; 320];
    while !crate::ui::melt_step(&mut y, &s, &e, &mut o) {}
    assert!(o == e);
}
