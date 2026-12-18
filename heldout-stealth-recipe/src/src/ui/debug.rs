//! Hidden test hook: `doom-rs -uitest [outdir] [iwaddir]`. Builds games on the Freedoom maps, runs the status bar,
//! messages and automap, checks the visibility meter pixel by pixel, and writes PNG pictures.
use std::sync::Arc;

use crate::event::*;
use crate::game::level::{Map, ML_MAPPED};

use crate::game::types::*;
use crate::game::{Edition, Game, GameState, GameVersion, Level};
use crate::ui::statusbar::meter_value;
use crate::ui::{Automap, Hud, StatusBar};
use crate::video::{Video, SCREENWIDTH};

// ---------- PNG ----------

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for n in 0..256u32 {
        let mut c = n;
        for _ in 0..8 { c = if c & 1 != 0 { 0xEDB88320 ^ (c >> 1) } else { c >> 1 }; }
        table[n as usize] = c;
    }
    let mut c = 0xFFFF_FFFFu32;
    for &b in data { c = table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8); }
    c ^ 0xFFFF_FFFF
}

fn adler32(data: &[u8]) -> u32 {
    let (mut a, mut b) = (1u32, 0u32);
    for &d in data { a = (a + d as u32) % 65521; b = (b + a) % 65521; }
    (b << 16) | a
}

fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut c = kind.to_vec();
    c.extend_from_slice(data);
    out.extend_from_slice(&c);
    out.extend_from_slice(&crc32(&c).to_be_bytes());
}

/// Writes an RGB PNG (zlib with stored blocks).
pub fn write_png(path: &str, w: usize, h: usize, rgb: &[u8]) {
    let mut raw = Vec::with_capacity((w * 3 + 1) * h);
    for y in 0..h { raw.push(0); raw.extend_from_slice(&rgb[y * w * 3..(y + 1) * w * 3]); }
    let mut z = vec![0x78, 0x01];
    let mut chunks = raw.chunks(65535).peekable();
    while let Some(c) = chunks.next() {
        z.push(if chunks.peek().is_none() { 1 } else { 0 });
        z.extend_from_slice(&(c.len() as u16).to_le_bytes());
        z.extend_from_slice(&(!(c.len() as u16)).to_le_bytes());
        z.extend_from_slice(c);
    }
    z.extend_from_slice(&adler32(&raw).to_be_bytes());
    let mut out = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(w as u32).to_be_bytes());
    ihdr.extend_from_slice(&(h as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]);
    chunk(&mut out, b"IHDR", &ihdr);
    chunk(&mut out, b"IDAT", &z);
    chunk(&mut out, b"IEND", &[]);
    std::fs::write(path, out).unwrap_or_else(|e| crate::fatal(&format!("can't write {}: {}", path, e)));
}

/// Writes rows y0..y1 of a 320-wide paletted screen, scaled up by `scale`, through palette `pal` of PLAYPAL.
fn save(out: &str, name: &str, game: &Game, screen: &[u8], pal: usize, y0: usize, y1: usize, scale: usize) {
    let playpal = game.wad.lump("PLAYPAL");
    let p = &playpal[pal * 768..pal * 768 + 768];
    let w = SCREENWIDTH * scale;
    let h = (y1 - y0) * scale;
    let mut rgb = vec![0u8; w * h * 3];
    for y in 0..h {
        for x in 0..w {
            let c = screen[(y0 + y / scale) * SCREENWIDTH + x / scale] as usize;
            rgb[(y * w + x) * 3..(y * w + x) * 3 + 3].copy_from_slice(&p[c * 3..c * 3 + 3]);
        }
    }
    let path = format!("{}/{}.png", out, name);
    write_png(&path, w, h, &rgb);
    println!("wrote {}", path);
}

// ---------- game setup ----------

