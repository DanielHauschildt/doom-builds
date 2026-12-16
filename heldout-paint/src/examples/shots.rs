//! Writes pictures of a recording as PNG files, several side by side: shots <iwad> <recording> <out.png> <across> <view:tic[:blocks[:low]]>...
use doom::app::App;
use doom::game::flow::Setup;
use doom::game::{Game, Pending, Wad};
use doom::ui::settings::Settings;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let across: usize = a[4].parse().unwrap();
    let want: Vec<(u8, i32, i32, i32)> = a[5..]
        .iter()
        .map(|s| {
            let v: Vec<i32> = s.split(':').map(|x| x.parse().unwrap()).collect();
            (v[0] as u8, v[1], v.get(2).copied().unwrap_or(9), v.get(3).copied().unwrap_or(0))
        })
        .collect();
    let mut shots: Vec<Vec<u8>> = vec![vec![]; want.len()];
    let mut runs: Vec<(u8, i32, i32)> = want.iter().map(|w| (w.0, w.2, w.3)).collect();
    runs.sort();
    runs.dedup();
    let zoomkey = std::env::var("ZOOM").ok().and_then(|z| z.parse().ok()).unwrap_or(1);
    for r in runs {
        let mut wad = Wad::default();
        wad.add("x.wad", std::fs::read(&a[1]).unwrap()).unwrap();
        let mut files = vec![];
        let name = if std::path::Path::new(&a[2]).exists() {
            files.push(("DEMOFILE.lmp".to_string(), std::fs::read(&a[2]).unwrap()));
            "DEMOFILE".to_string()
        } else {
            a[2].clone()
        };
        let mut g = Game::new(wad, files, &Setup::default());
        g.demo.name = name;
        g.demo.single = true;
        g.pending = Pending::PlayDemo;
        let mut set = Settings::new(vec![String::new(); 10]);
        set.set("screenblocks", r.1);
        set.set("detaillevel", r.2);
        let mut app = App::new(g, set, r.0);
        app.zoom = zoomkey;
        let last = want.iter().filter(|w| (w.0, w.2, w.3) == r).map(|w| w.1).max().unwrap();
        let mut was = (0, false, -1, 0, 0, (0, 0));
        while app.tic() {
            let t = app.g.gametic - 1;
            // FORCE=tic:map ends the level as if it were that map; PRESS=tic presses use from then on, every other tic
            let var = |n: &str| std::env::var(n).ok().map(|v| v.split(':').map(|x| x.parse::<i32>().unwrap()).collect::<Vec<_>>());
            if let Some(v) = var("FORCE").filter(|v| v[0] == t) {
                app.g.map = v[1];
                app.g.demo.playing = false;
                app.g.pending = Pending::Completed;
            }
            // CLEAR=tic lets all monsters surrender, STORM=tic fills the meter and takes the storm, POWER=tic:n gives a power,
            // SHADOW=tic turns all monsters into shadows
            if let Some(v) = var("CLEAR").filter(|v| v[0] == t) {
                let who = app.g.players[0].mo;
                for m in 0..app.g.mo.len() {
                    if !app.g.mo[m].removed && app.g.is_monster_type(app.g.mo[m].ty) && app.g.mo[m].health > 0 {
                        app.g.damage_mobj(m, who, who, v.get(1).copied().unwrap_or(10000));
                    }
                }
            }
            if let Some(_) = var("SHADOW").filter(|v| v[0] == t) {
                for m in 0..app.g.mo.len() {
                    if app.g.mo[m].flags & doom::game::MF_COUNTKILL != 0 {
                        app.g.mo[m].flags |= doom::game::MF_SHADOW;
                    }
                }
            }
            if let Some(_) = var("STORM").filter(|v| v[0] == t) {
                (app.g.players[0].storm, app.g.players[0].pending) = (100, 6);
            }
            if let Some(v) = var("POWER").filter(|v| v[0] == t) {
                app.g.give_power(0, v[1] as usize);
            }
            if let Some(v) = var("PRESS") {
                app.g.local_cmds[0].buttons = if t >= v[0] && t % 2 == 0 { 2 } else { 0 };
            }
            if std::env::var("EVENTS").is_ok() {
                let g = &app.g;
                let p = &g.players[g.consoleplayer];
                let now = (g.ev.covered, p.diving, g.paint.countdown, p.ready, g.paint.wall.len() / 20, (g.episode, g.map));
                let shots = g.mo.iter().filter(|m| !m.removed && m.flags & doom::game::MF_MISSILE != 0).count();
                if now.0 != was.0 || now.1 != was.1 || (now.2 >= 0) != (was.2 >= 0) || now.3 != was.3 || now.4 != was.4 || now.5 != was.5 || (shots >= 4 && t % 20 == 0) {
                    println!("{t}: covered {} dive {} countdown {} weapon {} splats {} map {:?} health {} missiles {shots}", now.0, now.1, now.2, now.3, g.paint.wall.len(), now.5, p.health);
                }
                was = now;
            }
            // only the pictures right before a wanted one are drawn, to save time
            if want.iter().any(|w| (w.0, w.2, w.3) == r && w.1 - t < 3 && w.1 >= t) {
                app.draw();
                app.melt = None;
            }
            for (i, w) in want.iter().enumerate() {
                if (w.0, w.2, w.3) == r && w.1 == t {
                    let p = &app.out;
                    let k = 640 / p.w;
                    shots[i] = (0..640 * 400).flat_map(|j| { let c = p.px[j / 640 / k * p.w + j % 640 / k] as usize * 3; p.pal[c..c + 3].to_vec() }).collect();
                }
            }
            if t >= last {
                break;
            }
        }
    }
    let rows = want.len().div_ceil(across);
    let mut rgb = vec![0u8; across * 644 * rows * 404 * 3];
    for (i, s) in shots.iter().enumerate() {
        let (x, y) = (i % across * 644, i / across * 404);
        for r in 0..if s.is_empty() { 0 } else { 400 } {
            let o = ((y + r) * across * 644 + x) * 3;
            rgb[o..o + 1920].copy_from_slice(&s[r * 1920..r * 1920 + 1920]);
        }
    }
    std::fs::write(&a[3], doom::draw::png::encode(across * 644, rows * 404, &rgb)).unwrap();
}
