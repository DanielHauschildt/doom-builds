//! Pictures of chosen moments: `cargo test --release shots -- --ignored`, PNGs in /tmp/kart_shots.
use crate::doom::{Doom, Event};
use crate::game::kart::tests::{roomy_square, square_dir};
use crate::game::kart::{Power, UNIT};
use crate::game::*;
use std::rc::Rc;
use crate::tables::Fixed;

const DIR: &str = "/tmp/kart_shots";

fn new_doom(wadname: &str, rivals: i32) -> Doom {
    let path = format!("{}/spec/iwads/{}", std::env::var("HOME").unwrap(), wadname);
    let wad = Rc::new(crate::wad::Wad::load(&path).unwrap());
    let assets = Rc::new(crate::assets::Assets::load(&wad, &crate::info::SPRNAMES.to_vec()));
    let mode = if wad.find("MAP01").is_some() { GameMode::Commercial } else { GameMode::Retail };
    let mut g = Game::new(wad.clone(), assets, mode);
    let text = wad.get("DEHACKED").map(|d| String::from_utf8_lossy(d).to_string()).unwrap_or_default();
    crate::dehacked::apply(&mut g, &text);
    let mut d = Doom::new(g);
    d.rival_opt = rivals;
    d
}

struct Shooter {
    display: crate::hud::Display,
    fb: Vec<u8>,
}
impl Shooter {
    fn new() -> Self {
        let _ = std::fs::create_dir_all(DIR);
        Shooter { display: Default::default(), fb: vec![0; 640 * 400] }
    }
    fn tic(&mut self, d: &mut Doom, ev: &[Event]) {
        while self.display.melting() {
            self.display.draw(d, &mut self.fb);
        }
        d.run_tic(ev);
        d.out_sounds.clear();
        self.display.draw(d, &mut self.fb);
    }
    fn shot(&mut self, d: &mut Doom, name: &str) {
        let pal = self.display.draw(d, &mut self.fb);
        let p = &d.g.assets.playpal[pal.min(d.g.assets.playpal.len() - 1)];
        crate::png::write_indexed(&format!("{}/{}.png", DIR, name), 640, 400, &self.fb, p);
    }
}

fn put(g: &mut Game, r: usize, x: Fixed, y: Fixed, angle: u32, f: Fixed) {
    let id = g.kart.racers[r].mo;
    g.place_racer(id, x, y);
    let m = g.mo_mut(id);
    m.z = m.floorz;
    m.angle = angle;
    g.set_fg(id, f, 0);
}

