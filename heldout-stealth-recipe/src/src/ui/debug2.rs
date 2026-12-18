//! Hidden test hook: `doom-rs -ui2test <iwad dir> <out dir>` drives menu, intermission and finale and writes PNGs.
use crate::event::*;
use crate::game::{Edition, Game, GameState, GameVersion, WbPlayer, WbStart};
use crate::ui::finale::Finale;
use crate::ui::intermission::Intermission;
use crate::ui::menu::{Menu, Settings};
use crate::video::Video;
use std::sync::Arc;

fn solid_patch(w: i32, h: i32, lo: i32, to: i32, color: u8) -> Vec<u8> {
    let mut v = Vec::new();
    for x in [w, h, lo, to] { v.extend_from_slice(&(x as i16).to_le_bytes()); }
    let start = 8 + 4 * w as usize;
    let collen = 4 + h as usize + 1;
    for c in 0..w as usize { v.extend_from_slice(&((start + c * collen) as i32).to_le_bytes()); }
    for c in 0..w {
        v.extend_from_slice(&[0, h as u8, 0]);
        for y in 0..h { v.push(if c == 0 || y == 0 || c == w - 1 || y == h - 1 { 0 } else { color }); }
        v.extend_from_slice(&[0, 0xff]);
    }
    v
}

/// A PWAD with visible stand-ins for the intermission map graphics, which Freedoom leaves empty.
fn test_pwad(path: &str) {
    let mut lumps: Vec<(String, Vec<u8>)> = vec![
        ("WISPLAT".into(), solid_patch(11, 11, 5, 5, 176)),
        ("WIURH0".into(), solid_patch(17, 17, 8, 8, 231)),
        ("WIURH1".into(), solid_patch(17, 17, 8, 26, 200)),
    ];
    for e in 0..3 {
        for a in 0..10 {
            for f in 0..3 {
                let col = [112u8, 200, 4][f];
                lumps.push((format!("WIA{}{:02}{:02}", e, a, f), solid_patch(14 + 2 * a, 10, 0, 0, col)));
            }
        }
    }
    let mut data = b"PWAD".to_vec();
    data.extend_from_slice(&(lumps.len() as i32).to_le_bytes());
    data.extend_from_slice(&0i32.to_le_bytes());
    let mut dir = Vec::new();
    for (n, d) in &lumps {
        dir.extend_from_slice(&(data.len() as i32).to_le_bytes());
        dir.extend_from_slice(&(d.len() as i32).to_le_bytes());
        let mut nm = [0u8; 8];
        nm[..n.len()].copy_from_slice(n.as_bytes());
        dir.extend_from_slice(&nm);
        data.extend_from_slice(d);
    }
    let off = data.len() as i32;
    data[8..12].copy_from_slice(&off.to_le_bytes());
    data.extend_from_slice(&dir);
    std::fs::write(path, data).unwrap();
}

fn make_game_pwad(path: &str, pwad: &str, edition: Edition, version: GameVersion) -> Game {
    let mut wad = crate::wad::Wad::new();
    wad.add_file(path).unwrap_or_else(|e| crate::fatal(&e));
    wad.add_file(pwad).unwrap_or_else(|e| crate::fatal(&e));
    let assets = crate::assets::Assets::load(&wad);
    Game::new(Arc::new(wad), Arc::new(assets), edition, version)
}

fn make_game(path: &str, edition: Edition, version: GameVersion) -> Game {
    let mut wad = crate::wad::Wad::new();
    wad.add_file(path).unwrap_or_else(|e| crate::fatal(&e));
    let assets = crate::assets::Assets::load(&wad);
    Game::new(Arc::new(wad), Arc::new(assets), edition, version)
}

fn crc32(data: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &b in data {
        c ^= b as u32;
        for _ in 0..8 { c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }; }
    }
    !c
}

