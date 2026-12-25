//! How long tics and pictures take: speed <iwad> <recording> <tics>
use doom::app::App;
use doom::game::flow::Setup;
use doom::game::{Game, Pending, Wad};
use doom::ui::settings::Settings;
use std::time::Instant;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    for view in 0..4u8 {
        let mut wad = Wad::default();
        wad.add("x.wad", std::fs::read(&a[1]).unwrap()).unwrap();
        let mut g = Game::new(wad, vec![("DEMOFILE.lmp".into(), std::fs::read(&a[2]).unwrap())], &Setup::default());
        (g.demo.name, g.demo.single, g.pending) = ("DEMOFILE".into(), true, Pending::PlayDemo);
        let mut app = App::new(g, Settings::new(vec![String::new(); 10]), view);
        let (mut game, mut after, mut draw, mut worst, mut n) = (0.0, 0.0, 0.0, 0.0f64, 0);
        while n < a[3].parse().unwrap() {
            let t = Instant::now();
            if !app.g.tic() {
                break;
            }
            let t1 = Instant::now();
            app.after_tic();
            let t2 = Instant::now();
            app.draw();
            let d = t2.elapsed().as_secs_f64();
            game += (t1 - t).as_secs_f64();
            after += (t2 - t1).as_secs_f64();
            draw += d;
            if n > 2 {
                worst = worst.max(t.elapsed().as_secs_f64());
            }
            n += 1;
        }
        let k = 1000.0 / n as f64;
        println!("view {view}: game {:.2} ms, around it {:.2} ms, picture {:.2} ms, all {:.0} per second, worst {:.1} ms", game * k, after * k, draw * k, 1000.0 / ((game + after + draw) * k), worst * 1000.0);
    }
}
