// -script <file>: plays with scripted input, for tests.  One command per line:
//   wait <tics> | down <key> | up <key> | press <key> | type <text> | mouse <buttons> <right> <forward> | shot <file> | print
// Keys are the key numbers of shaders/m_input.wgsl (letters and digits as characters).
use crate::{gen::*, gpu::*};
pub fn run(gpu: &Gpu, file: &str) {
    let text = std::fs::read_to_string(file).unwrap_or_else(|e| crate::die(&format!("{file}: {e}")));
    let chain = [CHAIN_ROUND, CHAIN_DRAW].concat();
    let (mut now, mut ev) = (1000f64, 0i32);
    let mut slots: Vec<Vec<u8>> = vec![vec![]; 6];
    let per = if std::env::var("DOOM_ROUNDS").is_ok() { 1 } else { 4 };
    let mut step = |now: &mut f64| {
        *now += 1000.0 / 35.0;
        gpu.write(G_NOW, &[*now as i32 + 1]);
        gpu.write(G_GO, &[1]);
        for k in 0.. {
            let s = gpu.run(&chain, per, &[(GSCAL, 1024)]);
            let g = |w: usize| s[0][w - GSCAL];
            if g(G_ERR) != 0 { crate::die(&format!("fatal error {} ({}) at tic {}", g(G_ERR), g(G_ERRARG), g(G_GAMETIC))); }
            crate::saves(gpu, &s[0], &mut |slot, d| match d { Some(d) => { if let Ok(f) = std::env::var("DOOM_SAVE_COPY") { std::fs::write(f, &d).unwrap(); } slots[slot] = d; None } None => Some(slots[slot].clone()) });
            if g(G_PC) == P_WAIT as i32 && g(G_GO) == 0 { if per == 1 { eprintln!("rounds {} steps {}", k + 1, g(G_STEPS)); } break; }
            if k > 240 / per || g(G_PC) == 0 { let st = gpu.run(&[], 0, &[(STK, 12)]); crate::die(&format!("stuck at pc {} sp {} {:?}", g(G_PC), g(G_SP), st[0])); }
        }
    };
    let key = |s: &str| -> i32 { match s { "enter" => 13, "esc" => 27, "tab" => 9, "back" => 127, "space" => 32, "right" => 174, "left" => 172, "up" => 173, "down" => 175, "ctrl" => 157, "shift" => 182, "alt" => 184, "pause" => 255,
        _ if s.len() > 1 && s.starts_with('f') => { let n: i32 = s[1..].parse().unwrap(); if n <= 10 { 186 + n } else { 204 + n } } _ => s.bytes().next().unwrap() as i32 } };
    let mut send = |t: i32, k: i32, x: i32, y: i32| { gpu.write(EVQ + (ev & 63) as usize * 4, &[t, k, x, y]); ev += 1; gpu.write(G_EVMADE, &[ev]); };
    for l in text.lines() {
        let w: Vec<&str> = l.split_whitespace().collect();
        let n = |i: usize| w.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
        match w.first().copied().unwrap_or("#") {
            "wait" => for _ in 0..n(1).max(1) { step(&mut now); },
            "down" => send(1, key(w[1]), 0, 0), "up" => send(0, key(w[1]), 0, 0),
            "press" => { send(1, key(w[1]), 0, 0); step(&mut now); send(0, key(w[1]), 0, 0); step(&mut now); }
            "type" => for c in w[1].bytes() { send(1, c as i32, 0, 0); send(0, c as i32, 0, 0); step(&mut now); },
            "mouse" => send(2, n(1), n(2), n(3)),
            "shot" => { let s = gpu.run(&[], 0, &[(G_SHOWADR, 1), (PALRGB, 256)]); let p = gpu.run(&[], 0, &[(s[0][0] as usize, 64000)]); let mut o: Vec<u8> = p[0].iter().map(|c| *c as u8).collect(); for c in &s[1] { o.extend(&c.to_le_bytes()[..3]); } std::fs::write(w[1], o).unwrap(); }
            "trace" => { now += 30.0; gpu.write(G_NOW, &[now as i32 + 1]); gpu.write(G_GO, &[1]); trace(gpu, n(1) as usize); }
            "act" => gpu.write(G_ACTION, &[n(1)]),
            "ev" => send(n(1), key(w[2]), 0, 0),
            "print" => { let s = gpu.run(&[], 0, &[(GSCAL, 1024), (PLR, 32)]); let g = |w: usize| s[0][w - GSCAL]; eprintln!("tic {} E{}M{} level {} phase {} pc {} player {:?}", g(G_GAMETIC), g(G_EPISODE), g(G_MAP), g(G_LEVELTIME), g(G_PHASE), g(G_PC), &s[1][..20]); }
            _ => {}
        }
    }
}
pub fn trace(gpu: &Gpu, n: usize) { if n < 1000 { gpu.write(G_BUDGET, &[1]); } let mut last = 0; for _ in 0..n % 1000 { for p in [CHAIN_ROUND, CHAIN_DRAW].concat() { let s = gpu.run(&[p], 1, &[(GSCAL, 1024)]); let g = |w: usize| s[0][w - GSCAL]; let key = g(G_PC) * 1000 + g(G_STEPS) % 1000; if key != last { last = key; eprint!("{}:{}/{}+{} ", PIPES[p].0, g(G_PC), g(G_SP), g(G_STEPS) % 1000); } } } eprintln!(); }