/// Minimal paletted PNG (zlib stored blocks).
pub fn write_png(path: &str, pixels: &[u8], w: usize, h: usize, pal: &[u8]) {
    let mut raw = Vec::with_capacity((w + 1) * h);
    for y in 0..h { raw.push(0); raw.extend_from_slice(&pixels[y * w..(y + 1) * w]); }
    let mut z = vec![0x78, 0x01];
    let chunks: Vec<&[u8]> = raw.chunks(65535).collect();
    for (i, c) in chunks.iter().enumerate() {
        z.push(if i + 1 == chunks.len() { 1 } else { 0 });
        let l = c.len() as u16;
        z.extend_from_slice(&l.to_le_bytes());
        z.extend_from_slice(&(!l).to_le_bytes());
        z.extend_from_slice(c);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &x in &raw { a = (a + x as u32) % 65521; b = (b + a) % 65521; }
    z.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    let mut chunk = |typ: &[u8], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let mut td = typ.to_vec();
        td.extend_from_slice(data);
        out.extend_from_slice(&td);
        out.extend_from_slice(&crc32(&td).to_be_bytes());
    };
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 3, 0, 0, 0]);
    chunk(b"IHDR", &ihdr);
    chunk(b"PLTE", &pal[..768]);
    chunk(b"IDAT", &z);
    chunk(b"IEND", &[]);
    std::fs::write(path, out).unwrap();
}

struct Ctx { out: String }
impl Ctx {
    fn shot(&self, game: &Game, video: &Video, name: &str) {
        let pal = game.wad.lump("PLAYPAL");
        write_png(&format!("{}/{}.png", self.out, name), &video.screens[0], 320, 200, pal);
        println!("wrote {}", name);
    }
}

fn key(menu: &mut Menu, game: &mut Game, k: i32) -> bool {
    let r = menu.responder(game, &Event::KeyDown(k));
    menu.responder(game, &Event::KeyUp(k));
    for q in menu.take_requests() { println!("  request: {:?}", q); }
    r
}

fn bg(game: &Game, video: &mut Video, name: &str) {
    crate::video::draw_patch(&mut video.screens[0], 0, 0, game.wad.lump(name));
}

fn menu_frame(menu: &mut Menu, game: &Game, video: &mut Video, ctx: &Ctx, name: &str) {
    bg(game, video, "TITLEPIC");
    menu.drawer(game, video);
    ctx.shot(game, video, name);
}