fn make_game(iwad: &str, edition: Edition, mapname: &str, episode: i32, mapnum: i32) -> Game {
    let mut wad = crate::wad::Wad::new();
    wad.add_file(iwad).unwrap_or_else(|e| crate::fatal(&e));
    let assets = crate::assets::Assets::load(&wad);
    let map = Map::load(&wad, mapname, &crate::assets::Resolver { assets: &assets, wad: &wad });
    let mut game = Game::new(Arc::new(wad), Arc::new(assets), edition, GameVersion::V1_9);
    game.gamestate = GameState::Level;
    game.gameepisode = episode;
    game.gamemap = mapnum;
    game.level = Some(Level::new(map));
    // objects for every map thing, linked into their sectors' lists (newest first, like chapter 04)
    let things = game.lvl().map.things.clone();
    for t in things.iter() {
        let x = (t.x as i32) << 16; let y = (t.y as i32) << 16;
        let lvl = game.lvl_mut();
        let ss = lvl.map.point_in_subsector(x, y);
        let sec = lvl.map.subsectors[ss].sector;
        let id = lvl.mobjs.len() as u32;
        let angle = ((t.angle as i32 / 45) as u32).wrapping_mul(crate::fixed::ANG45);
        let m = Mobj { x, y, angle, subsector: ss, health: 100, typ: 0, snext: lvl.map.sectors[sec].thinglist, ..Default::default() };
        lvl.mobjs.push(m);
        lvl.map.sectors[sec].thinglist = Some(id);
        if t.typ == 1 {
            game.players[0].mo = Some(id);
            game.lvl_mut().mobjs[id as usize].player = Some(0);
        }
    }
    let p = &mut game.players[0];
    p.playerstate = PST_LIVE;
    p.health = 100;
    p.readyweapon = WP_PISTOL;
    p.pendingweapon = WP_NOCHANGE;
    p.weaponowned[WP_FIST as usize] = true;
    p.weaponowned[WP_PISTOL as usize] = true;
    p.ammo = [50, 0, 0, 0];
    p.maxammo = [200, 50, 300, 50];
    game
}

fn body_mut(game: &mut Game) -> &mut Mobj {
    let id = game.players[game.consoleplayer].mo.unwrap() as usize;
    &mut game.lvl_mut().mobjs[id]
}

/// Puts the body into a subsector of a sector with the given light (the nearest light found).
fn move_to_light(game: &mut Game, light: i32) -> i32 {
    let map = &game.lvl().map;
    let mut best = (i32::MAX, 0usize);
    for (i, ss) in map.subsectors.iter().enumerate() {
        let l = map.sectors[ss.sector].lightlevel as i32;
        if (l - light).abs() < best.0 { best = ((l - light).abs(), i); }
    }
    let ss = best.1;
    let sec = map.subsectors[ss].sector;
    // force the exact light for the test
    game.lvl_mut().map.sectors[sec].lightlevel = light as i16;
    body_mut(game).subsector = ss;
    light
}

fn check_meter(screen: &[u8], v: i32) -> Result<(), String> {
    for y in 191..=196 {
        for x in 106..=141 {
            let c = screen[y * SCREENWIDTH + x];
            let k = (x as i32 - 106) / 2 + 1;
            let seg = (192..=195).contains(&y) && (x - 106) % 2 == 0;
            let want = if !seg { 0 } else if k <= v { if k <= 4 { 112 } else if k <= 10 { 231 } else { 176 } } else { 100 };
            if c != want { return Err(format!("meter pixel ({}, {}) is {} want {} (v={})", x, y, c, want, v)); }
        }
    }
    Ok(())
}

fn key(game: &mut Game, hud: &mut Hud, am: &mut Automap, k: i32) {
    let ev = Event::KeyDown(k);
    if !hud.responder(game, &ev) { am.responder(game, &ev); }
    let ev = Event::KeyUp(k);
    if !hud.responder(game, &ev) { am.responder(game, &ev); }
}

struct Ui { sb: StatusBar, hud: Hud, am: Automap, video: Video, pal: usize }

impl Ui {
    fn new(game: &mut Game) -> Ui {
        let wad = game.wad.clone();
        let mut ui = Ui { sb: StatusBar::new(&wad, 0), hud: Hud::new(&wad, game), am: Automap::new(&wad), video: Video::new(), pal: 0 };
        ui.sb.start(game);
        ui.hud.start(game);
        ui
    }
    fn tic(&mut self, game: &mut Game) {
        let before = game.rng.rnd;
        self.sb.ticker(game);
        assert_eq!((before + 1) & 0xff, game.rng.rnd, "status bar ticker must make exactly one display draw");
        self.am.ticker(game);
        self.hud.ticker(game);
        let n = self.am.take_cheat_feeds();
        if n > 0 { println!("  (cheats get {} key(s) 0)", n); }
        game.gametic += 1;
        if let Some(l) = game.level.as_mut() { l.leveltime += 1; }
    }
    /// One level picture in the order of 10 §0.4 step 4 (no 3D view here: the view area is left as is).
    fn draw(&mut self, game: &Game, fullscreen: bool, refresh: bool) {
        let am_open = self.am.is_active();
        if am_open { self.am.drawer(game, &mut self.video.screens[0]); }
        let r = refresh || self.am.take_bar_refresh();
        if let Some(p) = self.sb.drawer(game, &mut self.video, fullscreen, am_open, r) { self.pal = p; }
        self.hud.drawer(&mut self.video.screens[0], am_open);
    }
}

