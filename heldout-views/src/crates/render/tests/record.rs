//! Plays with made-up input in every view, records it, and checks that the recording gives the same game.
use doom_core::game::{Event, Storage};
use doom_core::settings::*;
use doom_core::wad::Wad;
use doom_core::*;
use doom_render::Display;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Default)]
struct Memory(Rc<RefCell<HashMap<String, Vec<u8>>>>);
impl Storage for Memory {
    fn read(&mut self, name: &str) -> Option<Vec<u8>> { self.0.borrow().get(name).cloned() }
    fn write(&mut self, name: &str, data: &[u8]) { self.0.borrow_mut().insert(name.into(), data.to_vec()); }
}
/// The game file, or nothing where it isn't there.
fn game(opt: Options, store: &Memory, extra: Option<Vec<u8>>) -> Option<Game> { named("freedoom1.wad", opt, store, extra) }
fn named(name: &str, opt: Options, store: &Memory, extra: Option<Vec<u8>>) -> Option<Game> {
    let dir = std::env::var("DOOM_IWADS").unwrap_or("/home/doombuild16/spec/iwads".into());
    let data = std::fs::read(format!("{dir}/{name}")).ok()?;
    let mut wad = Wad::default();
    wad.add("iwad.wad", data);
    let mut g = Game::new(name, wad, opt, Settings::default(), Box::new(store.clone()));
    if let Some(d) = extra {
        g.wad.add("test.lmp", d);
    }
    g.load_resources();
    Some(g)
}
fn options(dup: i32) -> Options { Options { turbo: 100, dup, ..Default::default() } }

