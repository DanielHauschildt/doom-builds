//! Start of the program and the frame loop (chapter 01 §1, §3.5, §3.6).
use crate::game::{Args, Game};
use std::time::Instant;

static mut GAME_PTR: *mut Game = std::ptr::null_mut();

/// A fatal error still writes a recording that is being made (chapter 12 §2).
pub fn on_fatal() {
    unsafe {
        let p = GAME_PTR;
        if !p.is_null() {
            let g = &mut *p;
            if g.demo.recording {
                g.end_recording();
            }
        }
    }
}

/// `@file` and `-response file` expand to the words of the file (§1.2).
fn expand_response_files(raw: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let w = &raw[i];
        let file = if let Some(f) = w.strip_prefix('@') {
            Some(f.to_string())
        } else if w.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
            i += 1;
            Some(raw[i].clone())
        } else {
            None
        };
        match file {
            Some(f) => {
                let text = match std::fs::read(&f) {
                    Ok(t) => String::from_utf8_lossy(&t).into_owned(),
                    Err(_) => {
                        eprintln!("No such response file: {}", f);
                        std::process::exit(1);
                    }
                };
                let mut cur = String::new();
                let mut inword = false;
                let mut quoted = false;
                for c in text.chars() {
                    if quoted {
                        if c == '"' {
                            quoted = false;
                        } else {
                            cur.push(c);
                        }
                    } else if c == '"' {
                        quoted = true;
                        inword = true;
                    } else if c.is_whitespace() {
                        if inword {
                            out.push(std::mem::take(&mut cur));
                            inword = false;
                        }
                    } else {
                        cur.push(c);
                        inword = true;
                    }
                }
                if quoted {
                    eprintln!("Quotes unclosed in response file '{}'", f);
                    std::process::exit(1);
                }
                if inword {
                    out.push(cur);
                }
            }
            None => out.push(w.clone()),
        }
        i += 1;
    }
    if out.len() >= 100 {
        eprintln!("Too many command line arguments");
        std::process::exit(1);
    }
    out
}

pub fn run(raw: Vec<String>) {
    let words = expand_response_files(raw);
    let args = Args::new(words);
    let mut g = Box::new(Game::new(args));
    unsafe {
        GAME_PTR = &mut *g as *mut Game;
    }
    let start = Instant::now();
    g.clock_ms = 0;
    g.start_from_args();
    let headless = g.nodrawers || g.args.has("-headless");
    if headless {
        run_headless(&mut g, start);
    } else {
        crate::frontend::run_window(&mut g, start);
    }
    if let Some(m) = &g.exit_message {
        println!("{}", m);
    }
    unsafe {
        GAME_PTR = std::ptr::null_mut();
    }
}

/// Without a window: one command and one tic per repetition (§3.6), as fast
/// as possible. Used with `-nodraw` and `-timedemo`.
fn run_headless(g: &mut Game, start: Instant) {
    let maxtics: i64 = g.args.value("-maxtics").map(|v| v.parse().unwrap_or(-1)).unwrap_or(-1);
    let mut fe = crate::frontend::Headless::new(g);
    loop {
        g.clock_ms = start.elapsed().as_millis() as u64;
        fe.before_tic(g);
        g.make_command();
        g.ticker();
        fe.after_tic(g);
        if g.quit_requested {
            break;
        }
        if maxtics >= 0 && g.gametic as i64 >= maxtics {
            // as if the program was quit: a recording is written
            g.quit();
            break;
        }
    }
    fe.finish(g);
}