fn expect(cond: bool, what: &str, fails: &mut u32) {
    if cond { println!("  ok   {}", what); } else { println!("  FAIL {}", what); *fails += 1; }
}

pub fn ui_test_main(args: &[String]) {
    let out = args.first().cloned().unwrap_or_else(|| "uitest_out".to_string());
    let home = std::env::var("HOME").unwrap_or_default();
    let iwaddir = args.get(1).cloned().unwrap_or_else(|| format!("{}/spec/iwads", home));
    std::fs::create_dir_all(&out).ok();
    let mut fails = 0;
    test_doom1(&out, &format!("{}/freedoom1.wad", iwaddir), &mut fails);
    test_doom2(&out, &format!("{}/freedoom2.wad", iwaddir), &mut fails);
    if fails > 0 { println!("{} FAILURES", fails); std::process::exit(1); }
    println!("all ui tests passed");
}

fn test_doom1(out: &str, iwad: &str, fails: &mut u32) {
    println!("== freedoom1 E1M1");
    let mut game = make_game(iwad, Edition::Retail, "E1M1", 1, 1);
    let mut ui = Ui::new(&mut game);

    // first picture: complete drawing
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    let v = game.visibility(0);
    let ss = body_mut(&mut game).subsector;
    println!("  start sector light {} -> v = {}", game.lvl().map.sectors[game.lvl().map.subsectors[ss].sector].lightlevel, v);
    expect(check_meter(&ui.video.screens[0], v).is_ok(), "meter at start", fails);
    save(out, "d1_bar_start", &game, &ui.video.screens[0], ui.pal, 168, 200, 4);

    // lots of things: diff drawing
    {
        let p = &mut game.players[0];
        p.health = 57; p.armorpoints = 120; p.armortype = 2;
        p.ammo = [123, 7, 250, 3]; p.backpack = true; p.maxammo = [400, 100, 600, 100];
        p.weaponowned[WP_SHOTGUN as usize] = true; p.weaponowned[WP_CHAINGUN as usize] = true; p.weaponowned[WP_BFG as usize] = true;
        p.readyweapon = WP_CHAINGUN;
        p.cards = [true, true, true, false, true, false];
        p.bonuscount = 6;
    }
    ui.tic(&mut game);
    expect(ui.sb.face_index() == 16 + 6, &format!("grin on new weapon with pain 2 (face {})", ui.sb.face_index()), fails);
    ui.draw(&game, false, false);
    expect(ui.pal == 10, &format!("pickup palette 10 (got {})", ui.pal), fails);
    save(out, "d1_bar_values", &game, &ui.video.screens[0], 0, 168, 200, 4);

    // visibility cases
    let cases: [(&str, i32, i32, bool, bool, bool); 9] = [
        ("dark_still", 0, 0, false, false, false),
        ("dark_moving", 0, 0, true, false, false),
        ("light96_still", 96, 0, false, false, false),
        ("light160_moving", 160, 0, true, false, false),
        ("mid_still", 144, 0, false, false, false),
        ("bright_moving_flash", 255, 1, true, false, false),
        ("bright_flash2", 255, 2, false, false, false),
        ("bright_shadowed", 255, 0, false, true, false),
        ("dead", 255, 0, false, false, true),
    ];
    game.players[0].bonuscount = 0;
    for (name, light, e, moving, shadow, dead) in cases {
        let l = move_to_light(&mut game, light);
        let p = &mut game.players[0];
        p.extralight = e;
        p.cmd.forwardmove = if moving { 25 } else { 0 };
        p.health = if dead { 0 } else { 57 };
        p.playerstate = if dead { PST_DEAD } else { PST_LIVE };
        let b = body_mut(&mut game);
        if shadow { b.flags |= crate::tables::MF_SHADOWED; } else { b.flags &= !crate::tables::MF_SHADOWED; }
        ui.tic(&mut game);
        ui.draw(&game, false, false);
        let v = meter_value(&game);
        let want = if dead { 0 } else { (l.clamp(0, 255) / 16 + 8 * e + if moving { 3 } else { 0 } - if shadow { 6 } else { 0 }).clamp(0, 18) };
        expect(v == want, &format!("{}: light {} -> v {} (want {})", name, l, v, want), fails);
        expect(check_meter(&ui.video.screens[0], v).is_ok(), &format!("{}: meter pixels", name), fails);
        save(out, &format!("d1_meter_{}", name), &game, &ui.video.screens[0], 0, 168, 200, 4);
    }
    expect(ui.sb.face_index() == 41, "dead face", fails);
    {
        let p = &mut game.players[0];
        p.health = 57; p.playerstate = PST_LIVE; p.extralight = 0; p.cmd.forwardmove = 0;
    }
    // full-screen view without automap: nothing drawn (meter neither)
    {
        let mut snap = ui.video.screens[0].clone();
        for px in snap[168 * 320..].iter_mut() { *px = 5; }
        ui.video.screens[0].copy_from_slice(&snap);
        ui.tic(&mut game);
        ui.draw(&game, true, false);
        expect(ui.video.screens[0][168 * 320..].iter().all(|&c| c == 5), "full screen: bar and meter not drawn", fails);
    }

    // face: attacked from different directions
    {
        let bid = game.players[0].mo.unwrap();
        let (bx, by) = { let b = &game.lvl().mobjs[bid as usize]; (b.x, b.y) };
        body_mut(&mut game).angle = 0;
        let att = game.lvl().mobjs.len() as u32;
        game.lvl_mut().mobjs.push(Mobj { x: bx + (200 << 16), y: by, ..Default::default() });
        // let the straight face and fire count settle
        for (dx, dy, want, name) in [(0, 200, 4usize, "attacker left -> turned B (stftl)"), (0, -200, 3, "attacker right -> turned A (stftr)"),
            (200, 1, 7, "attacker ahead (slightly left) -> rage"), (200, -1, 3, "attacker ahead (slightly right) -> turned A (wrap)")] {
            for _ in 0..40 { game.players[0].damagecount = 0; ui.tic(&mut game); }
            {
                let a = &mut game.lvl_mut().mobjs[att as usize];
                a.x = bx + (dx << 16); a.y = by + (dy << 16);
            }
            game.players[0].attacker = Some(att);
            game.players[0].damagecount = 10;
            ui.tic(&mut game);
            let f = ui.sb.face_index();
            expect(f == 16 + want, &format!("{} (face {})", name, f), fails);
        }
        game.players[0].damagecount = 0;
        game.players[0].attacker = None;
        ui.draw(&game, false, false);
        expect(ui.pal == 0, &format!("palette back to 0 after flash ends (got {})", ui.pal), fails);
        game.players[0].damagecount = 30;
        ui.draw(&game, false, false);
        expect(ui.pal == 5, &format!("red palette 5 for damage 30 (got {})", ui.pal), fails);
        game.players[0].damagecount = 0;
        game.players[0].powers[PW_IRONFEET] = 200;
        ui.draw(&game, false, false);
        expect(ui.pal == 13, "radiation suit palette 13", fails);
        game.players[0].powers[PW_IRONFEET] = 0;
        game.players[0].cheats |= CF_GODMODE;
        for _ in 0..40 { ui.tic(&mut game); }
        expect(ui.sb.face_index() == 40, "god face", fails);
        game.players[0].cheats = 0;
        for _ in 0..3 { ui.tic(&mut game); }
        ui.draw(&game, false, false);
        save(out, "d1_bar_after_faces", &game, &ui.video.screens[0], 0, 168, 200, 4);
    }

    // message
    game.players[0].message = Some(game.info.text("pickup shotgun").to_string());
    ui.tic(&mut game);
    ui.video.screens[0][..168 * 320].fill(4);
    ui.draw(&game, false, false);
    save(out, "d1_message", &game, &ui.video.screens[0], 0, 0, 200, 3);
    expect(ui.hud.message_shown(), "message shown", fails);
    for _ in 0..139 { ui.tic(&mut game); }
    expect(ui.hud.message_shown(), "message still on 139 tics later", fails);
    ui.tic(&mut game);
    expect(!ui.hud.message_shown(), "message off 140 tics later", fails);

    // automap
    {
        // mark the lines near the player as seen
        let (bx, by) = { let b = body_mut(&mut game); (b.x, b.y) };
        let lvl = game.lvl_mut();
        let verts = lvl.map.vertexes.clone();
        for l in lvl.map.lines.iter_mut() {
            let v = verts[l.v1];
            if ((v.x - bx) >> 16).abs() < 900 && ((v.y - by) >> 16).abs() < 900 { l.flags |= ML_MAPPED; }
        }
    }
    move_to_light(&mut game, 160);
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_TAB);
    expect(ui.am.is_active() && !game.viewactive, "Tab opens the automap", fails);
    ui.tic(&mut game);
    ui.draw(&game, true, false);
    expect(check_meter(&ui.video.screens[0], meter_value(&game)).is_ok(), "meter with automap over full screen", fails);
    save(out, "d1_automap", &game, &ui.video.screens[0], 0, 0, 200, 3);
    for k in [b'i', b'd', b'd', b't'] { key(&mut game, &mut ui.hud, &mut ui.am, k as i32); }
    expect(ui.am.cheating == 1, "iddt -> all lines", fails);
    key(&mut game, &mut ui.hud, &mut ui.am, b'g' as i32);
    // zoom out a bit
    ui.am.responder(&mut game, &Event::KeyDown(KEY_MINUS));
    for _ in 0..20 { ui.tic(&mut game); }
    ui.am.responder(&mut game, &Event::KeyUp(KEY_MINUS));
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    save(out, "d1_automap_iddt1_grid", &game, &ui.video.screens[0], 0, 0, 200, 3);
    for k in [b'i', b'd', b'd', b't'] { key(&mut game, &mut ui.hud, &mut ui.am, k as i32); }
    expect(ui.am.cheating == 2, "iddt again -> things", fails);
    key(&mut game, &mut ui.hud, &mut ui.am, b'g' as i32);
    key(&mut game, &mut ui.hud, &mut ui.am, b'm' as i32);
    key(&mut game, &mut ui.hud, &mut ui.am, b'f' as i32);
    expect(!ui.am.followplayer, "f switches follow off", fails);
    ui.am.responder(&mut game, &Event::KeyDown(KEY_RIGHTARROW));
    for _ in 0..30 { ui.tic(&mut game); }
    ui.am.responder(&mut game, &Event::KeyUp(KEY_RIGHTARROW));
    key(&mut game, &mut ui.hud, &mut ui.am, b'm' as i32);
    ui.am.responder(&mut game, &Event::KeyDown(KEY_EQUALS));
    for _ in 0..25 { ui.tic(&mut game); }
    ui.am.responder(&mut game, &Event::KeyUp(KEY_EQUALS));
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    save(out, "d1_automap_iddt2_marks", &game, &ui.video.screens[0], 0, 0, 200, 3);
    key(&mut game, &mut ui.hud, &mut ui.am, b'0' as i32);
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    save(out, "d1_automap_overview", &game, &ui.video.screens[0], 0, 0, 200, 3);
    for k in [b'i', b'd', b'd', b't'] { key(&mut game, &mut ui.hud, &mut ui.am, k as i32); }
    expect(ui.am.cheating == 0, "iddt third time -> normal", fails);
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_TAB);
    expect(!ui.am.is_active() && game.viewactive && !ui.am.bigstate, "Tab closes the automap", fails);
    expect(ui.am.take_cheat_feeds() == 1, "closing feeds the cheats one key 0", fails);

    // allmap power, not seen lines in gray
    game.players[0].powers[PW_ALLMAP] = 1;
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_TAB);
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    save(out, "d1_automap_allmap", &game, &ui.video.screens[0], 0, 0, 200, 3);
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_TAB);

    // network game: chat and deathmatch bar
    game.netgame = true;
    game.playeringame = [true, true, true, false];
    game.players[1] = game.players[0].clone();
    game.players[1].mo = None;
    key(&mut game, &mut ui.hud, &mut ui.am, b't' as i32);
    expect(ui.hud.chat_open(), "t opens chat", fails);
    ui.hud.responder(&mut game, &Event::KeyDown(KEY_RSHIFT));
    key(&mut game, &mut ui.hud, &mut ui.am, b'1' as i32);
    ui.hud.responder(&mut game, &Event::KeyUp(KEY_RSHIFT));
    for c in "hi there, all".bytes() { key(&mut game, &mut ui.hud, &mut ui.am, c as i32); }
    ui.tic(&mut game);
    ui.video.screens[0][..168 * 320].fill(4);
    ui.draw(&game, false, false);
    save(out, "d1_chat_typing", &game, &ui.video.screens[0], 0, 0, 40, 3);
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_ENTER);
    let mut sent = Vec::new();
    loop { let c = ui.hud.dequeue_chat_char(); if c == 0 { break; } sent.push(c); }
    println!("  queued chat: {:?}", String::from_utf8_lossy(&sent));
    expect(sent.first() == Some(&5) && sent.last() == Some(&13), "queue starts with address 5, ends with Enter", fails);
    // player 1 sends the same letters to us
    for &c in &sent { game.players[1].cmd.chatchar = c; ui.tic(&mut game); }
    ui.video.screens[0][..168 * 320].fill(4);
    ui.draw(&game, false, false);
    save(out, "d1_chat_received", &game, &ui.video.screens[0], 0, 0, 40, 3);

    // deathmatch bar with frags and face background
    game.deathmatch = 1;
    game.players[0].frags = [3, 7, 5, 0];
    ui.sb.start(&game);
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    expect(check_meter(&ui.video.screens[0], meter_value(&game)).is_ok(), "meter in deathmatch", fails);
    save(out, "d1_bar_deathmatch", &game, &ui.video.screens[0], 0, 168, 200, 4);
    game.deathmatch = 0;

    // border strips behind texts (10 §0.5): view 224x112 at (48, 28)
    for low in [false, true] {
        let mut bg = vec![0u8; 320 * 200];
        for (i, px) in bg.iter_mut().enumerate() { *px = if (i / 320 / 4 + i % 320 / 4) % 2 == 0 { 100 } else { 104 }; }
        let mut scr = vec![4u8; 320 * 200];
        ui.hud.restore_text_strips(&mut scr, &bg, 48, 10, 224, 112, low);
        save(out, &format!("d1_strips_{}", if low { "low" } else { "high" }), &game, &scr, 0, 0, 40, 3);
        let row12 = 12 * 320;
        let ok = scr[row12..row12 + 48] == bg[row12..row12 + 48]
            && if low { scr[row12 + 160..row12 + 208] == bg[row12 + 160..row12 + 208] && scr[row12 + 272] == 4 }
               else { scr[row12 + 272..row12 + 320] == bg[row12 + 272..row12 + 320] && scr[row12 + 160] == 4 };
        expect(ok && scr[..320 * 10] == bg[..320 * 10] && scr[16 * 320] == 4, &format!("restore strips (low detail {})", low), fails);
    }
}

