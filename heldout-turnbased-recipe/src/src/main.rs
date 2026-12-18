//! Turnstile: a turn-based engine for the Freedoom game files.

mod app;
mod draw;
mod game;
mod headless;
mod sys;
mod trace;
mod ui;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-rendertest") {
        draw::render::render_test(&args);
        return;
    }
    if args.iter().any(|a| a == "-uitest") {
        ui::ui_test(&args);
        return;
    }
    if let Some(i) = args.iter().position(|a| a == "-musictest") {
        // -musictest <wad> <lump> <out.wav>: renders 20 seconds of a score
        let mut wad = game::wad::Wad::new();
        wad.add_file(&args[i + 1]).unwrap();
        let g = wad.lump_by_name("GENMIDI").to_vec();
        let mus = wad.lump_by_name(&args[i + 2]).to_vec();
        sys::music::write_test_wav(&g, &mus, &args[i + 3]);
        return;
    }
    let lower: Vec<String> = args.iter().map(|a| a.to_lowercase()).collect();
    let has = |n: &str| lower.iter().any(|a| a == n);
    let headless = has("-nowindow") || has("-nodraw");
    let mut app = app::App::new(args.clone(), headless);
    if headless {
        let script = lower.iter().position(|a| a == "-script").and_then(|i| args.get(i + 1)).map(|p| {
            std::fs::read_to_string(p).unwrap_or_else(|_| game::fatal(&format!("can't read script {}", p)))
        });
        let draw_every = lower.iter().position(|a| a == "-drawevery").and_then(|i| args.get(i + 1)).and_then(|s| s.parse().ok());
        let trace_out = lower.iter().position(|a| a == "-trace").and_then(|i| args.get(i + 1)).cloned();
        if let Some(t) = trace_out {
            app.game.gl.trace_path = Some(t);
        }
        headless::run(&mut app, script, draw_every);
    } else {
        sys::run(&mut app);
    }
    if let Some(r) = &app.game.gl.timedemo_result {
        let _ = r;
    }
}
