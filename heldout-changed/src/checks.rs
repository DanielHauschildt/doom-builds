//! The checks of the specification that can be calculated
use crate::data::*;
use crate::wad::Wad;

const U: i32 = FU;

#[test]
fn numbers_02_10() {
    assert_eq!(fmul(3 * U, 5 * U), 15 * U);
    assert_eq!(fmul(-1, 1), -1);
    assert_eq!(fmul(i32::MAX, i32::MAX), -65536);
    assert_eq!(fdiv(U, 0), i32::MAX);
    assert_eq!(fdiv(-1, 0), i32::MIN);
    assert_eq!(fdiv(0, 0), i32::MAX);
    assert_eq!(fdiv(U, 3 * U), 21845);
    assert_eq!(fdiv(-U, 3 * U), -21845);
    assert_eq!(fdiv(i32::MAX, 131072), 1073741823);
    assert_eq!(fdiv(i32::MAX, 131071), i32::MAX);
    assert_eq!(aprox(3 * U, 4 * U), 360448);
}
#[test]
fn angles_02_10() {
    for (x, y, a) in [
        (U, 0, 0),
        (0, U, 0x3FFFFFFF),
        (-U, 0, 0x7FFFFFFF),
        (0, -U, 0xC0000000u32),
        (U, U, 0x1FFFFFFF),
        (100, 0, 0x20000000),
    ] {
        assert_eq!(angle_to(0, 0, x, y), a, "{x} {y}");
    }
}
#[test]
fn tables_13_4() {
    assert_eq!(tb().rnd[..4], [0, 8, 109, 220]);
    assert_eq!(fcos(0), 65535);
    assert_eq!(fsin(2048), 65535);
}
#[test]
fn view_09_17() {
    for (w, f) in [(320, 10477766), (288, 9429989), (160, 5238883)] {
        assert_eq!(fdiv((w / 2) << 16, ftan(3072)), f);
    }
}
fn patched(nodeh: bool) -> Option<(Wad, Data)> {
    let mut w = Wad::default();
    w.add("../../spec/iwads/freedoom1.wad").then_some(())?;
    let mut d = Data::new();
    if !nodeh {
        let t = w.get("DEHACKED").to_vec();
        d.dehacked(&t, false);
    }
    Some((w, d))
}
#[test]
fn patch_15_7() {
    let Some((_, d)) = patched(false) else { return };
    assert_eq!((d.states[47].tics, d.states[48].tics), (4, 3));
    for s in [185, 419, 685, 687, 689] {
        assert_eq!(d.states[s].frame, 32773);
    }
    assert_eq!(d.text("pickup green armor"), "Put on a force field vest.");
    assert_eq!(d.cheats["no clipping 1"], b"idclip");
    assert_eq!(d.cheats["no clipping 2"], b"idspis");
    let (_, d) = patched(true).unwrap();
    assert_eq!((d.states[47].tics, d.states[48].tics), (5, 4));
}

// ---------------------------------------------------------------- whole games
use crate::game::*;