fn test_menus(ctx: &Ctx, iwad_dir: &str) {
    let path = format!("{}/freedoom1.wad", iwad_dir);
    let mut game = make_game(&path, Edition::Retail, GameVersion::Ultimate);
    let savedir = format!("{}/saves", ctx.out);
    let _ = std::fs::create_dir_all(&savedir);
    let mut d = b"MY SAVED GAME".to_vec();
    d.resize(24, 0);
    d.extend_from_slice(b"version 109");
    std::fs::write(format!("{}/doomsav1.dsg", savedir), &d).unwrap();
    std::fs::write(format!("{}/doomsav3.dsg", savedir), b"SHORT").unwrap();
    game.save_dir = savedir;
    let mut video = Video::new();
    let mut menu = Menu::new(Settings::default());
    println!("ESC");
    key(&mut menu, &mut game, KEY_ESCAPE);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_main");
    for _ in 0..10 { menu.ticker(); }
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_main_skull2");
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_episode");
    key(&mut menu, &mut game, b't' as i32);
    key(&mut menu, &mut game, b't' as i32);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_episode_t_t");
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_skill");
    key(&mut menu, &mut game, KEY_DOWNARROW);
    key(&mut menu, &mut game, KEY_DOWNARROW);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_nightmare_q");
    println!("key x (passed on): {}", key(&mut menu, &mut game, b'x' as i32));
    key(&mut menu, &mut game, b'n' as i32);
    println!("menu active after n: {}", menu.is_active());
    key(&mut menu, &mut game, KEY_ESCAPE);
    key(&mut menu, &mut game, b'o' as i32);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_options");
    // sliders
    key(&mut menu, &mut game, KEY_DOWNARROW);
    key(&mut menu, &mut game, KEY_DOWNARROW);
    key(&mut menu, &mut game, KEY_DOWNARROW);
    key(&mut menu, &mut game, KEY_LEFTARROW);
    key(&mut menu, &mut game, KEY_DOWNARROW); // skips empty
    key(&mut menu, &mut game, KEY_RIGHTARROW);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_options_changed");
    key(&mut menu, &mut game, b'g' as i32);
    key(&mut menu, &mut game, KEY_ENTER);
    key(&mut menu, &mut game, b'm' as i32);
    key(&mut menu, &mut game, b'm' as i32);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_options_low_msgoff");
    key(&mut menu, &mut game, b's' as i32);
    key(&mut menu, &mut game, b's' as i32);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_sound");
    key(&mut menu, &mut game, KEY_DOWNARROW);
    for _ in 0..10 { key(&mut menu, &mut game, KEY_RIGHTARROW); }
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_sound_music15");
    key(&mut menu, &mut game, KEY_BACKSPACE);
    key(&mut menu, &mut game, KEY_BACKSPACE);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_main_back");
    key(&mut menu, &mut game, KEY_ESCAPE);
    println!("F3");
    key(&mut menu, &mut game, KEY_F3);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_load");
    key(&mut menu, &mut game, b'4' as i32);
    println!("enter on short slot 4 (should do nothing)");
    key(&mut menu, &mut game, KEY_ENTER);
    key(&mut menu, &mut game, b'2' as i32);
    key(&mut menu, &mut game, KEY_ENTER);
    println!("active after load: {}", menu.is_active());
    println!("F2 without game");
    key(&mut menu, &mut game, KEY_F2);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_note_save_without_game");
    key(&mut menu, &mut game, b'q' as i32);
    game.usergame = true;
    game.gamestate = GameState::Level;
    println!("F6 quicksave with no slot");
    key(&mut menu, &mut game, KEY_F6);
    key(&mut menu, &mut game, KEY_DOWNARROW);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_save_typing_old");
    for c in b"hello, world 1!" { key(&mut menu, &mut game, *c as i32); }
    key(&mut menu, &mut game, KEY_BACKSPACE);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_save_typing");
    key(&mut menu, &mut game, KEY_ENTER);
    println!("F6 again");
    key(&mut menu, &mut game, KEY_F6);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_quicksave_q");
    key(&mut menu, &mut game, b'y' as i32);
    key(&mut menu, &mut game, KEY_F9);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_quickload_q");
    key(&mut menu, &mut game, KEY_ESCAPE);
    key(&mut menu, &mut game, KEY_F7);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_endgame_q");
    key(&mut menu, &mut game, b'y' as i32);
    game.gametic = 13;
    key(&mut menu, &mut game, KEY_F10);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_quit_q");
    key(&mut menu, &mut game, b'n' as i32);
    key(&mut menu, &mut game, KEY_F1);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_help_ultimate");
    key(&mut menu, &mut game, KEY_BACKSPACE);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_help_enter_main");
    key(&mut menu, &mut game, KEY_ESCAPE);
    key(&mut menu, &mut game, KEY_F11);
    key(&mut menu, &mut game, KEY_F5);
    key(&mut menu, &mut game, KEY_F8);
    key(&mut menu, &mut game, KEY_MINUS);
    menu.automap_active = true;
    println!("minus with automap passed on: {}", !key(&mut menu, &mut game, KEY_MINUS));
    // mouse
    key(&mut menu, &mut game, KEY_ESCAPE);
    for _ in 0..20 { menu.ticker(); }
    menu.responder(&mut game, &Event::Mouse { buttons: 0, dx: 0, dy: -20 });
    menu.responder(&mut game, &Event::Mouse { buttons: 0, dx: 0, dy: -20 });
    menu_frame(&mut menu, &game, &mut video, ctx, "d1_mouse_down");
    key(&mut menu, &mut game, KEY_ESCAPE);

    // registered-style help pages (version 1.9)
    let mut game = make_game(&path, Edition::Registered, GameVersion::V1_9);
    let mut menu = Menu::new(Settings::default());
    key(&mut menu, &mut game, KEY_F1);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1v19_help_page1");
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1v19_help_page2");
    key(&mut menu, &mut game, KEY_ESCAPE);
    key(&mut menu, &mut game, KEY_ESCAPE);
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d1v19_episode3");

    // Doom II
    let path2 = format!("{}/freedoom2.wad", iwad_dir);
    let mut game = make_game(&path2, Edition::Commercial, GameVersion::V1_9);
    let mut menu = Menu::new(Settings::default());
    key(&mut menu, &mut game, KEY_ESCAPE);
    menu_frame(&mut menu, &game, &mut video, ctx, "d2_main");
    key(&mut menu, &mut game, KEY_ENTER);
    menu_frame(&mut menu, &game, &mut video, ctx, "d2_skill");
    key(&mut menu, &mut game, KEY_ENTER);
    key(&mut menu, &mut game, KEY_F1);
    menu_frame(&mut menu, &game, &mut video, ctx, "d2_help");
    key(&mut menu, &mut game, KEY_ESCAPE);
    game.gametic = 5;
    key(&mut menu, &mut game, KEY_F10);
    menu_frame(&mut menu, &game, &mut video, ctx, "d2_quit_q");
    key(&mut menu, &mut game, b'y' as i32);
}

