//! Loopwright: an engine for the time-loop variant of Freedoom.
pub mod app;
pub mod config;
pub mod fixed;
pub mod game;
pub mod info;
pub mod platform;
pub mod png;
pub mod render;
pub mod screen;
pub mod tables;
pub mod wad;

pub fn fatal(msg: &str) -> ! {
    eprintln!("Error: {}", msg);
    std::process::exit(1);
}

fn raw_script() -> Option<String> {
    let a: Vec<String> = std::env::args().collect();
    a.iter().position(|w| w == "-script").and_then(|i| a.get(i + 1).cloned())
}

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    if let Some(i) = raw.iter().position(|a| a.eq_ignore_ascii_case("-rendertest")) {
        let out = raw.get(i + 1).cloned().unwrap_or_else(|| ".".into());
        let mut rest = raw.clone();
        rest.drain(i..(i + 2).min(raw.len()));
        render_test(app::startup(rest), &out);
        return;
    }
    let headless = raw.iter().any(|a| a.eq_ignore_ascii_case("-nodraw") || a.eq_ignore_ascii_case("-headless"));
    let screentest = raw.iter().position(|a| a.eq_ignore_ascii_case("-screentest")).and_then(|i| raw.get(i + 1).cloned());
    let st = app::startup(raw);
    let script = raw_script();
    if let Some(dir) = screentest {
        screen_test(st, &dir);
        return;
    }
    if headless {
        headless_run(st, script);
        return;
    }
    let args = app::Args::new(std::env::args().skip(1).collect());
    let cfg = args.value("-config").unwrap_or_else(config::default_path);
    let mut g = st.game;
    config::load(&mut g, &cfg);
    let mut front = Front { r: render::Renderer::new(&g), s: screen::Screen::new(&g) };
    platform::run(g, &mut front, st.timedemo, st.record_begin, cfg, args.has("-nosound") || args.has("-nosfx"), args.value("-winscript").map(|f| platform::load_winscript(&f)).unwrap_or_default());
}

struct Front {
    r: render::Renderer,
    s: screen::Screen,
}
impl platform::Frontend for Front {
    fn draw(&mut self, g: &mut game::Game, fb: &mut [u8]) -> bool {
        let r = &mut self.r;
        let melt = self.s.draw(g, &mut |g: &game::Game, fb: &mut [u8]| r.render_player_view(g, fb), fb);
        self.r.mark_seen_lines(g);
        melt
    }
    fn melt_step(&mut self, g: &mut game::Game, tics: i32, fb: &mut [u8]) -> bool {
        self.s.melt_step(g, tics, fb)
    }
    fn palette(&self, g: &game::Game) -> usize {
        self.s.palette(g)
    }
}

/// A step of a test script: at game tic `tic`, do `action`.
struct ScriptLine {
    tic: i32,
    words: Vec<String>,
}

fn load_script(path: &str) -> Vec<ScriptLine> {
    let text = std::fs::read_to_string(path).unwrap_or_else(|_| fatal(&format!("no script {}", path)));
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap().trim();
        if line.is_empty() {
            continue;
        }
        let mut w = line.split_whitespace().map(|s| s.to_string());
        let tic = w.next().unwrap().parse().unwrap_or_else(|_| fatal(&format!("bad script line {}", line)));
        out.push(ScriptLine { tic, words: w.collect() });
    }
    out
}

pub fn state_hash(g: &game::Game) -> u64 {
    let mut h: u64 = 1469598103934665603;
    let mut mix = |v: i64| {
        h ^= v as u64;
        h = h.wrapping_mul(1099511628211);
    };
    mix(g.rng.prndindex as i64);
    mix(g.leveltime as i64);
    for t in &g.thinkers {
        if let game::Thinker::Mobj(i) = t {
            let m = &g.mobjs[*i];
            for v in [m.x, m.y, m.z, m.angle as i32, m.health, m.state, m.flags, m.type_ as i32, m.tics] {
                mix(v as i64);
            }
        }
    }
    for p in &g.players {
        for v in [p.health, p.armorpoints, p.killcount, p.itemcount, p.readyweapon] {
            mix(v as i64);
        }
    }
    h
}

