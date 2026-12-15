//! Checks that the built-in recordings don't reach. Pictures go to the folder in DOOM_TEST_OUT.
use super::*;
use crate::fixed::*;
use crate::input::*;

fn iwad(n: i32) -> String {
    let d = std::env::var("DOOM_SPEC").unwrap_or("/home/doombuild14/spec".into());
    format!("{}/iwads/freedoom{}.wad", d, n)
}
fn game(n: i32) -> Game {
    let mut w = wad::Wad::default();
    assert!(w.add_file(&iwad(n)));
    let (e, m, v) = identify(&w, &iwad(n), &Args(vec![]));
    let tex = textures::Textures::load(&w, e);
    let dir = std::env::temp_dir().join(format!("doom-rs-test-{}-{:?}/", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&dir).unwrap();
    let p = Params { savedir: format!("{}/", dir.display()), ..Default::default() };
    let mut g = Game::create(w, tex, e, m, v, p, Default::default());
    let l = g.wad.find("DEHACKED").unwrap();
    g.apply_patch(l);
    g.snd.enabled = true;
    g
}
fn big(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new().stack_size(256 << 20).spawn(f).unwrap().join().unwrap();
}
fn step(g: &mut Game, c: Cmd) {
    g.run_tic(c);
    g.update_sounds();
    g.display();
}
fn idle(g: &mut Game, n: i32) {
    for _ in 0..n {
        step(g, Cmd::default());
    }
}
fn shot(g: &Game, name: &str) {
    if let Ok(d) = std::env::var("DOOM_TEST_OUT") {
        let mut v = b"P6\n320 200\n255\n".to_vec();
        v.extend(g.rgb());
        std::fs::write(format!("{}/{}.ppm", d, name), v).unwrap();
    }
}
fn press(g: &mut Game, k: u8) {
    g.responder(Event::Down(k));
    g.responder(Event::Up(k));
}

#[test]
fn versions_and_patch() {
    let g = game(1);
    assert_eq!((g.version, g.edition), (VULT, Edition::Retail));
    assert_eq!((g.states[47].tics, g.states[48].tics, g.states[185].frame), (4, 3, 5 | 0x8000));
    let g = game(2);
    assert_eq!((g.version, g.edition), (V19, Edition::Commercial));
}

#[test]
fn renderer_numbers() {
    let mut r = render::Renderer::default();
    r.set_view_size(9, 0);
    assert_eq!((r.scaledviewwidth, r.viewheight, r.viewwindowx, r.viewwindowy), (288, 144, 16, 12));
    r.check_numbers();
    assert_eq!(fdiv(160 << 16, tan_i(3072)), 10477766);
}

#[test]
fn intermission_doom1() {
    big(|| {
        let mut g = game(1);
        g.init_new(2, 1, 3);
        idle(&mut g, 40);
        g.players[0].killcount = 12;
        g.leveltime = 35 * 125;
        g.secretexit = false;
        g.pending = Pending::Completed;
        idle(&mut g, 1);
        assert!(g.phase == Phase::Intermission);
        for i in 0..12 {
            idle(&mut g, 40);
            if i % 3 == 0 {
                shot(&g, &format!("wi1-{:02}", i));
            }
        }
        let fire = Cmd { buttons: BT_USE, ..Default::default() };
        for i in 0..6 {
            step(&mut g, fire);
            idle(&mut g, 30);
            shot(&g, &format!("wi1-n{}", i));
        }
        idle(&mut g, 400);
        assert!(g.phase == Phase::Level);
        assert_eq!((g.episode, g.map), (1, 4));
        shot(&g, "wi1-next");
    });
}

#[test]
fn finale_doom1() {
    big(|| {
        for e in 1..=4 {
            let mut g = game(1);
            g.init_new(2, e, 8);
            idle(&mut g, 5);
            g.pending = Pending::Completed;
            let mut n = 0;
            while g.phase != Phase::Finale && n < 4000 {
                let b = if n % 20 == 0 { BT_USE } else { 0 };
                step(&mut g, Cmd { buttons: b, ..Default::default() });
                n += 1;
            }
            assert!(g.phase == Phase::Finale, "episode {}", e);
            idle(&mut g, 700);
            shot(&g, &format!("fin{}-text", e));
            idle(&mut g, 3300);
            shot(&g, &format!("fin{}-pic", e));
        }
    });
}

#[test]
fn finale_doom2() {
    big(|| {
        let mut g = game(2);
        g.init_new(2, 1, 6);
        idle(&mut g, 5);
        for (map, next) in [(6, 7), (30, 0)] {
            g.init_new(2, 1, map);
            idle(&mut g, 5);
            g.pending = Pending::Completed;
            let mut n = 0;
            while g.phase != Phase::Finale && n < 4000 {
                let b = if n % 20 == 0 { BT_USE } else { 0 };
                step(&mut g, Cmd { buttons: b, ..Default::default() });
                if n == 60 {
                    shot(&g, &format!("wi2-{}", map));
                }
                n += 1;
            }
            assert!(g.phase == Phase::Finale);
            idle(&mut g, 600);
            shot(&g, &format!("fin2-{}", map));
            for _ in 0..3 {
                step(&mut g, Cmd { buttons: BT_USE, ..Default::default() });
                idle(&mut g, 60);
            }
            if next != 0 {
                assert!(g.phase == Phase::Level && g.map == next);
            } else {
                shot(&g, "cast1");
                for i in 2..20 {
                    press(&mut g, b' ');
                    idle(&mut g, 100);
                    shot(&g, &format!("cast{}", i));
                }
            }
        }
    });
}

#[test]
fn save_and_load() {
    big(|| {
        for (n, e, m) in [(1, 1, 1), (1, 2, 4), (2, 1, 10), (2, 1, 23)] {
            let mut g = game(n);
            g.init_new(3, e, m);
            for i in 0..350 {
                let c = Cmd { forward: 50, turn: if i % 50 < 10 { 640 } else { 0 }, buttons: (i % 9 == 0) as u8, ..Default::default() };
                step(&mut g, c);
            }
            g.savedesc = "test".into();
            g.saveslot = 3;
            let before = g.state_sections();
            g.do_save_game();
            g.players[0].message = None;
            let file = std::fs::read(g.save_path(3)).unwrap();
            let mut h = game(n);
            h.saveslot = 3;
            std::fs::write(h.save_path(3), &file).unwrap();
            h.do_load_game();
            let after = h.state_sections();
            assert_eq!(before.s.len(), after.s.len());
            assert_eq!(before.l, after.l);
            assert_eq!(before.m.len(), after.m.len());
            // saving what was loaded gives the same file
            h.savedesc = "test".into();
            h.do_save_game();
            let again = std::fs::read(h.save_path(3)).unwrap();
            assert_eq!(file.len(), again.len());
            let d = file.iter().zip(&again).filter(|(a, b)| a != b).count();
            assert_eq!(d, 0, "E{}M{}: {} bytes differ", e, m, d);
            idle(&mut h, 200);
        }
    });
}

#[test]
fn all_maps_run() {
    big(|| {
        let maps: Vec<(i32, i32, i32)> =
            (1..=4).flat_map(|e| (1..=9).map(move |m| (1, e, m))).chain((1..=32).map(|m| (2, 1, m))).collect();
        for n in 1..=2 {
            let mut g = game(n);
            for &(_, e, m) in maps.iter().filter(|x| x.0 == n) {
                g.init_new(4, e, m);
                g.players[0].cheats = CF_GODMODE;
                for i in 0..350 {
                    let c = Cmd {
                        forward: 50,
                        turn: if i % 40 < 8 { 1280 } else { 0 },
                        buttons: (i % 7 == 0) as u8 | ((i % 5 == 0) as u8 * BT_USE),
                        ..Default::default()
                    };
                    if g.phase == Phase::Level {
                        step(&mut g, c);
                    }
                }
                shot(&g, &format!("map{}-{}-{}", n, e, m));
            }
        }
    });
}

#[test]
fn boss_brain_and_friends() {
    big(|| {
        let mut g = game(2);
        g.init_new(3, 1, 30);
        g.players[0].cheats = CF_GODMODE;
        for i in 0..35 * 60 {
            step(&mut g, Cmd { forward: 50, turn: (i % 30 < 5) as i16 * 1280, buttons: (i % 3 == 0) as u8, ..Default::default() });
        }
        shot(&g, "brain");
    });
}

#[test]
fn record_and_play() {
    big(|| {
        let mut g = game(2);
        let dir = g.params.savedir.clone();
        g.init_new(3, 1, 1);
        g.begin_recording(&format!("{}rec", dir), 0x20000);
        let mut want = Vec::new();
        for i in 0..1000 {
            let c = Cmd { forward: 50, turn: ((i % 60 < 15) as i16) << 9, buttons: (i % 11 < 2) as u8, ..Default::default() };
            g.run_tic(c);
            want.push(g.hash_line());
        }
        g.check_demo_status();
        let mut h = game(2);
        let f = format!("{}rec.lmp", dir);
        assert_eq!(std::fs::metadata(&f).unwrap().len(), 13 + 4000 + 1);
        assert!(h.wad.add_file(&f));
        h.demoname = "REC".into();
        h.singledemo = true;
        h.pending = Pending::PlayDemo;
        let mut got = Vec::new();
        while h.run_tic(Cmd::default()) {
            got.push(h.hash_line());
        }
        assert_eq!(want, got);
    });
}

#[test]
fn screens() {
    big(|| {
        let mut g = game(1);
        g.start_title();
        idle(&mut g, 3);
        shot(&g, "title");
        press(&mut g, KEY_ESCAPE);
        idle(&mut g, 2);
        shot(&g, "menu");
        press(&mut g, b'o');
        press(&mut g, KEY_ENTER);
        idle(&mut g, 2);
        shot(&g, "options");
        press(&mut g, KEY_BACKSPACE);
        press(&mut g, KEY_ESCAPE);
        press(&mut g, KEY_F1);
        idle(&mut g, 2);
        shot(&g, "help");
        press(&mut g, KEY_ESCAPE);
        g.defered_init_new(2, 1, 2);
        idle(&mut g, 40);
        for k in b"iddqdidkfaidbeholdi" {
            press(&mut g, *k);
        }
        idle(&mut g, 20);
        assert_eq!(g.players[0].cheats & CF_GODMODE, CF_GODMODE);
        assert!(g.players[0].cards.iter().all(|&c| c));
        shot(&g, "cheats");
        press(&mut g, KEY_TAB);
        for k in b"iddtiddt0g" {
            press(&mut g, *k);
        }
        idle(&mut g, 3);
        shot(&g, "automap");
        press(&mut g, KEY_TAB);
        idle(&mut g, 3);
        shot(&g, "back");
        for k in b"idclev31" {
            press(&mut g, *k);
        }
        idle(&mut g, 3);
        assert_eq!((g.episode, g.map), (3, 1));
    });
}