/// Some seconds of wild playing. Returns the state lines.
fn play(g: &mut Game, tics: i32, dup: i32) -> Vec<String> {
    let mut d = Display::new(g);
    let mut out = vec![];
    let mut seed = 12345u32;
    let mut rnd = |n: u32| {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        (seed >> 16) % n
    };
    let keys = [KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, 'w' as i32, 'd' as i32, KEY_SHIFT, KEY_ALT, KEY_CTRL, ' ' as i32];
    for n in 0..tics / dup {
        if n % 5 == 0 {
            let k = keys[rnd(keys.len() as u32) as usize];
            g.event(if rnd(5) < 3 { Event::Down(k) } else { Event::Up(k) });
        }
        if n / 100 % 2 == 0 {
            g.event(Event::Mouse { buttons: (rnd(3) == 0) as u32, dx: rnd(80) as i32 - 40, dy: rnd(60) as i32 - 30 });
        }
        g.build_cmd();
        // up to three commands wait for some time
        if n % 90 > 70 && g.input.cmds.len() < 3 * dup as usize {
            continue;
        }
        while !g.input.cmds.is_empty() {
            let t = g.gametic;
            assert!(g.tic());
            d.after_tic(g);
            if g.phase == Phase::Level {
                out.push(g.hash_line(t));
            }
        }
        g.sound_update();
        d.draw(g);
        d.skip_melt();
    }
    out
}
#[test]
fn recordings_repeat_the_game() {
    for (view, dup) in [(0, 1), (1, 1), (2, 1), (3, 1), (2, 2)] {
        let store = Memory::default();
        let Some(mut g) = game(options(dup), &store, None) else { return };
        g.view = view;
        g.init_new(2, 1, 1);
        g.begin_recording("rec", 1 << 20);
        let a = play(&mut g, 1500, dup);
        g.finish_recording();
        let rec = store.0.borrow().iter().find(|f| f.0.starts_with("rec")).expect("no recording").1.clone();
        let mut g = game(options(1), &store, Some(rec)).unwrap();
        g.demo.name = "TEST".into();
        g.demo.single = true;
        g.pending = Pending::PlayDemo;
        let mut b = vec![];
        for _ in 0..a.len() {
            let t = g.gametic;
            g.build_cmd();
            if !g.tic() {
                break;
            }
            b.push(g.hash_line(t));
        }
        // the number of the tic differs: playing back starts one change later
        let cut = |v: &[String]| v.iter().map(|l| l.split_once(' ').map_or(String::new(), |p| p.1.to_string())).collect::<Vec<_>>();
        let (a, b) = (cut(&a), cut(&b));
        let same = a.iter().zip(&b).position(|(x, y)| x != y);
        assert!(same.is_none() && b.len() + 3 >= a.len(), "view {view}, dup {dup}: {same:?}, {} and {} tics\n{:?}\n{:?}", a.len(), b.len(), same.map(|i| &a[i]), same.map(|i| &b[i]));
    }
}
#[test]
fn a_loaded_game_is_the_saved_one() {
    let store = Memory::default();
    let Some(mut g) = game(options(1), &store, None) else { return };
    g.init_new(3, 1, 2);
    play(&mut g, 900, 1);
    g.save_slot = 0;
    g.save_desc = "one".into();
    g.pending = Pending::Save;
    g.input.cmds.clear();
    g.build_cmd();
    let things = |g: &Game| {
        let mut v: Vec<_> = g.obj.v.iter().filter(|o| !o.removed).map(|o| (o.x, o.y, o.z, o.angle, o.typ, o.state, o.health, o.flags)).collect();
        v.sort();
        (v, g.sectors.iter().map(|s| (s.floor, s.ceil, s.light)).collect::<Vec<_>>(), g.players[0].health, g.players[0].ammo)
    };
    g.tic();
    let first = store.0.borrow().get("doomsav0.dsg").cloned().expect("nothing saved");
    let mut h = game(options(1), &store, None).unwrap();
    h.pending = Pending::Load(0);
    h.save_desc = "one".into();
    h.save_slot = 0;
    h.build_cmd();
    h.tic();
    // both have now run the same tic, but with other random numbers; the health of things says enough
    let (a, b) = (things(&g), things(&h));
    assert_eq!(a.0.len(), b.0.len());
    assert_eq!((a.2, a.3), (b.2, b.3));
    let same = a.0.iter().filter(|o| b.0.contains(o)).count();
    assert!(same * 10 > a.0.len() * 9, "{same} of {}", a.0.len());
    assert!(first.len() > 1000);
}
/// Writes pictures of the pages between and after levels to the folder in DOOM_PAGES, to be looked at.
#[test]
fn pages() {
    let store = Memory::default();
    let Some(mut g) = game(options(1), &store, None) else { return };
    let out = std::env::var("DOOM_PAGES").ok();
    let mut d = Display::new(&g);
    let mut run = |g: &mut Game, name: &str, tics: i32, press: bool| {
        for n in 0..tics {
            if press && n % 20 == 10 {
                g.event(Event::Down(' ' as i32));
            }
            if press && n % 20 == 15 {
                g.event(Event::Up(' ' as i32));
            }
            g.build_cmd();
            g.tic();
            d.after_tic(g);
            g.sound_update();
            if d.draw(g) {
                for _ in 0..3 {
                    d.melt_step(g, 5);
                }
                d.skip_melt();
            }
        }
        if let Some(o) = &out {
            let mut b = d.scr.px.clone();
            b.extend(d.palette(g, 0));
            std::fs::write(format!("{o}/{name}.raw"), b).unwrap();
        }
    };
    g.init_new(2, 1, 1);
    run(&mut g, "level", 60, false);
    g.pending = Pending::Completed;
    run(&mut g, "wi1", 2, false);
    run(&mut g, "wi2", 300, false);
    run(&mut g, "wi3", 60, true);
    g.phase = Phase::Level;
    g.init_new(2, 3, 8);
    run(&mut g, "e3", 10, false);
    g.pending = Pending::Victory;
    run(&mut g, "fin1", 400, false);
    run(&mut g, "fin2", 3000, true);
    g.view = 2;
    g.init_new(2, 2, 1);
    run(&mut g, "iso", 60, false);
    g.pending = Pending::Completed;
    run(&mut g, "wi4", 250, false);
    let mut g = named("freedoom2.wad", options(1), &store, None).unwrap();
    g.init_new(2, 1, 30);
    run(&mut g, "m30", 40, false);
    g.pending = Pending::Completed;
    run(&mut g, "wi5", 100, true);
    run(&mut g, "text", 500, false);
    run(&mut g, "cast1", 60, true);
    run(&mut g, "cast2", 400, true);
}
#[test]
fn the_mouse_holds_a_monster() {
    let store = Memory::default();
    for view in [2, 3] {
        let Some(mut g) = named("freedoom2.wad", options(1), &store, None) else { return };
        g.view = view;
        g.init_new(2, 1, 1);
        let mut d = Display::new(&g);
        let mut tic = |g: &mut Game, draws: &mut Vec<u32>| {
            g.build_cmd();
            g.tic();
            d.after_tic(g);
            d.draw(g);
            d.skip_melt();
            draws.push(g.obj[g.players[0].mo].angle);
        };
        let mut a = vec![];
        g.players[0].cheats |= CF_GOD;
        tic(&mut g, &mut a);
        tic(&mut g, &mut a);
        let me = g.obj[g.players[0].mo];
        let a0 = me.angle as f64 / 4294967296.0 * std::f64::consts::TAU;
        g.spawn(me.x + (120.0 * 65536.0 * a0.cos()) as i32, me.y + (120.0 * 65536.0 * a0.sin()) as i32, me.floorz, doom_core::tables::MT_ZOMBIEMAN);
        // look for it with the pointer, row by row
        let mut found = None;
        'all: for y in 0..33 {
            for x in 0..64 {
                let (px, py) = g.input.pointer;
                g.event(Event::Mouse { buttons: 0, dx: x * 10 - px, dy: py - y * 10 });
                tic(&mut g, &mut a);
                if let doom_core::game::Aim::Object(o) = g.input.aim {
                    found = Some(o);
                    break 'all;
                }
            }
        }
        let Some(o) = found else { panic!("no monster in view {view}") };
        g.event(Event::Down('d' as i32));
        for n in 0..25 {
            tic(&mut g, &mut a);
            let doom_core::game::Aim::Object(now) = g.input.aim else { break };
            if n > 2 && now == o {
                let (m, t) = (g.obj[g.players[0].mo], g.obj[o]);
                let off = (doom_core::math::point_to_angle(m.x, m.y, t.x, t.y).wrapping_sub(m.angle) as i32) as f64 / 11930464.7;
                assert!(off.abs() < 6.0, "view {view}, {n}: {off} degrees off");
            }
        }
    }
}