fn dump(g: &game::Game) {
    let p = &g.players[0];
    let (x, y, a) = p.mo.map(|m| (g.mobjs[m].x >> 16, g.mobjs[m].y >> 16, g.mobjs[m].angle >> 24)).unwrap_or((0, 0, 0));
    println!(
        "tic {} lt {} {:?} E{}M{} loop {} total {} L {} ingame {:?} p0 {:?} hp {} armor {} w {} ammo {:?} pos ({},{}) ang {} k {}/{} i {}/{} s {}/{} rng {} hash {:016x}",
        g.gametic, g.leveltime, g.gamestate, g.gameepisode, g.gamemap, g.timeloop.loop_number, g.timeloop.total_time, g.timeloop.length,
        g.playeringame, p.playerstate, p.health, p.armorpoints, p.readyweapon, p.ammo, x, y, a, p.killcount, g.totalkills, p.itemcount,
        g.totalitems, p.secretcount, g.totalsecret, g.rng.prndindex, state_hash(g)
    );
    if g.gamestate == game::GameState::Intermission {
        println!("   intermission: stime {} skills {} sitems {} ssecret {} in {:?}", g.wminfo.plyr[0].stime, g.wminfo.plyr[0].skills, g.wminfo.plyr[0].sitems, g.wminfo.plyr[0].ssecret, g.wminfo.plyr.iter().map(|p| p.in_).collect::<Vec<_>>());
    }
    for i in 1..4 {
        if g.playeringame[i] {
            let q = &g.players[i];
            let (x, y) = q.mo.map(|m| (g.mobjs[m].x >> 16, g.mobjs[m].y >> 16)).unwrap_or((0, 0));
            let sec = q.mo.map(|m| g.lev.subsectors[g.mobjs[m].subsector].sector).unwrap_or(0);
            println!("   ghost {} {:?} hp {} w {} ammo {:?} pos ({},{}) sector {} kills {} items {} secrets {}", i, q.playerstate, q.health, q.readyweapon, q.ammo, x, y, sec, q.killcount, q.itemcount, q.secretcount);
        }
    }
}