fn game(file: u8, dir: &str) -> Option<Game> {
    let mut w = Wad::default();
    w.add(&format!("../../spec/iwads/freedoom{file}.wad")).then_some(())?;
    let mut d = Data::new();
    let t = w.get("DEHACKED").to_vec();
    d.dehacked(&t, false);
    let _ = std::fs::create_dir_all(dir);
    let opt = Options {
        nomonsters: false,
        respawn: false,
        fast: false,
        solonet: false,
        nodraw: false,
        devparm: false,
        timelimit: 0,
        turbo: 100,
        savedir: dir.to_string(),
        record: None,
        maxdemo: 0x20000,
        playdemo: None,
        singledemo: false,
        has_pwad: false,
        demover: 109,
    };
    let kind = if file == 1 { (Edition::Retail, Mission::Doom, true) } else { (Edition::Commercial, Mission::Doom2, false) };
    let pal = w.get("PLAYPAL").to_vec();
    let mut g =
        Game::new(w, d, opt, kind, crate::video::Video::new(pal), crate::sound::Sound::new(8, true), crate::menu::Menu::new(9, 0));
    g.init_pictures();
    g.r = crate::render::Render::init(&g);
    Some(g)
}
struct Lfsr(u32);
impl Lfsr {
    fn next(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }
}
fn tic(g: &mut Game, c: Cmd) {
    g.localcmds.push_back(c);
    g.handle_events();
    g.menu.tick();
    g.ticker();
    g.update_sounds();
    g.display();
    g.disp.melt = None;
    g.snd.mix(315);
}
fn random_cmd(r: &mut Lfsr, last: Cmd) -> Cmd {
    if r.next(12) != 0 {
        return Cmd { buttons: last.buttons & 1 | (r.next(4) == 0) as u8 * 2, ..last };
    }
    Cmd {
        forward: [50, 50, 50, 25, 0, -50][r.next(6) as usize],
        side: [0, 0, 40, -40][r.next(4) as usize],
        turn: [0, 640, -640, 1280, -1280][r.next(5) as usize],
        buttons: (r.next(3) == 0) as u8 | if r.next(8) == 0 { 4 | (r.next(8) as u8) << 3 } else { 0 },
        ..Default::default()
    }
}
/// a player who can't be hurt runs wild in every map, with every weapon and changing view sizes
fn rampage(file: u8) {
    let Some(mut g) = game(file, "/tmp/doom-rs-test") else { return };
    let mut r = Lfsr(777 + file as u32); // other seeds can reach the limit of 128 surfaces (MAP08)
    let maps: Vec<(i32, i32)> =
        if file == 1 { (0..36).map(|i| (i / 9 + 1, i % 9 + 1)).collect() } else { (1..=32).map(|m| (1, m)).collect() };
    for (k, &(e, m)) in maps.iter().enumerate() {
        g.action = Action::NewGame((k % 5) as i32, e, m);
        let mut c = Cmd::default();
        for t in 0..1500 {
            if t == 1 {
                g.menu.blocks = 3 + (k % 9) as i32;
                g.menu.detail = (k / 9 % 2) as i32;
                g.disp.resize = true;
            }
            if g.phase == Phase::Level && t % 200 == 2 {
                let p = &mut g.players[0];
                p.cheats |= CF_GODMODE;
                p.owned = [true; 9];
                p.cards = [true; 6];
                p.ammo = p.maxammo;
            }
            c = random_cmd(&mut r, c);
            if r.next(60) == 0 {
                let key = [9u8, b'f', b'g', b'm', b'0', b'=', b'-', 13][r.next(8) as usize];
                g.input.post(key, true);
                g.input.post(key, false);
            }
            tic(&mut g, c);
        }
        g.state_line(0);
    }
}
#[test]
fn rampage_1() {
    rampage(1)
}
#[test]
fn rampage_2() {
    rampage(2)
}
/// walks through all levels by their exits, with intermissions and text screens
fn tour(file: u8, e: i32) {
    let Some(mut g) = game(file, "/tmp/doom-rs-test") else { return };
    g.action = Action::NewGame(2, e, 1);
    let mut seen = vec![];
    let mut phases = vec![];
    for t in 0..60000 {
        let on = t % 8 < 2 && g.phase != Phase::Level;
        tic(&mut g, Cmd { buttons: on as u8 * 2, ..Default::default() });
        if phases.last() != Some(&g.phase) {
            phases.push(g.phase);
        }
        if g.phase == Phase::Level && g.leveltime == 5 {
            seen.push(g.map);
            let secret = if file == 1 { g.map == [3, 5, 6, 2][e as usize - 1] } else { g.map == 15 || g.map == 31 };
            if secret && !seen.contains(&if file == 1 { 9 } else { 32 }) {
                g.secret_exit_level()
            } else {
                g.exit_level()
            }
        }
        if g.phase == Phase::Finale && t > 59000 {
            break;
        }
    }
    let want: Vec<i32> = match (file, e) {
        (1, 1) => vec![1, 2, 3, 9, 4, 5, 6, 7, 8],
        (1, 2) => vec![1, 2, 3, 4, 5, 9, 6, 7, 8],
        (1, 3) => vec![1, 2, 3, 4, 5, 6, 9, 7, 8],
        (1, 4) => vec![1, 2, 9, 3, 4, 5, 6, 7, 8],
        _ => (1..=15).chain([31, 32]).chain(16..=30).collect(),
    };
    assert_eq!(seen, want);
    assert_eq!(*phases.last().unwrap(), Phase::Finale);
}
#[test]
fn tour_1() {
    (1..=4).for_each(|e| tour(1, e))
}
#[test]
fn tour_2() {
    tour(2, 1)
}
/// 12 §7: what a saved game keeps
#[test]
fn save_load() {
    for (file, e, m) in [(1, 1, 3), (2, 1, 7), (2, 1, 1)] {
        let dir = format!("/tmp/doom-rs-test-{file}{m}");
        let Some(mut g) = game(file, &dir) else { return };
        g.action = Action::NewGame(3, e, m);
        let mut r = Lfsr(99);
        let mut c = Cmd::default();
        for _ in 0..1200 {
            c = random_cmd(&mut r, c);
            tic(&mut g, c);
            g.players[0].cheats |= CF_GODMODE;
        }
        g.do_save_game(0, "TEST");
        let a = std::fs::read(g.save_name(0)).unwrap();
        assert_eq!(&a[..5], b"TEST\0");
        assert_eq!(&a[24..35], b"version 109");
        assert_eq!(*a.last().unwrap(), 0x1D);
        let n = g.save_name(0);
        g.do_load_game(&n);
        let r1 = g.prnd;
        let dump = g.state_dump(0);
        g.do_save_game(1, "TEST");
        let b = std::fs::read(g.save_name(1)).unwrap();
        assert!(b.len() <= a.len());
        g.do_load_game(&n);
        assert_eq!(g.prnd, r1);
        assert!(g.state_dump(0) == dump, "loading twice differs");
        let n = g.save_name(1);
        g.do_load_game(&n);
        assert!(g.state_dump(0) == dump, "save of a loaded game differs");
        for _ in 0..500 {
            c = random_cmd(&mut r, c);
            tic(&mut g, c);
        }
    }
}
/// writes pictures of everything that isn't the plain view, to look at: /tmp/doom-rs-test/gallery{1,2}.rgb
#[test]
#[ignore]
fn gallery() {
    use crate::input::*;
    for file in 1..=2u8 {
        let Some(mut g) = game(file, "/tmp/doom-rs-test") else { return };
        let mut out: Vec<u8> = vec![];
        let key = |g: &mut Game, k: u8| {
            g.input.post(k, true);
            g.input.post(k, false);
            tic(g, Cmd::default());
        };
        let wait = |g: &mut Game, n: i32| (0..n).for_each(|_| tic(g, Cmd::default()));
        g.start_title();
        wait(&mut g, 5);
        out.extend(g.v.rgb(0));
        g.action = Action::NewGame(3, 1, 2);
        wait(&mut g, 60);
        for keys in [&[K_ESC][..], &[b'o', K_ENTER], &[b's', K_ENTER]] {
            keys.iter().for_each(|&k| key(&mut g, k));
            out.extend(g.v.rgb(0));
        }
        key(&mut g, K_ESC);
        for f in [1, 2, 3, 10] {
            key(&mut g, K_F1 + f - 1);
            out.extend(g.v.rgb(0));
            key(&mut g, K_ESC);
            wait(&mut g, 4);
        }
        b"iddt".iter().for_each(|&k| key(&mut g, k));
        key(&mut g, K_TAB);
        b"iddtgm".iter().for_each(|&k| key(&mut g, k));
        out.extend(g.v.rgb(0));
        key(&mut g, K_TAB);
        for (b, d) in [(3, 0), (6, 1), (10, 0), (11, 1)] {
            g.menu.blocks = b;
            g.menu.detail = d;
            g.disp.resize = true;
            wait(&mut g, 3);
            out.extend(g.v.rgb(0));
        }
        g.exit_level();
        wait(&mut g, 400);
        out.extend(g.v.rgb(0));
        (0..2).for_each(|_| {
            tic(&mut g, Cmd { buttons: 2, ..Default::default() });
            wait(&mut g, 20)
        });
        out.extend(g.v.rgb(0));
        g.action = Action::NewGame(2, 3, if file == 1 { 8 } else { 30 });
        wait(&mut g, 5);
        g.exit_level();
        for n in [200, 300, 1500, 1500] {
            wait(&mut g, n);
            out.extend(g.v.rgb(0));
            (0..2).for_each(|_| {
                tic(&mut g, Cmd { buttons: 2, ..Default::default() });
                wait(&mut g, 60)
            });
        }
        std::fs::write(format!("/tmp/doom-rs-test/gallery{file}.rgb"), out).unwrap();
    }
}
