//! Whole-engine tests. They need the IWADs (DOOM_IWADS, default the spec's copy) and are skipped without.
use crate::game::*;
use crate::input::*;
use crate::startup::test_game;

fn game(iwad: &str, extra: &[&str]) -> Option<Box<Game>> {
    let dir = std::env::var("DOOM_IWADS").unwrap_or("/home/doombuild7/spec/iwads".into());
    let p = format!("{dir}/{iwad}");
    if !std::path::Path::new(&p).is_file() {
        eprintln!("skipped: no {p}");
        return None;
    }
    let mut v = vec!["doom-rs".to_string(), "-iwad".to_string(), p];
    v.extend(extra.iter().map(|s| s.to_string()));
    Some(test_game(v))
}

fn step(g: &mut Game) -> bool {
    g.localcmd = g.build_ticcmd();
    g.run_tic();
    g.s_update();
    let wiped = g.display().is_some();
    let mut pcm = Vec::new();
    g.s_mix(315, &mut pcm);
    wiped
}

fn press(g: &mut Game, key: u8) {
    g.post_event(Event::Key { down: true, key });
    step(g);
    g.post_event(Event::Key { down: false, key });
    step(g);
}

/// Writes the screen as PPM when DOOM_SHOTS names a directory.
fn shot(g: &Game, name: &str) {
    if let Ok(d) = std::env::var("DOOM_SHOTS") {
        let pal = g.vid.rgb_palette(&g.gfx.playpal);
        let mut o = b"P6 320 200 255\n".to_vec();
        o.extend(g.vid.screens[0].iter().flat_map(|&p| pal[p as usize * 3..][..3].to_vec()));
        std::fs::write(format!("{d}/{name}.ppm"), o).unwrap();
    }
}

#[test]
fn savegame_round_trip() {
    for (iwad, demo, tics) in
        [("freedoom1.wad", "DEMO2", 3000), ("freedoom2.wad", "DEMO4", 4000), ("freedoom2.wad", "DEMO2", 2000)]
    {
        let Some(mut g) = game(iwad, &[]) else { return };
        g.singledemo = true;
        g.defered_play_demo(demo);
        for _ in 0..tics {
            g.run_tic();
        }
        g.demoplayback = false;
        g.savedescription = "ROUND TRIP".into();
        // loading takes these two from the sector, as the original does; everything else must survive
        for m in 0..g.mo.len() {
            if !g.mo[m].removed && g.mo[m].subsector != NIL {
                let s = &g.lv.sectors[g.lv.subs[g.mo[m].subsector].sector];
                (g.mo[m].floorz, g.mo[m].ceilingz) = (s.floorheight, s.ceilingheight);
            }
        }
        let a = g.save_bytes();
        g.load_bytes(a.clone());
        g.savedescription = "ROUND TRIP".into();
        let b = g.save_bytes();
        assert_eq!(a.len(), b.len());
        let diff: Vec<_> = (0..a.len()).filter(|&i| a[i] != b[i]).take(20).collect();
        assert!(diff.is_empty(), "{iwad} {demo}: differs at {diff:?}");
        for _ in 0..700 {
            step(&mut g);
        }
        assert_eq!(g.gamestate, Gs::Level);
        shot(&g, &format!("load-{demo}"));
    }
}

#[test]
fn intermission_and_finale() {
    for (iwad, ep, map) in [
        ("freedoom1.wad", 1, 1),
        ("freedoom1.wad", 1, 8),
        ("freedoom1.wad", 2, 8),
        ("freedoom1.wad", 3, 8),
        ("freedoom1.wad", 4, 8),
        ("freedoom2.wad", 1, 6),
        ("freedoom2.wad", 1, 31),
        ("freedoom2.wad", 1, 30),
    ] {
        let Some(mut g) = game(iwad, &[]) else { return };
        let name = format!("{}-{ep}-{map}", &iwad[..9]);
        g.init_new(2, ep, map);
        for _ in 0..60 {
            step(&mut g);
        }
        if map == 31 {
            g.secret_exit_level(); // only the secret exits of 15 and 31 show a text
        } else {
            g.exit_level();
        }
        let mut seen = vec![];
        let mut n = 0;
        while !(g.gamestate == Gs::Level && !seen.is_empty()) && n < 9000 {
            // press fire now and then, which is what moves the screens on
            g.input.keydown[KEY_RCTRL as usize] = n % 700 > 690;
            step(&mut g);
            if g.gamestate != Gs::Level && seen.last() != Some(&g.gamestate) {
                seen.push(g.gamestate);
            }
            if n % 600 == 300 {
                shot(&g, &format!("inter-{name}-{n:04}"));
            }
            n += 1;
        }
        println!("{name}: {seen:?} {n} tics, now map {}", g.gamemap);
        let last = map == 8 || (iwad == "freedoom2.wad" && map == 30);
        assert_eq!(g.gamestate == Gs::Finale, last, "{name}");
        assert_eq!(seen.contains(&Gs::Finale), last || map == 6 || map == 31, "{name}");
    }
}