fn headless_run(st: app::Startup, script: Option<String>) {
    let mut g = st.game;
    let start = std::time::Instant::now();
    if st.record_begin {
        g.begin_recording();
    }
    let script = script.map(|s| load_script(&s)).unwrap_or_default();
    let mut si = 0;
    let mut cmd = game::TicCmd::default();
    let mut once_buttons: u8 = 0;
    let mut print_sounds = false;
    let mut front: Option<Front> = None;
    let mut fb = vec![0u8; 320 * 200];
    loop {
        g.realtics_now = (start.elapsed().as_millis() as i64) * 35 / 1000;
        while si < script.len() && script[si].tic <= g.gametic {
            let w = &script[si].words;
            let n = |i: usize| w.get(i).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
            match w.first().map(|s| s.as_str()).unwrap_or("") {
                "cmd" => {
                    cmd.forwardmove = n(1) as i8;
                    cmd.sidemove = n(2) as i8;
                    cmd.angleturn = n(3) as i16;
                    cmd.buttons = n(4) as u8;
                }
                "press" => once_buttons |= n(1) as u8,
                "key" => {
                    g.responder(game::input::Event::KeyDown(n(1)));
                    g.responder(game::input::Event::KeyUp(n(1)));
                }
                "type" => {
                    for c in w[1].bytes() {
                        g.responder(game::input::Event::KeyDown(c as i32));
                        g.responder(game::input::Event::KeyUp(c as i32));
                    }
                }
                "save" => {
                    g.savegameslot = n(1);
                    g.savedescription = w.get(2).cloned().unwrap_or_default();
                    g.do_save_game();
                }
                "load" => {
                    g.loadgame_name = g.save_game_name(n(1));
                    g.gameaction = game::GameAction::LoadGame;
                }
                "loadnow" => {
                    g.loadgame_name = g.save_game_name(n(1));
                    g.do_load_game();
                }
                "exit" => g.exit_level(),
                "dump" => dump(&g),
                "god" => g.players[0].cheats |= game::CF_GODMODE,
                "give" => {
                    let p = &mut g.players[0];
                    p.weaponowned = [true; 9];
                    p.ammo = p.maxammo;
                }
                "teleport" => {
                    if let Some(m) = g.players[w.get(3).map(|_| n(3)).unwrap_or(0) as usize].mo {
                        g.unset_thing_position(m);
                        g.mobjs[m].x = n(1) << 16;
                        g.mobjs[m].y = n(2) << 16;
                        g.set_thing_position(m);
                        let ss = g.mobjs[m].subsector;
                        let fz = g.lev.sectors[g.lev.subsectors[ss].sector].floorheight;
                        g.mobjs[m].z = fz;
                        g.mobjs[m].floorz = fz;
                    }
                }
                "angle" => {
                    if let Some(m) = g.players[w.get(2).map(|_| n(2)).unwrap_or(0) as usize].mo {
                        g.mobjs[m].angle = (n(1) as u32) << 24;
                    }
                }
                "quit" => g.quit_requested = true,
                "sounds" => print_sounds = n(1) != 0,
                "info" => {
                    for st in [47usize, 48, 185, 419, 685, 687, 689] {
                        println!("state {} {:?}", st, g.info.states[st]);
                    }
                    println!("cheat idclip {:?}", String::from_utf8_lossy(g.info.cheat("No Clipping 1")));
                    println!("text HUSTR_E1M1 {:?}", g.info.text("HUSTR_E1M1"));
                }
                "shot" => {
                    // draw a picture as the window would and write it as PNG
                    let f = front.get_or_insert_with(|| Front { r: render::Renderer::new(&g), s: screen::Screen::new(&g) });
                    let mut melt = platform::Frontend::draw(f, &mut g, &mut fb);
                    while melt {
                        melt = !platform::Frontend::melt_step(f, &mut g, 1, &mut fb);
                    }
                    let pal = g.wad.lump_by_name("PLAYPAL")[platform::Frontend::palette(f, &g) * 768..][..768].to_vec();
                    let img = png::indexed_to_rgb(&fb, &pal, &tables::GAMMATABLE[0]);
                    let _ = std::fs::write(&w[1], png::encode_rgb(320, 200, &img));
                }
                "find" => {
                    // print lines and sectors with a special
                    for (i, l) in g.lev.lines.iter().enumerate() {
                        if l.special as i32 == n(1) {
                            let v = &g.lev.vertexes[l.v1];
                            println!("line {} special {} at ({},{})", i, l.special, v.0 >> 16, v.1 >> 16);
                        }
                    }
                    for (i, sec) in g.lev.sectors.iter().enumerate() {
                        if sec.special as i32 == n(1) {
                            let (mut x0, mut y0, mut x1, mut y1) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
                            for l in g.lev.lines.iter().filter(|l| l.frontsector == i) {
                                x0 = x0.min(l.bbox[2] >> 16);
                                x1 = x1.max(l.bbox[3] >> 16);
                                y0 = y0.min(l.bbox[1] >> 16);
                                y1 = y1.max(l.bbox[0] >> 16);
                            }
                            println!("sector {} special {} center ({},{})", i, sec.special, (x0 + x1) / 2, (y0 + y1) / 2);
                        }
                    }
                }
                "use" => {
                    if let Some(m) = g.players[n(1) as usize].mo {
                        let r = g.use_special_line(m, n(2) as usize, 0);
                        println!("use by player {} of line {} -> {}", n(1), n(2), r);
                    }
                }
                "cross" => {
                    if let Some(m) = g.players[n(1) as usize].mo {
                        g.cross_special_line(n(2) as usize, 0, m);
                    }
                }
                "killp" => {
                    if let Some(m) = g.players[n(1) as usize].mo {
                        g.damage_mobj(m, None, None, 10000);
                    }
                }
                "hurt" => {
                    // player n(1) damages player n(2)'s body by n(3)
                    let a = g.players[n(1) as usize].mo;
                    if let Some(m) = g.players[n(2) as usize].mo {
                        g.damage_mobj(m, a, a, n(3));
                    }
                }
                "ghostkill" => {
                    // player n(1) kills the nearest monster that counts as a kill
                    if let Some(pm) = g.players[n(1) as usize].mo {
                        let (px, py) = (g.mobjs[pm].x as i64, g.mobjs[pm].y as i64);
                        let mut best: Option<(i64, usize)> = None;
                        for t in &g.thinkers {
                            if let game::Thinker::Mobj(i) = *t {
                                let m = &g.mobjs[i];
                                if m.flags & tables::MF_COUNTSASKILL != 0 && m.health > 0 {
                                    let d = (m.x as i64 - px).abs() + (m.y as i64 - py).abs();
                                    if best.map_or(true, |b| d < b.0) {
                                        best = Some((d, i));
                                    }
                                }
                            }
                        }
                        if let Some((_, t)) = best {
                            let before = g.players[0].killcount;
                            g.damage_mobj(t, Some(pm), Some(pm), 10000);
                            println!("player {} killed mobj {} type {}: player 0 kills {} -> {}, player {} kills {}", n(1), t, g.mobjs[t].type_, before, g.players[0].killcount, n(1), g.players[n(1) as usize].killcount);
                        }
                    }
                }
                "items" => {
                    // items within n(1) units of player n(2)
                    if let Some(pm) = g.players[n(2) as usize].mo {
                        let (px, py) = (g.mobjs[pm].x >> 16, g.mobjs[pm].y >> 16);
                        for t in &g.thinkers {
                            if let game::Thinker::Mobj(i) = *t {
                                let m = &g.mobjs[i];
                                if m.flags & tables::MF_PICKUP != 0 && ((m.x >> 16) - px).abs() + ((m.y >> 16) - py).abs() < n(1) {
                                    println!("item mobj {} type {} at ({},{}) marks {}", i, m.type_, m.x >> 16, m.y >> 16, m.ghostmarks);
                                }
                            }
                        }
                    }
                }
                "sector" => {
                    let s = n(1) as usize;
                    println!("sector {} special {}", s, g.lev.sectors[s].special);
                }
                other => fatal(&format!("unknown script word {}", other)),
            }
            si += 1;
        }
        let mut c = cmd;
        c.buttons |= once_buttons;
        once_buttons = 0;
        if g.timeloop.active || g.demorecording {
            let desired = c.angleturn.wrapping_add(g.turn_carry);
            let rounded = ((desired as i32 + 128) & 0xff00) as i16;
            g.turn_carry = desired.wrapping_sub(rounded);
            c.angleturn = rounded;
        }
        g.netcmds[0] = c;
        let before = (g.gamestate, g.gamemap, g.timeloop.loop_number, g.players[0].playerstate);
        g.g_ticker();
        if g.debug_trace {
            let after = (g.gamestate, g.gamemap, g.timeloop.loop_number, g.players[0].playerstate);
            if before != after {
                dump(&g);
            }
        }
        g.gametic += 1;
        if print_sounds {
            for e in &g.snd.events {
                if let game::sound::SoundEvent::Start { lump, volume, sep, .. } = e {
                    println!("sound tic {} lt {} {} vol {} sep {}", g.gametic - 1, g.leveltime, lump, volume, sep);
                }
            }
        }
        g.snd.events.clear();
        if g.quit_requested {
            break;
        }
        if g.gametic > 35 * 60 * 60 * 3 {
            break;
        }
    }
    if g.demorecording {
        g.finish_recording();
    }
    if let Some(m) = &g.quit_message {
        println!("{}", m);
    }
}