fn wb(epsd: i32, last: i32, next: i32) -> WbStart {
    let mut w = WbStart { epsd, last, next, maxkills: 40, maxitems: 30, maxsecret: 5, partime: 90 * 35, pnum: 0, ..Default::default() };
    w.plyr[0] = WbPlayer { in_game: true, skills: 33, sitems: 30, ssecret: 2, stime: 125 * 35, frags: [0; 4], score: 0 };
    w
}

fn run_wi(ctx: &Ctx, game: &mut Game, wi: &mut Intermission, video: &mut Video, prefix: &str, shots: &[i32], hurry_at: &[i32], max: i32) {
    game.gameaction = crate::game::GameAction::Nothing;
    let mut t = 0;
    while t < max {
        t += 1;
        let fire = hurry_at.contains(&t);
        for p in game.players.iter_mut() { p.cmd.buttons = if fire { 1 } else { 0 }; }
        wi.ticker(game);
        if game.gameaction == crate::game::GameAction::WorldDone || game.gamestate == GameState::Finale {
            println!("{}: intermission over at tic {} action {:?} state {:?}", prefix, t, game.gameaction, game.gamestate);
            break;
        }
        if shots.contains(&t) {
            wi.drawer(game, video);
            ctx.shot(game, video, &format!("{}_{:04}", prefix, t));
        }
    }
}

fn test_intermission(ctx: &Ctx, iwad_dir: &str) {
    let path = format!("{}/freedoom1.wad", iwad_dir);
    let pw = format!("{}/wi_test.wad", ctx.out);
    test_pwad(&pw);
    let mut game = make_game_pwad(&path, &pw, Edition::Retail, GameVersion::Ultimate);
    let mut video = Video::new();
    let mut wi = Intermission::new();
    game.wminfo = wb(0, 2, 3);
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d1e1", &[1, 40, 80, 120, 160, 200, 260, 300, 330, 345, 360, 380, 400, 470, 480], &[340], 800);
    println!("display rnd = {}", game.rng.rnd);
    // E2, next map 9 (secret), didsecret
    game.wminfo = wb(1, 2, 8);
    game.wminfo.didsecret = true;
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d1e2", &[5, 50, 120], &[60, 100], 800);
    game.wminfo = wb(1, 5, 6);
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d1e2b", &[5, 15], &[10], 800);
    // E3 after map 9
    game.wminfo = wb(2, 8, 6);
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d1e3", &[3, 20, 40, 60, 80, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109], &[2, 50, 100], 800);
    // E4 (Ultimate): interpic, no par
    game.wminfo = wb(3, 0, 1);
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d1e4", &[300, 400], &[350], 800);
    // long time
    game.wminfo = wb(0, 0, 1);
    game.wminfo.plyr[0].stime = 4000 * 35;
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d1sucks", &[30], &[20], 40);
    // coop
    game.netgame = true;
    game.playeringame = [true, true, false, true];
    game.wminfo = wb(0, 3, 4);
    game.wminfo.plyr[1] = WbPlayer { in_game: true, skills: 7, sitems: 3, ssecret: 1, stime: 0, frags: [2, 0, 0, 0], score: 0 };
    game.wminfo.plyr[3] = WbPlayer { in_game: true, skills: 0, sitems: 30, ssecret: 5, stime: 0, frags: [0, 1, 0, 0], score: 0 };
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_coop", &[30, 150, 400], &[], 400);
    // deathmatch
    game.deathmatch = 1;
    game.consoleplayer = 1;
    game.wminfo.pnum = 1;
    game.wminfo.plyr[0].frags = [-1, 5, 0, 3];
    game.wminfo.plyr[1].frags = [4, 0, 0, 12];
    game.wminfo.plyr[3].frags = [0, 2, 0, 0];
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_dm", &[3, 50, 200], &[], 200);

    // Doom II
    let path2 = format!("{}/freedoom2.wad", iwad_dir);
    let mut game = make_game(&path2, Edition::Commercial, GameVersion::V1_9);
    game.wminfo = wb(0, 4, 5);
    game.gamemap = 5;
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d2", &[1, 60, 120, 200, 300, 400, 420], &[410, 412], 800);
    game.gameaction = crate::game::GameAction::Nothing;
    game.wminfo = wb(0, 5, 6);
    game.gamemap = 6;
    wi.start(&mut game);
    run_wi(ctx, &mut game, &mut wi, &mut video, "wi_d2m6", &[5, 30], &[20, 25], 800);
    println!("ui_events: {:?}", game.ui_events);
}