#[test]
fn menus_and_automap() {
    for iwad in ["freedoom1.wad", "freedoom2.wad"] {
        let Some(mut g) = game(iwad, &[]) else { return };
        let n = &iwad[..9];
        g.start_title();
        for _ in 0..3 {
            step(&mut g);
        }
        shot(&g, &format!("menu-{n}-title"));
        press(&mut g, KEY_ESCAPE);
        assert!(g.menu.active);
        shot(&g, &format!("menu-{n}-main"));
        press(&mut g, KEY_ENTER);
        shot(&g, &format!("menu-{n}-new"));
        press(&mut g, KEY_ENTER);
        if iwad == "freedoom1.wad" {
            shot(&g, &format!("menu-{n}-skill"));
            press(&mut g, KEY_ENTER);
        }
        step(&mut g);
        assert!(!g.menu.active);
        assert_eq!((g.gamestate, g.gameskill, g.gameepisode, g.gamemap), (Gs::Level, 2, 1, 1));
        assert!(g.usergame);
        let x = g.mo[g.players[0].mo].x;
        let y = g.mo[g.players[0].mo].y;
        g.post_event(Event::Key { down: true, key: KEY_UPARROW });
        for _ in 0..30 {
            step(&mut g);
        }
        g.post_event(Event::Key { down: false, key: KEY_UPARROW });
        assert_ne!((x, y), (g.mo[g.players[0].mo].x, g.mo[g.players[0].mo].y));
        for (i, k) in (KEY_F1..KEY_F1 + 10).chain([KEY_F11]).enumerate() {
            press(&mut g, k);
            shot(&g, &format!("menu-{n}-f{:02}", i + 1));
            press(&mut g, b'n');
            for _ in 0..3 {
                if g.menu.active {
                    press(&mut g, KEY_ESCAPE);
                }
            }
            assert!(!g.menu.active && !g.quit, "F{}", i + 1);
        }
        press(&mut g, KEY_ESCAPE);
        press(&mut g, b'o');
        press(&mut g, KEY_ENTER);
        shot(&g, &format!("menu-{n}-options"));
        press(&mut g, KEY_ESCAPE);
        for _ in 0..4 {
            press(&mut g, b'=');
        }
        press(&mut g, KEY_TAB);
        assert!(g.am.active);
        for c in b"iddtiddt" {
            press(&mut g, *c);
        }
        press(&mut g, b'm');
        press(&mut g, b'g');
        for _ in 0..40 {
            step(&mut g);
        }
        shot(&g, &format!("map-{n}"));
        press(&mut g, b'0');
        shot(&g, &format!("map-{n}-big"));
        press(&mut g, KEY_TAB);
        assert!(!g.am.active);
        step(&mut g);
        shot(&g, &format!("map-{n}-left"));
    }
}

#[test]
fn recorded_demo_replays() {
    let Some(mut g) = game("freedoom2.wad", &[]) else { return };
    let dir = std::env::temp_dir().join(format!("doom-rec-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("rectest");
    g.record_demo(file.to_str().unwrap());
    g.init_new(3, 1, 2);
    g.begin_recording();
    let sig = |g: &Game| {
        let m = &g.mo[g.players[0].mo];
        (m.x, m.y, m.angle, m.health, g.prnd, g.leveltime)
    };
    let mut want = vec![];
    let keys = [KEY_UPARROW, KEY_LEFTARROW, KEY_RCTRL, KEY_RIGHTARROW, b' ', KEY_RSHIFT, b','];
    for t in 0..1500usize {
        let k = keys[(t / 9) * 5 % 7];
        g.post_event(Event::Key { down: t % 9 < 7, key: k });
        step(&mut g);
        want.push(sig(&g));
    }
    g.check_demo_status();
    let data = std::fs::read(file.with_extension("lmp")).unwrap();
    assert_eq!(data.len(), 13 + 1500 * 4 + 1);
    let Some(mut g) = game("freedoom2.wad", &["-file", file.with_extension("lmp").to_str().unwrap()]) else {
        return;
    };
    g.singledemo = true;
    g.defered_play_demo("RECTEST");
    for (t, w) in want.iter().enumerate() {
        g.run_tic();
        assert_eq!(*w, sig(&g), "tic {t}");
    }
    std::fs::remove_dir_all(dir).unwrap();
}
