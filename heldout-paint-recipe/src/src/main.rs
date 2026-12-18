mod bot;
mod cmd;
mod engine;
mod game;
mod headless;
mod input;
mod platform;
mod png;
mod render;
mod settings;
mod ui;
mod video;

fn expand_args(args: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        let file = if let Some(f) = a.strip_prefix('@') {
            Some(f.to_string())
        } else if a.eq_ignore_ascii_case("-response") && i + 1 < args.len() {
            i += 1;
            Some(args[i].clone())
        } else {
            None
        };
        match file {
            Some(f) => {
                let Ok(text) = std::fs::read_to_string(&f) else {
                    eprintln!("No such response file: {}", f);
                    std::process::exit(1);
                };
                let mut word = String::new();
                let mut inq = false;
                let mut words = Vec::new();
                for c in text.chars() {
                    if c == '"' {
                        inq = !inq;
                    } else if c.is_whitespace() && !inq {
                        if !word.is_empty() {
                            words.push(std::mem::take(&mut word));
                        }
                    } else {
                        word.push(c);
                    }
                }
                if inq {
                    eprintln!("Unclosed quote in response file {}", f);
                    std::process::exit(1);
                }
                if !word.is_empty() {
                    words.push(word);
                }
                out.extend(words);
            }
            None => out.push(a.clone()),
        }
        i += 1;
    }
    if out.len() >= 100 {
        eprintln!("Too many command line words");
        std::process::exit(1);
    }
    out
}

fn main() {
    let args = expand_args(std::env::args().collect());
    let headless_mode = headless::has_arg(&args, "-nowindow") || headless::has_arg(&args, "-nodraw");
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if info.payload().downcast_ref::<game::FatalError>().is_none() {
            default_hook(info);
        }
    }));
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut e = engine::Engine::new(&args);
        if headless_mode {
            // as fast as possible, one command per tic
            let t0 = std::time::Instant::now();
            let mut frames = 0u64;
            while !e.quit {
                e.make_command();
                e.run_tics();
                if !e.quit && !e.nodraw && headless::has_arg(&args, "-drawall") {
                    e.draw();
                    frames += 1;
                }
            }
            if frames > 0 {
                eprintln!("{} frames in {:.2}s", frames, t0.elapsed().as_secs_f64());
            }
            e.shutdown();
        } else if let Err(err) = platform::run(e) {
            eprintln!("{}", err);
            return 1;
        }
        0
    }));
    match r {
        Ok(code) => {
            std::process::exit(code);
        }
        Err(err) => {
            if let Some(f) = err.downcast_ref::<game::FatalError>() {
                eprintln!("Error: {}", f.0);
            }
            std::process::exit(1);
        }
    }
}