#[test]
#[ignore]
fn shots() {
    use crate::doom::keys::*;
    // drift sparks, shield, spin, seeker
    let mut d = new_doom("freedoom2.wad", 3);
    let mut s = Shooter::new();
    d.init_new(2, 1, 1);
    s.tic(&mut d, &[]);
    while d.g.leveltime < 106 {
        s.tic(&mut d, &[]);
    }
    let sq = roomy_square(&d.g);
    let (x, y) = d.g.kart.course.center_fixed(sq);
    let a = square_dir(&d.g, sq);
    put(&mut d.g, 0, x, y, a, 15 * UNIT);
    s.tic(&mut d, &[Event::KeyDown(UPARROW), Event::KeyDown(LEFTARROW), Event::KeyDown(b' ' as i32)]);
    for k in 0..90 {
        let id = d.g.kart.racers[0].mo;
        let (an, f) = (d.g.mo(id).angle, d.g.racer_f(id).max(12 * UNIT));
        put(&mut d.g, 0, x, y, an, f);
        s.tic(&mut d, &[]);
        if k == 40 || k == 41 || k == 84 || k == 85 {
            s.shot(&mut d, &format!("drift_{}", k));
            eprintln!("drift shot {} lt {} drift {} charge {}", k, d.g.leveltime, d.g.kart.racers[0].drift, d.g.kart.racers[0].charge);
        }
    }
    s.tic(&mut d, &[Event::KeyUp(LEFTARROW), Event::KeyUp(b' ' as i32)]);
    s.shot(&mut d, "drift_burst");
    // a shielded rival in front, the player shielded too
    let (rx, ry) = (x + (64.0 * (a as f64 / 4294967296.0 * std::f64::consts::TAU).cos()) as i32 * UNIT, y + (64.0 * (a as f64 / 4294967296.0 * std::f64::consts::TAU).sin()) as i32 * UNIT);
    put(&mut d.g, 0, x, y, a, 0);
    put(&mut d.g, 1, rx, ry, a, 0);
    d.g.kart.racers[1].shield = 100;
    d.g.kart.racers[0].shield = 100;
    s.tic(&mut d, &[Event::KeyUp(UPARROW)]);
    s.shot(&mut d, "shield");
    d.g.kart.racers[1].shield = 0;
    d.g.kart.racers[0].shield = 0;
    // seeker at the rival
    put(&mut d.g, 0, x, y, a, 0);
    put(&mut d.g, 1, rx + (rx - x) * 2, ry + (ry - y) * 2, a, 0);
    d.g.kart.racers[0].held = Some(Power::Seeker);
    d.g.kart.racers[0].roll = 0;
    d.g.kart.positions = vec![1, 0, 2, 3];
    d.g.kart.racers[0].position = 2;
    s.tic(&mut d, &[Event::KeyDown(RCTRL)]);
    for k in 0..14 {
        s.shot(&mut d, &format!("seeker_{:02}", k));
        s.tic(&mut d, &[Event::KeyUp(RCTRL)]);
    }
    // spinning player
    d.g.damage_mobj(d.g.kart.racers[0].mo, None, None, 10);
    for k in 0..4 {
        s.tic(&mut d, &[]);
        s.shot(&mut d, &format!("spin_{}", k));
    }
    // wrong way
    for _ in 0..90 {
        put(&mut d.g, 0, x, y, a.wrapping_add(0x8000_0000), 5 * UNIT);
        s.tic(&mut d, &[Event::KeyDown(UPARROW)]);
    }
    while d.g.leveltime % 16 >= 10 {
        put(&mut d.g, 0, x, y, a.wrapping_add(0x8000_0000), 5 * UNIT);
        s.tic(&mut d, &[]);
    }
    s.shot(&mut d, "wrongway");
    // all rivals finish first: the player is last, then finishes
    let goal = (0..d.g.kart.course.goal.len()).find(|&i| d.g.kart.course.goal[i]).unwrap();
    let (gx, gy) = d.g.kart.course.center_fixed(goal);
    for r in [1, 2, 3, 0] {
        for _ in 0..d.g.kart.laps {
            put(&mut d.g, r, gx, gy, 0, 0);
            s.tic(&mut d, &[]);
        }
    }
    for k in 0..60 {
        s.tic(&mut d, &[Event::KeyUp(UPARROW)]);
        if k == 30 {
            s.shot(&mut d, "finish");
        }
    }
    for _ in 0..200 {
        s.tic(&mut d, &[]);
    }
    s.shot(&mut d, "results_tryagain");
    s.tic(&mut d, &[Event::KeyDown(ESCAPE)]);
    s.tic(&mut d, &[Event::KeyUp(ESCAPE)]);
    s.shot(&mut d, "menu_over_results");
}

#[test]
#[ignore]
fn shots_cast() {
    use crate::doom::keys::*;
    let mut d = new_doom("freedoom2.wad", 0);
    let mut s = Shooter::new();
    d.init_new(2, 1, 30);
    s.tic(&mut d, &[]);
    while d.g.leveltime < 106 {
        s.tic(&mut d, &[]);
    }
    let goal = (0..d.g.kart.course.goal.len()).find(|&i| d.g.kart.course.goal[i]).unwrap();
    let (gx, gy) = d.g.kart.course.center_fixed(goal);
    for _ in 0..d.g.kart.laps {
        put(&mut d.g, 0, gx, gy, 0, 0);
        s.tic(&mut d, &[]);
    }
    let mut n = 0;
    while d.gamestate != crate::doom::GameState::Intermission {
        s.tic(&mut d, &[]);
        n += 1;
        assert!(n < 400);
    }
    for _ in 0..40 {
        s.tic(&mut d, &[]);
    }
    s.shot(&mut d, "cast_results");
    s.tic(&mut d, &[Event::KeyDown(b' ' as i32)]);
    s.tic(&mut d, &[Event::KeyUp(b' ' as i32)]);
    for k in 0..3000 {
        s.tic(&mut d, &[]);
        if k == 200 {
            s.shot(&mut d, "cast_text");
        }
        if d.gamestate == crate::doom::GameState::Finale && k % 50 == 0 && k > 1500 {
            s.tic(&mut d, &[Event::KeyDown(b' ' as i32)]);
            s.tic(&mut d, &[Event::KeyUp(b' ' as i32)]);
        }
        if k == 2000 || k == 2400 || k == 2900 {
            s.shot(&mut d, &format!("cast_{}", k));
        }
    }
    let _ = ESCAPE;
}