fn test_doom2(out: &str, iwad: &str, fails: &mut u32) {
    println!("== freedoom2 MAP01");
    let mut game = make_game(iwad, Edition::Commercial, "MAP01", 1, 1);
    let mut ui = Ui::new(&mut game);
    {
        let p = &mut game.players[0];
        p.weaponowned[WP_SUPERSHOTGUN as usize] = true; p.weaponowned[WP_SHOTGUN as usize] = true;
        p.readyweapon = WP_FIST; p.armorpoints = 0; p.health = 15;
        p.cards[5] = true; p.cards[2] = true;
    }
    for l in game.lvl_mut().map.lines.iter_mut() { l.flags |= ML_MAPPED; }
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_TAB);
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    expect(check_meter(&ui.video.screens[0], meter_value(&game)).is_ok(), "meter doom2", fails);
    save(out, "d2_automap", &game, &ui.video.screens[0], 0, 0, 200, 3);
    // menu-like overwrite and partial redraw: only changed parts are drawn
    key(&mut game, &mut ui.hud, &mut ui.am, KEY_TAB);
    ui.video.screens[0][168 * 320..].fill(200);
    ui.tic(&mut game);
    ui.draw(&game, false, false);
    save(out, "d2_bar_partial", &game, &ui.video.screens[0], 0, 168, 200, 4);
    ui.draw(&game, false, true);
    save(out, "d2_bar_complete_with_holes", &game, &ui.video.screens[0], 0, 168, 200, 4);
}