fn run_finale(ctx: &Ctx, game: &mut Game, f: &mut Finale, video: &mut Video, prefix: &str, shots: &[i32], press: &[i32], keys: &[i32], max: i32) {
    for t in 1..=max {
        if keys.contains(&t) { println!("{}: key at {} used: {}", prefix, t, f.responder(game, &Event::KeyDown(32))); }
        let b = if press.contains(&t) { 2 } else { 0 };
        for p in game.players.iter_mut() { p.cmd.buttons = b; }
        f.ticker(game);
        if f.take_wipe() { println!("{}: wipe at tic {}", prefix, t); }
        if game.gameaction != crate::game::GameAction::Nothing { println!("{}: action {:?} at {}", prefix, game.gameaction, t); game.gameaction = crate::game::GameAction::Nothing; }
        if shots.contains(&t) {
            f.drawer(game, video);
            ctx.shot(game, video, &format!("{}_{:04}", prefix, t));
        }
    }
}

fn test_finale(ctx: &Ctx, iwad_dir: &str) {
    let path = format!("{}/freedoom1.wad", iwad_dir);
    let mut game = make_game(&path, Edition::Retail, GameVersion::Ultimate);
    let mut video = Video::new();
    let mut f = Finale::new();
    for ep in 1..=4 {
        game.gameepisode = ep;
        f.start(&mut game);
        let len = game.info.text(&format!("finale E{}", ep)).len() as i32;
        let end = len * 3 + 251;
        let mut shots = vec![12, 13, 300, end - 1, end + 1];
        if ep == 3 { shots.extend([end + 230, end + 600, end + 1135, end + 1185, end + 1215]); }
        run_finale(ctx, &mut game, &mut f, &mut video, &format!("fin_e{}", ep), &shots, &[], &[], end + 1220);
    }
    let path2 = format!("{}/freedoom2.wad", iwad_dir);
    let mut game = make_game(&path2, Edition::Commercial, GameVersion::V1_9);
    game.gamemap = 6;
    f.start(&mut game);
    run_finale(ctx, &mut game, &mut f, &mut video, "fin_d2m6", &[400], &[40, 600], &[], 700);
    game.gamemap = 30;
    f.start(&mut game);
    let shots: Vec<i32> = (0..40).map(|i| 210 + i * 37).collect();
    run_finale(ctx, &mut game, &mut f, &mut video, "fin_cast", &shots, &[200], &[400, 700], 1700);
    game.gamemap = 30;
    f.start(&mut game);
    let keys: Vec<i32> = (0..18).map(|i| 100 + i * 120).collect();
    let shots: Vec<i32> = (0..18).map(|i| 95 + i * 120).collect();
    run_finale(ctx, &mut game, &mut f, &mut video, "fin_all", &shots, &[60], &keys, 18 * 120 + 100);
}

pub fn ui2_test_main(args: &[String]) {
    let iwad_dir = args.get(0).cloned().unwrap_or_else(|| format!("{}/spec/iwads", std::env::var("HOME").unwrap_or_default()));
    let out = args.get(1).cloned().unwrap_or_else(|| "out/ui2".into());
    std::fs::create_dir_all(&out).unwrap();
    let ctx = Ctx { out };
    test_menus(&ctx, &iwad_dir);
    test_intermission(&ctx, &iwad_dir);
    test_finale(&ctx, &iwad_dir);
}
