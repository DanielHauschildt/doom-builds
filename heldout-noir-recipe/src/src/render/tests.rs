// Debug pictures of the renderer: `cargo test --release render_shots -- --ignored --nocapture`
// (settings by environment: UMBRA_IWAD, UMBRA_DEMO, UMBRA_TICS, UMBRA_OUT).
use crate::game::Game;

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

/// writes the screen as an uncompressed PNG with the first palette
pub fn write_png(g: &Game, path: &str) {
    write_png_buf(g, &g.screen, 320, 200, path);
}

pub fn write_png_buf(g: &Game, buf: &[u8], bw: usize, bh: usize, path: &str) {
    let pal = &g.gfx.playpal;
    let k: usize = std::env::var("UMBRA_SCALE").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let (w, h) = (bw * k, bh * k);
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h {
        raw.push(0);
        for x in 0..w {
            let c = buf[(y / k) * bw + x / k] as usize;
            raw.extend_from_slice(&pal[c * 3..c * 3 + 3]);
        }
    }
    // zlib with stored blocks
    let mut z = vec![0x78, 0x01];
    let mut a: u32 = 1;
    let mut b: u32 = 0;
    for &x in &raw {
        a = (a + x as u32) % 65521;
        b = (b + a) % 65521;
    }
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, ch) in chunks.iter().enumerate() {
        z.push(if i + 1 == chunks.len() { 1 } else { 0 });
        let n = ch.len() as u16;
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(ch);
    }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    let mut chunk = |t: &[u8], d: &[u8]| {
        out.extend_from_slice(&(d.len() as u32).to_be_bytes());
        let mut c = t.to_vec();
        c.extend_from_slice(d);
        out.extend_from_slice(&c);
        out.extend_from_slice(&crc32(&c).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    std::fs::write(path, out).unwrap();
}

#[test]
#[ignore]
fn render_shots() {
    let iwad = std::env::var("UMBRA_IWAD").unwrap_or("/home/doombuild99/spec/iwads/freedoom2.wad".into());
    let demo = std::env::var("UMBRA_DEMO").unwrap_or("demo1".into());
    let tics: Vec<i32> =
        std::env::var("UMBRA_TICS").unwrap_or("100,400".into()).split(',').map(|s| s.parse().unwrap()).collect();
    let out = std::env::var("UMBRA_OUT").unwrap_or("/tmp/umbra".into());
    let _ = std::fs::create_dir_all(&out);
    let mut words = vec!["-iwad".to_string(), iwad, "-timedemo".into(), demo, "-nodraw".into()];
    if let Ok(extra) = std::env::var("UMBRA_ARGS") {
        words.extend(extra.split_whitespace().map(|s| s.to_string()));
    }
    let args = crate::Args { words };
    let mut g = crate::init_game(&args);
    crate::setup_start(&mut g, &args);
    g.r_init();
    let maxtic = *tics.iter().max().unwrap();
    let mut shots: Vec<Vec<u8>> = Vec::new();
    let mut worst = std::time::Duration::ZERO;
    let mut t = 0;
    while t <= maxtic && !g.quit_now {
        let cmd = g.build_local_cmd(0);
        g.run_tic(cmd);
        t += 1;
        if std::env::var("UMBRA_ALL").is_ok() && g.gamestate == crate::defs::GameState::Level {
            let k = t % 18;
            g.r_set_view_size(3 + k / 2, k % 2);
            let st = std::time::Instant::now();
            g.r_render_player_view(g.displayplayer);
            worst = worst.max(st.elapsed());
            if g.view.scaledviewwidth < 320 {
                g.r_draw_view_border();
            }
            g.r_set_view_size(11, 0);
            let st = std::time::Instant::now();
            g.r_render_player_view(g.displayplayer);
            worst = worst.max(st.elapsed());
        }
        if tics.contains(&t) && g.gamestate == crate::defs::GameState::Level {
            if std::env::var("UMBRA_FX").is_ok() {
                let dp = g.displayplayer;
                g.players[dp].powers[crate::defs::PW_INVISIBILITY] = 1000;
                for (i, m) in g.mobjs.iter_mut().enumerate() {
                    if i % 2 == 0 {
                        m.flags |= crate::defs::MF_SHADOW;
                    } else {
                        m.flags |= 3 << crate::defs::MF_TRANSSHIFT;
                    }
                }
            }
            if std::env::var("UMBRA_VISOR").is_ok() {
                let dp = g.displayplayer;
                g.players[dp].fixedcolormap = 1;
            }
            let sizes: Vec<(i32, i32)> = match std::env::var("UMBRA_SIZES") {
                Ok(s) => s.split(',').map(|p| (p[..p.len() - 1].parse().unwrap(), if p.ends_with('l') { 1 } else { 0 })).collect(),
                Err(_) => vec![(11, 0), (9, 1), (7, 0)],
            };
            for (blocks, detail) in sizes {
                g.r_set_view_size(blocks, detail);
                let st = std::time::Instant::now();
                g.r_render_player_view(g.displayplayer);
                let el = st.elapsed();
                if blocks < 10 {
                    g.r_draw_view_border();
                }
                let p = format!("{}/t{}_{}_{}.png", out, t, blocks, detail);
                write_png(&g, &p);
                shots.push(g.screen.clone());
                println!("{} map {} rendered in {:?}", p, g.gamemap, el);
            }
        }
    }
    // melt check: from a black picture to the last one
    let target = g.screen.clone();
    g.screen = vec![0; 64000];
    g.wipe_start();
    g.screen = target.clone();
    g.wipe_end();
    assert!(g.screen.iter().all(|&c| c == 0));
    let mut steps = 0;
    while !g.wipe_do(1) {
        steps += 1;
        if steps == 10 {
            shots.push(g.screen.clone());
        }
    }
    assert_eq!(g.screen, target);
    println!("melt took {} steps", steps);
    println!("ran {} tics, worst frame {:?}", t, worst);
    if !shots.is_empty() {
        let cols = 3usize.min(shots.len());
        let rows = (shots.len() + cols - 1) / cols;
        let (mw, mh) = (cols * 322, rows * 202);
        let mut m = vec![0u8; mw * mh];
        for (i, sh) in shots.iter().enumerate() {
            let (ox, oy) = ((i % cols) * 322, (i / cols) * 202);
            for y in 0..200 {
                m[(oy + y) * mw + ox..(oy + y) * mw + ox + 320].copy_from_slice(&sh[y * 320..y * 320 + 320]);
            }
        }
        write_png_buf(&g, &m, mw, mh, &format!("{}/montage.png", out));
    }
}