/// Headless renderer test (`-rendertest <outdir>`): renders views of the started level (or of a demo given with
/// `-playdemo`) and writes them as PNG files with palette 0.
fn render_test(st: app::Startup, outdir: &str) {
    use game::*;
    let mut g = st.game;
    let _ = std::fs::create_dir_all(outdir);
    let mut fb = vec![0u8; 320 * 200];
    let mut r = render::Renderer::new(&g);
    let pal = render::palette_rgb(&g.wad, 0, None);
    let ident: [u8; 256] = std::array::from_fn(|i| i as u8);
    let tag = format!("{}{}", g.gameepisode, g.gamemap);
    let save = |fb: &[u8], name: &str| {
        let rgb = png::indexed_to_rgb(fb, &pal, &ident);
        let path = format!("{}/{}.png", outdir, name);
        std::fs::write(&path, png::encode_rgb(320, 200, &rgb)).unwrap();
    };
    let tick = |g: &mut Game| {
        g.g_ticker();
        g.gametic += 1;
        g.snd.events.clear();
    };
    if g.demoplayback || g.gameaction == GameAction::PlayDemo {
        let every: i32 = std::env::var("RT_EVERY").ok().and_then(|v| v.parse().ok()).unwrap_or(70);
        let mut n = 0;
        for t in 0..35 * 60 * 5 {
            tick(&mut g);
            if g.quit_requested || (t > 10 && !g.demoplayback) {
                break;
            }
            if g.gamestate == GameState::Level && g.leveltime > 0 && t % every == 0 {
                g.settings.screenblocks = 10;
                r.render_player_view(&g, &mut fb);
                save(&fb, &format!("demo_{}_{:04}", tag, n));
                n += 1;
            }
        }
        return;
    }
    for _ in 0..40 {
        tick(&mut g);
    }
    let tag = format!("{}{}", g.gameepisode, g.gamemap);
    let p = g.consoleplayer;
    let mo = g.players[p].mo.expect("no player body");
    // 1. view sizes and detail at the start
    for sb in 3..=11 {
        for dl in 0..2 {
            g.settings.screenblocks = sb;
            g.settings.detaillevel = dl;
            fb.iter_mut().for_each(|c| *c = 0);
            r.render_player_view(&g, &mut fb);
            save(&fb, &format!("{}_size{:02}_d{}", tag, sb, dl));
        }
    }
    g.settings.screenblocks = 11;
    g.settings.detaillevel = 0;
    // 2. turning on the spot
    let a0 = g.mobjs[mo].angle;
    for k in 0..8u32 {
        g.mobjs[mo].angle = a0.wrapping_add(k * fixed::ANG45);
        fb.iter_mut().for_each(|c| *c = 251);
        r.render_player_view(&g, &mut fb);
        save(&fb, &format!("{}_turn{}", tag, k));
    }
    g.mobjs[mo].angle = a0;
    // 3. bodies in player colors in front of the player, one shadowed
    {
        let (x, y, a) = (g.mobjs[mo].x, g.mobjs[mo].y, g.mobjs[mo].angle);
        for k in 0..4i32 {
            let (side, dist) = if k < 3 { ((k - 1) * 40, 128) } else { (-20, 80) };
            let fx = x + fixed::fixed_mul(dist << 16, fixed::cos_a(a)) + fixed::fixed_mul(side << 16, fixed::sin_a(a));
            let fy = y + fixed::fixed_mul(dist << 16, fixed::sin_a(a)) - fixed::fixed_mul(side << 16, fixed::cos_a(a));
            let b = g.spawn_mobj(fx, fy, mobj::ONFLOORZ, tables::MT_PLAYER);
            g.mobjs[b].angle = a.wrapping_add(fixed::ANG180);
            if k < 3 {
                g.mobjs[b].flags |= (k + 1) << 26;
            } else {
                g.mobjs[b].flags |= tables::MF_SHADOWED;
            }
        }
        for sb in [11, 9] {
            g.settings.screenblocks = sb;
            for dl in 0..2 {
                g.settings.detaillevel = dl;
                r.render_player_view(&g, &mut fb);
                save(&fb, &format!("{}_colors_s{}_d{}", tag, sb, dl));
            }
        }
        g.settings.screenblocks = 11;
        g.settings.detaillevel = 0;
    }
    // 4. views from map things spread over the level
    let things: Vec<MapThing> = g.lev.things.clone();
    let n = things.len();
    let count = 12.min(n);
    for k in 0..count {
        let t = things[k * n / count];
        let t2 = things[(k * n / count + n / 2 + 1) % n];
        let (x, y) = ((t.x as i32) << 16, (t.y as i32) << 16);
        g.unset_thing_position(mo);
        g.mobjs[mo].x = x;
        g.mobjs[mo].y = y;
        g.set_thing_position(mo);
        let ss = g.mobjs[mo].subsector;
        let sec = g.lev.subsectors[ss].sector;
        g.mobjs[mo].z = g.lev.sectors[sec].floorheight;
        g.players[p].viewz = g.mobjs[mo].z + VIEWHEIGHT;
        g.mobjs[mo].angle = fixed::point_to_angle2(x, y, (t2.x as i32) << 16, (t2.y as i32) << 16);
        fb.iter_mut().for_each(|c| *c = 251);
        r.render_player_view(&g, &mut fb);
        save(&fb, &format!("{}_spot{:02}", tag, k));
    }
    // 5. light visor / invulnerability and extra light at the last spot
    for (name, fc) in [("visor", 1), ("invul", 32)] {
        g.players[p].fixedcolormap = fc;
        r.render_player_view(&g, &mut fb);
        save(&fb, &format!("{}_{}", tag, name));
    }
    g.players[p].fixedcolormap = 0;
    println!("rendertest: wrote pictures of {} to {}", tag, outdir);
}

