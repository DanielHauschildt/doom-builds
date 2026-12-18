//! Running without a window: as fast as possible, one tic per command (chapter 01 §3.6).
use crate::game::Game;
use crate::Options;

pub fn run(g: &mut Game, opts: &Options) -> String {
    let mut screen = crate::draw::Screen::new();
    let mut drawer = if opts.nodraw && opts.shotdir.is_none() { None } else { Some(crate::draw::Drawer::new(g)) };
    let start = std::time::Instant::now();
    let mut script = opts.input_script.iter().peekable();
    let mut tic = 0;
    let mut wav = opts.wavout.as_ref().map(|p| {
        let spec = hound::WavSpec { channels: 2, sample_rate: 44100, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        (
            hound::WavWriter::create(p, spec).expect("wav"),
            super::mixer::Mixer::default(),
            std::collections::HashMap::new(),
            0usize,
        )
    });
    loop {
        while let Some((t, ev)) = script.peek() {
            if *t > tic {
                break;
            }
            g.responder(*ev);
            script.next();
        }
        g.menu_ticker();
        let cmd = g.build_ticcmd();
        g.ticker(cmd);
        if let Some(n) = opts.testexit {
            if g.gamestate == crate::game::GameState::Level && g.leveltime == n && g.gameaction == crate::game::GameAction::Nothing {
                if opts.testsecret {
                    g.secret_exit_level();
                } else {
                    g.exit_level();
                }
            }
        }
        g.sound.now_ms += 1000.0 / 35.0;
        g.update_sounds();
        if let Some((w, m, cache, carry)) = wav.as_mut() {
            let evs = std::mem::take(&mut g.sound.events);
            m.apply(g, cache, evs);
            m.update_music(g);
            // 44100 / 35 = 1260 frames per tic
            let n = 1260 + std::mem::take(carry);
            let mut buf = vec![0i16; n * 2];
            m.mix(&mut buf);
            for s in buf {
                let _ = w.write_sample(s);
            }
        }
        g.sound.events.clear();
        let want_shot = opts.shotdir.is_some()
            && ((opts.shotevery > 0 && tic % opts.shotevery == 0) || opts.shotat.contains(&tic));
        if !opts.nodraw || want_shot {
            if let Some(d) = drawer.as_mut() {
                d.display(g, &mut screen);
            }
            g.play_draw_sounds();
        }
        if want_shot {
            let path = format!("{}/shot{:06}.png", opts.shotdir.as_ref().unwrap(), tic);
            screen.write_png(&path);
        }
        if opts.statdump && tic % opts.statevery == 0 {
            crate::draw::statline(g, tic);
        }
        tic += 1;
        if let Some(q) = g.quit_requested.take() {
            if g.timingdemo {
                let ms = start.elapsed().as_millis() as i64;
                return format!("timed {} gametics in {} realtics", g.gametic, ms * 35 / 1000);
            }
            return q;
        }
        if let Some(m) = opts.maxtics {
            if tic >= m {
                return String::new();
            }
        }
    }
}
