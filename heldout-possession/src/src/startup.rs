//! Program start (chapter 01 §1).
use crate::gameloop::Args;
use crate::wad::{fatal, Wad};

/// Expand @file / -response file words (ch01 §1.2).
pub fn expand_args(raw: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        let a = &raw[i];
        let file = if let Some(f) = a.strip_prefix('@') {
            Some(f.to_string())
        } else if a.eq_ignore_ascii_case("-response") && i + 1 < raw.len() {
            i += 1;
            Some(raw[i].clone())
        } else {
            None
        };
        match file {
            Some(f) => {
                let text = std::fs::read_to_string(&f).unwrap_or_else(|_| {
                    eprintln!("No such response file!");
                    std::process::exit(1)
                });
                let mut word = String::new();
                let mut inq = false;
                let mut had = false;
                for ch in text.chars() {
                    if ch == '"' {
                        inq = !inq;
                        had = true;
                    } else if ch.is_whitespace() && !inq {
                        if had || !word.is_empty() {
                            out.push(std::mem::take(&mut word));
                            had = false;
                        }
                    } else {
                        word.push(ch);
                    }
                }
                if inq {
                    eprintln!("unclosed quote in response file");
                    std::process::exit(1);
                }
                if had || !word.is_empty() {
                    out.push(word);
                }
            }
            None => out.push(a.clone()),
        }
        i += 1;
    }
    if out.len() >= 100 {
        eprintln!("too many words in the command line");
        std::process::exit(1);
    }
    out
}

/// Find the game file (ch01 §1.3).
pub fn find_iwad(args: &Args) -> String {
    let names = [
        "doom2.wad", "plutonia.wad", "tnt.wad", "doom.wad", "doom1.wad", "doom2f.wad", "chex.wad", "hacx.wad", "freedoom2.wad", "freedoom1.wad",
        "freedm.wad",
    ];
    let mut dirs: Vec<String> = vec![".".into()];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(d) = exe.parent() {
            dirs.push(d.to_string_lossy().to_string());
        }
    }
    if let Ok(d) = std::env::var("DOOMWADDIR") {
        dirs.push(d);
    }
    if let Ok(p) = std::env::var("DOOMWADPATH") {
        for d in p.split(':') {
            dirs.push(d.to_string());
        }
    }
    for d in ["/usr/share/games/doom", "/usr/local/share/games/doom", "/usr/share/doom"] {
        dirs.push(d.into());
    }
    if let Some(n) = args.value("-iwad") {
        if std::path::Path::new(&n).is_file() {
            return n;
        }
        for d in &dirs {
            let p = format!("{d}/{n}");
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
        fatal(&format!("IWAD file '{n}' not found!"));
    }
    for d in &dirs {
        for n in names {
            let p = format!("{d}/{n}");
            if std::path::Path::new(&p).is_file() {
                return p;
            }
        }
    }
    fatal("Game mode indeterminate.  No IWAD file was found.");
}

pub fn load_wads(iwad: &str, args: &Args) -> Wad {
    let mut wad = Wad::default();
    if !wad.add_file(iwad) {
        fatal(&format!("couldn't open {iwad}"));
    }
    wad.iwad_name = iwad.to_string();
    wad
}

pub fn add_files(wad: &mut Wad, args: &Args) {
    for f in args.values("-file") {
        let f = f.trim_start_matches('~').to_string();
        wad.add_file(&f);
    }
}