/// Headless test of the user interface (`-screentest <outdir>`): drives the game with key reports and
/// commands, and writes PNG pictures of title, menus, status bar, automap, loop text, intermission,
/// finale, melt and small views.
fn screen_test(st: app::Startup, dir: &str) {
    use game::input::*;
    use game::*;
    struct T {
        g: Game,
        s: screen::Screen,
        fb: Vec<u8>,
        dir: String,
        n: usize,
        pal: Vec<u8>,
        view_color: u8,
    }
    impl T {
        fn tic(&mut self) {
            self.g.m_ticker();
            self.g.netcmds[0] = self.g.build_ticcmd();
            self.g.g_ticker();
            self.g.gametic += 1;
            self.g.snd.events.clear();
        }
        fn tics(&mut self, n: i32) {
            for _ in 0..n {
                self.tic();
            }
        }
        fn key(&mut self, k: i32) {
            self.g.responder(Event::KeyDown(k));
            self.g.responder(Event::KeyUp(k));
        }
        /// Draw a picture; finish a melt (returns the number of melt steps).
        fn draw(&mut self) -> i32 {
            let c = self.view_color;
            let mut view = |g: &Game, fb: &mut [u8]| {
                let sb = g.settings.screenblocks;
                let (w, h) = if sb >= 11 { (320, 200) } else if sb == 10 { (320, 168) } else { (sb * 32, (sb * 168 / 10) & !7) };
                let x0 = (320 - w) / 2;
                let y0 = if w == 320 { 0 } else { (168 - h) / 2 };
                for y in y0..y0 + h {
                    for x in x0..x0 + w {
                        fb[(y * 320 + x) as usize] = c.wrapping_add(((x / 16 + y / 16) % 2) as u8 * 4);
                    }
                }
            };
            let mut steps = 0;
            if self.s.draw(&mut self.g, &mut view, &mut self.fb) {
                while !self.s.melt_step(&mut self.g, 1, &mut self.fb) {
                    steps += 1;
                }
            }
            steps
        }
        fn save(&mut self, name: &str) {
            let p = self.s.palette(&self.g);
            let mut gamma = [0u8; 256];
            for i in 0..256 {
                gamma[i] = tables::GAMMATABLE[self.g.settings.usegamma.clamp(0, 4) as usize][i] & 0xfc;
            }
            let rgb = png::indexed_to_rgb(&self.fb, &self.pal[p * 768..p * 768 + 768], &gamma);
            let data = png::encode_rgb(320, 200, &rgb);
            self.n += 1;
            let path = format!("{}/{:02}_{}.png", self.dir, self.n, name);
            std::fs::write(&path, data).unwrap();
            println!("wrote {} (palette {}, gametic {}, leveltime {})", path, p, self.g.gametic, self.g.leveltime);
        }
        fn shot(&mut self, name: &str) {
            self.draw();
            self.save(name);
        }
    }
    let _ = std::fs::create_dir_all(dir);
    let pal = st.game.wad.lump_by_name("PLAYPAL").to_vec();
    let s = screen::Screen::new(&st.game);
    let mut t = T { g: st.game, s, fb: vec![0; 64000], dir: dir.to_string(), n: 0, pal, view_color: 0x6b };
    let commercial = t.g.mode == Mode::Commercial;
    t.g.input.clear_held();
    // ---- title and menus ----
    t.tics(3);
    t.shot("title");
    t.key(KEY_ESCAPE);
    t.tic();
    t.shot("menu_main");
    t.key(KEY_ENTER); // new game
    t.shot(if commercial { "menu_skill" } else { "menu_episode" });
    if !commercial {
        t.key(KEY_ENTER);
        t.shot("menu_skill");
    }
    t.key(KEY_BACKSPACE);
    if !commercial {
        t.key(KEY_BACKSPACE);
    }
    t.key('o' as i32);
    t.key(KEY_ENTER);
    t.shot("menu_options");
    t.key(KEY_UPARROW);
    t.key(KEY_ENTER);
    t.shot("menu_sound");
    t.key(KEY_ESCAPE);
    t.key(KEY_F3);
    t.shot("menu_load");
    t.key(KEY_ESCAPE);
    t.key(KEY_F2);
    t.shot("note_save_without_game");
    t.key(' ' as i32);
    t.key(KEY_F10);
    t.shot("question_quit");
    t.key('n' as i32);
    t.key(KEY_F1);
    t.shot("help1");
    t.key(KEY_ESCAPE);
    t.tics(2);
    // ---- new game from the menu ----
    t.key(KEY_ESCAPE);
    t.key('n' as i32);
    t.key(KEY_ENTER);
    if !commercial {
        t.key(KEY_ENTER);
    }
    t.key(KEY_ENTER); // skill 3
    println!("menu active {} action {:?}", t.g.menuactive, t.g.gameaction);
    t.tics(2);
    {
        // melt in progress
        let mut view = |_: &Game, _: &mut [u8]| {};
        if t.s.draw(&mut t.g, &mut view, &mut t.fb) {
            for _ in 0..12 {
                t.s.melt_step(&mut t.g, 1, &mut t.fb);
            }
            t.save("melt_in_progress");
            while !t.s.melt_step(&mut t.g, 1, &mut t.fb) {}
        }
    }
    t.tics(3);
    t.shot("level_start");
    // ---- status bar faces ----
    t.g.players[0].powers[PW_STRENGTH] = 1; // berserk tint
    t.tics(1);
    t.shot("berserk_palette");
    t.g.players[0].powers[PW_STRENGTH] = 0;
    t.g.players[0].health = 35;
    t.g.players[0].damagecount = 20;
    t.g.players[0].armorpoints = 150;
    t.g.players[0].cards[0] = true;
    t.g.players[0].cards[5] = true;
    t.g.players[0].weaponowned[2] = true;
    t.g.players[0].bonuscount = 6;
    t.tics(1);
    t.shot("face_grin_hurt_keys");
    t.g.players[0].bonuscount = 0;
    t.g.players[0].damagecount = 10;
    t.tics(40);
    t.g.players[0].damagecount = 0;
    t.g.players[0].cheats |= CF_GODMODE;
    t.tics(2);
    t.shot("face_god");
    t.g.players[0].cheats &= !CF_GODMODE;
    t.g.players[0].health = 100;
    t.g.players[0].damagecount = 0;
    t.tics(40);
    // ---- messages ----
    t.g.players[0].message = Some("A test message: picked up something!".into());
    t.tics(1);
    t.shot("message");
    t.key(KEY_F11);
    t.tics(1);
    t.shot("gamma1");
    t.key(KEY_F11);
    t.key(KEY_F11);
    t.key(KEY_F11);
    t.key(KEY_F11);
    t.tics(1);
    // ---- small views with the border ----
    t.key(KEY_MINUS);
    t.key(KEY_MINUS);
    t.key(KEY_MINUS);
    t.tics(1);
    t.shot("view_size_6");
    t.g.players[0].message = Some("Message over the border".into());
    t.tics(1);
    t.shot("view_size_6_message");
    t.key(KEY_F5);
    t.tics(1);
    t.shot("view_size_6_lowdetail");
    t.key(KEY_F5);
    t.key(KEY_ESCAPE);
    t.shot("view_size_6_menu");
    t.key(KEY_ESCAPE);
    for _ in 0..3 {
        t.key(KEY_MINUS);
    }
    t.tics(1);
    t.shot("view_size_3");
    for _ in 0..8 {
        t.key(KEY_EQUALS);
    }
    t.tics(1);
    t.shot("view_size_11");
    t.key(KEY_MINUS);
    t.key(KEY_MINUS);
    t.tics(1);
    // ---- play until the loop restarts, walking and turning ----
    let len = t.g.timeloop.length;
    println!("loop length {}", len);
    let fwd = t.g.settings.key_up;
    let right = t.g.settings.key_right;
    t.g.responder(Event::KeyDown(fwd));
    let mut i = 0;
    while t.g.timeloop.loop_number == 1 && i < len + 100 {
        if i % 70 == 0 {
            t.g.responder(Event::KeyDown(right));
        }
        if i % 70 == 12 {
            t.g.responder(Event::KeyUp(right));
        }
        t.tic();
        if t.g.leveltime == len - 349 || t.g.leveltime == len - 343 {
            t.shot(&format!("loop_text_lt{}", t.g.leveltime));
        }
        i += 1;
    }
    t.g.responder(Event::KeyUp(fwd));
    t.g.responder(Event::KeyUp(right));
    let steps = t.draw();
    println!("new loop {} melt steps {}", t.g.timeloop.loop_number, steps);
    t.tics(200);
    t.shot("loop2");
    t.key(KEY_TAB);
    t.tics(1);
    t.shot("automap_ghost");
    t.key('g' as i32);
    t.key('f' as i32);
    t.tics(1);
    t.g.responder(Event::KeyDown('-' as i32));
    t.tics(20);
    t.g.responder(Event::KeyUp('-' as i32));
    t.key('m' as i32);
    t.tics(1);
    t.shot("automap_grid_zoomout_mark");
    for c in "iddt".bytes() {
        t.key(c as i32);
    }
    for c in "iddt".bytes() {
        t.key(c as i32);
    }
    t.tics(1);
    t.shot("automap_iddt2");
    t.key('0' as i32);
    t.tics(1);
    t.shot("automap_overview");
    t.key('0' as i32);
    t.key(KEY_TAB);
    t.tics(1);
    t.shot("after_automap");
    t.g.paused = true;
    t.shot("paused");
    t.g.paused = false;
    // ---- save menu with a typed description ----
    t.key(KEY_F2);
    t.key(KEY_ENTER);
    for c in "loop".bytes() {
        t.key(c as i32);
    }
    t.shot("menu_save_typing");
    t.key(KEY_ESCAPE);
    t.key(KEY_ESCAPE);
    t.tics(1);
    // ---- intermission ----
    t.g.exit_level();
    t.tics(2);
    t.shot("intermission_start");
    t.tics(120);
    t.shot("intermission_counting");
    t.g.netcmds[0].buttons = 0;
    // hurry: fire
    let fire = t.g.settings.key_fire;
    t.g.responder(Event::KeyDown(fire));
    t.tic();
    t.g.responder(Event::KeyUp(fire));
    t.tics(2);
    t.shot("intermission_done");
    t.g.responder(Event::KeyDown(fire));
    t.tic();
    t.g.responder(Event::KeyUp(fire));
    t.tics(5);
    t.shot("intermission_map");
    t.tics(40);
    t.shot("intermission_map2");
    t.tics(200);
    t.shot("next_level");
    // ---- finale ----
    if commercial {
        t.g.gamemap = 6;
    } else {
        t.g.gamemap = 8;
    }
    t.g.exit_level();
    t.tics(2);
    if commercial {
        // through the intermission: hurry twice
        for _ in 0..2 {
            t.g.responder(Event::KeyDown(fire));
            t.tics(2);
            t.g.responder(Event::KeyUp(fire));
            t.tics(5);
        }
        t.tics(20);
        println!("state after intermission {:?}", t.g.gamestate);
    }
    t.tics(300);
    t.shot("finale_text");
    println!("finale stage {} count {}", t.g.fi.stage, t.g.fi.count);
    if commercial {
        t.g.gamemap = 30;
        t.g.responder(Event::KeyDown(fire));
        t.tic();
        t.g.responder(Event::KeyUp(fire));
        t.tics(1);
        t.shot("cast_start");
        t.tics(120);
        t.shot("cast_later");
        t.key(' ' as i32);
        t.tics(10);
        t.shot("cast_death");
    } else {
        t.tics(2000);
        t.shot("finale_endpic");
    }
    // ---- title loop with recordings, drawn every 2 tics ----
    t.g.start_title();
    let mut saved = 0;
    for i in 0..3000 {
        t.tic();
        if i % 2 == 0 {
            t.draw();
        }
        if t.g.demoplayback && t.g.leveltime > 300 && saved == 0 {
            saved = 1;
            t.save("demo_playback");
        }
    }
    t.shot("title_loop_end");
}
