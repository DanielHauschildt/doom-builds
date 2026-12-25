//! Composes a game frame: chase camera, kart looks, HUD, results, text
//! screens and the automap.

use super::draw::*;
use super::view::{Camera, KartLook, ViewRenderer};
use super::Frame;
use crate::assets::Assets;
use crate::fixed::*;
use crate::game::kart::*;
use crate::game::world::World;
use crate::game::{Game, GameState};
use crate::info::FF_FULLBRIGHT;

/// Smoothed third-person camera behind the player's kart.
#[derive(Clone)]
pub struct ChaseCam {
    pub angle: f64, // radians
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub init: bool,
    pub look_back: bool,
    pub dist: f64,
    pub height: f64,
    pub follow: usize,
}

impl ChaseCam {
    pub fn new() -> ChaseCam {
        ChaseCam { angle: 0.0, x: 0.0, y: 0.0, z: 0.0, init: false, look_back: false, dist: 112.0, height: 58.0, follow: 0 }
    }

    pub fn update(&mut self, w: &mut World, race: &Race, k: usize) {
        let kart = &race.karts[k];
        let m = w.m(kart.mobj);
        let (kx, ky, kz) = (m.x as f64 / 65536.0, m.y as f64 / 65536.0, m.z as f64 / 65536.0);
        let heading = m.angle as f64 / 4294967296.0 * std::f64::consts::TAU;
        // follow the heading, but not the spin of a spun-out kart
        let target = if kart.spin > 0 { self.angle } else { heading };
        if !self.init {
            self.angle = target;
            self.init = true;
        }
        let mut d = target - self.angle;
        while d > std::f64::consts::PI {
            d -= std::f64::consts::TAU;
        }
        while d < -std::f64::consts::PI {
            d += std::f64::consts::TAU;
        }
        let rate = if kart.drift != 0 { 0.10 } else { 0.18 };
        self.angle += d * rate;
        // teleports snap the camera
        if d.abs() > 2.0 && kart.spin == 0 {
            self.angle = target;
        }
        let ang = if self.look_back { self.angle + std::f64::consts::PI } else { self.angle };
        let want_x = kx - ang.cos() * self.dist;
        let want_y = ky - ang.sin() * self.dist;
        let want_z = kz + self.height;
        // keep the camera inside the level
        let fx = |v: f64| (v * 65536.0) as Fixed;
        let (sx, sy) = (fx(kx), fx(ky));
        let zlo = fx(kz + 24.0);
        let zhi = fx(want_z);
        let (mut cx, mut cy) = (want_x, want_y);
        if let Some((_, t)) = w.first_blocking_line(sx, sy, fx(want_x), fx(want_y), zlo.min(zhi), zlo.max(zhi)) {
            let t = (t - 10.0 / self.dist).max(0.0);
            cx = kx + (want_x - kx) * t;
            cy = ky + (want_y - ky) * t;
        }
        let sec = w.level.sector_at(fx(cx), fx(cy));
        let s = &w.level.sectors[sec];
        let floor = s.floorheight as f64 / 65536.0;
        let ceil = s.ceilingheight as f64 / 65536.0;
        let mut cz = want_z;
        if cz > ceil - 6.0 {
            cz = ceil - 6.0;
        }
        if cz < floor + 6.0 {
            cz = floor + 6.0;
        }
        if !self.x.is_finite() || (self.x == 0.0 && self.y == 0.0) {
            self.z = cz;
        }
        self.x = cx;
        self.y = cy;
        // smooth vertical motion a little (stairs, lifts)
        self.z += (cz - self.z) * 0.5;
        if (self.z - cz).abs() > 64.0 {
            self.z = cz;
        }
        self.z = self.z.clamp(floor + 4.0, ceil - 4.0);
    }

    pub fn camera(&self, w: &World, race: &Race, k: usize, vr: &ViewRenderer) -> Camera {
        let m = w.m(race.karts[k].mobj);
        let kz = m.z as f64 / 65536.0;
        let ang = if self.look_back { self.angle + std::f64::consts::PI } else { self.angle };
        // aim a little above the kart, some way ahead of it
        let horiz = self.dist + 140.0;
        let drop = self.z - (kz + 18.0);
        let pitch = (drop / horiz) * vr.h as f64 * 0.8;
        let mut a = ang / std::f64::consts::TAU;
        a -= a.floor();
        Camera {
            x: self.x as f32,
            y: self.y as f32,
            z: self.z as f32,
            angle: (a * 4294967296.0) as u32,
            pitch: pitch.clamp(0.0, vr.h as f64 * 0.3) as f32,
            extralight: 0,
            hide: None,
        }
    }
}

pub fn kart_looks(w: &World, race: &Race, assets: &Assets) -> Vec<KartLook> {
    let info = &w.info;
    race.karts
        .iter()
        .map(|k| {
            let def = &RACERS[k.racer];
            let m = w.m(k.mobj);
            let sprite = info.sprite(def.sprite);
            let has = |f: u8| assets.sprites.get(sprite).and_then(|fr| fr.get((f - b'A') as usize)).map_or(false, |x| x.present);
            let mut frame = 0i32;
            if k.spin > 0 && has(def.pain_frame) {
                frame = (def.pain_frame - b'A') as i32;
            } else if k.attack_tics > 0 && has(def.attack_frame) {
                frame = (def.attack_frame - b'A') as i32;
                if def.bright_attack {
                    frame |= FF_FULLBRIGHT;
                }
            } else if def.sprite == "SKUL" || def.sprite == "HEAD" {
                frame = ((w.leveltime / 6) % 2) as i32;
                if def.sprite == "SKUL" {
                    frame |= FF_FULLBRIGHT;
                }
            }
            let mut body = m.angle;
            if k.spin > 0 {
                let t = (k.spin_total - k.spin) as u64;
                body = body.wrapping_add(((t * 0x1_0000_0000u64 * 2 / k.spin_total.max(1) as u64) & 0xffff_ffff) as u32);
            }
            if k.drift != 0 {
                body = body.wrapping_add((k.drift * (ANG1 as i32) * 18) as u32);
            }
            let sparks = if k.drift != 0 {
                if k.drift_charge >= DRIFT_CHARGE_ORANGE {
                    2
                } else if k.drift_charge >= DRIFT_CHARGE_BLUE {
                    1
                } else {
                    0
                }
            } else {
                0
            };
            let blink = (k.immune > 0 && k.spin == 0 && (w.leveltime / 3) % 2 == 0) || k.rescue > 0 && (w.leveltime / 2) % 2 == 0;
            KartLook {
                color: def.color,
                rider_sprite: sprite,
                rider_frame: frame,
                body_angle: body,
                flame: k.boost > 0,
                sparks,
                hidden: blink,
                shadow: false,
            }
        })
        .collect()
}

fn ordinal(n: usize) -> String {
    let s = match n {
        1 => "ST",
        2 => "ND",
        3 => "RD",
        _ => "TH",
    };
    format!("{}{}", n, s)
}

pub fn fmt_time(tics: i32) -> String {
    let cs = tics * 100 / 35;
    format!("{}:{:02}.{:02}", cs / 6000, (cs / 100) % 60, cs % 100)
}

pub struct Remaps {
    pub kart: Vec<[u8; 256]>,
    pub gold: [u8; 256],
    pub gray: [u8; 256],
    pub green: [u8; 256],
}

impl Remaps {
    pub fn new(pal: &[u8; 768]) -> Remaps {
        Remaps {
            kart: super::kartgfx::KART_COLORS.iter().map(|&c| make_remap(pal, c)).collect(),
            gold: make_remap(pal, (255, 210, 60)),
            gray: make_remap(pal, (190, 190, 190)),
            green: make_remap(pal, (90, 230, 90)),
        }
    }
}

fn item_icon(item: Item) -> &'static str {
    match item {
        Item::Rocket => "ROCKA0",
        Item::Plasma => "CELLA0",
        Item::Slick => "POB1A0",
        Item::Turbo => "SOULA0",
        Item::None => "",
    }
}

pub fn draw_hud(fb: &mut Frame, gfx: &mut Gfx, assets: &Assets, game: &Game, rm: &Remaps) {
    let (w, race) = match (game.world.as_ref(), game.race.as_ref()) {
        (Some(w), Some(r)) => (w, r),
        _ => return,
    };
    let me = &race.karts[0];
    // position
    let place = me.place + 1;
    let ps = format!("{}", place);
    let pw = bignum_width(gfx, &ps) * 2.0;
    draw_bignum(fb, gfx, 6.0, 4.0, &ps, 2.0);
    draw_text_ex(fb, gfx, 8.0 + pw, 8.0, &ordinal(place)[ps.len()..], 1.0, Some(&rm.gold));
    draw_text_ex(fb, gfx, 8.0 + pw, 20.0, "/8", 1.0, Some(&rm.gray));
    // lap and time
    let lap = (me.lap + 1).min(LAPS);
    let ls = format!("LAP {}/{}", lap, LAPS);
    let lw = text_width(gfx, &ls);
    draw_text_ex(fb, gfx, 314.0 - lw, 6.0, &ls, 1.0, Some(&rm.gold));
    let t = me.finished.unwrap_or(race.time);
    let ts = fmt_time(t);
    let tw = text_width(gfx, &ts);
    draw_text(fb, gfx, 314.0 - tw, 16.0, &ts);
    if let Some(par) = game.par_time() {
        if par > 0 {
            let s = format!("PAR {}:{:02}", par / 60, par % 60);
            let sw = text_width(gfx, &s);
            draw_text_ex(fb, gfx, 314.0 - sw, 26.0, &s, 1.0, Some(&rm.gray));
        }
    }
    // item box
    shade_rect(fb, assets, 140.0, 3.0, 40.0, 32.0, 20);
    fill_rect(fb, 140.0, 3.0, 40.0, 1.0, 4);
    fill_rect(fb, 140.0, 34.0, 40.0, 1.0, 4);
    fill_rect(fb, 140.0, 3.0, 1.0, 32.0, 4);
    fill_rect(fb, 179.0, 3.0, 1.0, 32.0, 4);
    let shown = if me.roulette > 0 {
        [Item::Rocket, Item::Plasma, Item::Slick, Item::Turbo][((race.tic / 3) % 4) as usize]
    } else if me.plasma_left > 0 {
        Item::Plasma
    } else {
        me.item
    };
    if shown != Item::None {
        if let Some(p) = gfx.get(item_icon(shown)) {
            let p = p.clone();
            let sc = (26.0 / p.height.max(p.width) as f32).min(1.6);
            let cx = 160.0 - p.width as f32 * sc / 2.0 + p.leftoffset as f32 * sc;
            let cy = 19.0 - p.height as f32 * sc / 2.0 + p.topoffset as f32 * sc;
            draw_pic_ex(fb, &p, cx, cy, sc, None, false);
        }
        if me.roulette == 0 {
            let n = shown.name();
            let nw = text_width(gfx, n) * 0.5;
            draw_text_ex(fb, gfx, 160.0 - nw / 2.0, 37.0, n, 0.5, Some(&rm.gold));
        }
    }
    // standings
    // the top three, the kart just ahead of you, and you
    let mine = race.order.iter().position(|&k| k == 0).unwrap_or(0);
    let mut row = 0;
    let mut last_shown: Option<usize> = None;
    for (i, &k) in race.order.iter().enumerate() {
        if !(i < 3 || i + 1 == mine || i == mine) {
            continue;
        }
        if let Some(l) = last_shown {
            if i > l + 1 {
                draw_text_ex(fb, gfx, 6.0, 38.0 + row as f32 * 9.0 - 3.0, "...", 1.0, Some(&rm.gray));
                row += 1;
            }
        }
        last_shown = Some(i);
        let kk = &race.karts[k];
        let def = &RACERS[kk.racer];
        let y = 38.0 + row as f32 * 9.0;
        row += 1;
        let name = if k == 0 { "YOU" } else { def.name };
        let s = format!("{} {}", i + 1, name);
        let remap = &rm.kart[def.color];
        if k == 0 {
            shade_rect(fb, assets, 4.0, y - 1.0, 100.0, 9.0, 24);
        }
        draw_text_ex(fb, gfx, 6.0, y, &s, 1.0, Some(remap));
        if kk.finished.is_some() {
            draw_text_ex(fb, gfx, 118.0, y, "F", 1.0, Some(&rm.gold));
        }
    }
    // speed
    let m = w.m(me.mobj);
    let sp = approx_dist(m.momx, m.momy) as f64 / 65536.0;
    let kmh = (sp * 35.0 * 0.25) as i32; // 1 map unit ~ 1/4 m... it reads like km/h
    let ss = format!("{}", kmh);
    let sw = bignum_width(gfx, &ss);
    draw_bignum(fb, gfx, 300.0 - sw, 178.0, &ss, 1.0);
    draw_text_ex(fb, gfx, 302.0, 186.0, "KMH", 0.5, Some(&rm.gray));
    // speed bar
    let frac = (sp / 19.0).min(1.0) as f32;
    shade_rect(fb, assets, 236.0, 172.0, 80.0, 3.0, 26);
    let col = if me.boost > 0 { 208 } else { 112 };
    fill_rect(fb, 236.0, 172.0, 80.0 * frac, 3.0, col);
    // drift charge meter
    if me.drift != 0 {
        let c = me.drift_charge.min(DRIFT_CHARGE_ORANGE) as f32 / DRIFT_CHARGE_ORANGE as f32;
        let col = if me.drift_charge >= DRIFT_CHARGE_ORANGE {
            216
        } else if me.drift_charge >= DRIFT_CHARGE_BLUE {
            200
        } else {
            100
        };
        shade_rect(fb, assets, 236.0, 166.0, 80.0, 3.0, 26);
        fill_rect(fb, 236.0, 166.0, 80.0 * c, 3.0, col);
        draw_text_ex(fb, gfx, 236.0, 158.0, "DRIFT", 0.5, Some(&rm.gray));
    }
    // countdown
    if race.phase == Phase::Countdown {
        let n = 3 - race.tic / 35;
        let s = format!("{}", n.max(1));
        let wdt = bignum_width(gfx, &s) * 4.0;
        draw_bignum(fb, gfx, 160.0 - wdt / 2.0, 60.0, &s, 4.0);
        let title = game.level_title();
        draw_text_centered(fb, gfx, 140.0, &title, 1.0, Some(&rm.gold));
        draw_text_centered(fb, gfx, 152.0, "3 LAPS - FINISH IN THE TOP 3", 1.0, Some(&rm.gray));
    } else if race.time < 35 {
        draw_text_centered(fb, gfx, 60.0, "GO!", 4.0, Some(&rm.green));
    }
    // messages
    let mut my = 100.0;
    if me.wrong_way > 35 && (race.tic / 8) % 2 == 0 && me.finished.is_none() {
        draw_text_centered(fb, gfx, 70.0, "WRONG WAY", 2.0, None);
    }
    for (k, s, _) in &race.messages {
        if *k == 0 {
            let sc = if s.contains("LAP") { 2.0 } else { 1.0 };
            draw_text_centered(fb, gfx, my, s, sc, Some(&rm.gold));
            my += 10.0 * sc + 2.0;
        }
    }
    if let Some(_t) = me.finished {
        let pos = race.finish_order.iter().position(|&x| x == 0).map(|p| p + 1).unwrap_or(place);
        let s = format!("FINISHED {}!", ordinal(pos));
        draw_text_centered(fb, gfx, 56.0, &s, 2.0, Some(if pos <= QUALIFY_PLACES { &rm.green } else { &rm.kart[1] }));
    }
}

pub fn draw_results(fb: &mut Frame, gfx: &mut Gfx, assets: &Assets, game: &Game, rm: &Remaps, tics: i32) {
    shade_all(fb, assets, 22);
    let race = match game.race.as_ref() {
        Some(r) => r,
        None => return,
    };
    draw_text_centered(fb, gfx, 8.0, &game.level_title(), 1.0, Some(&rm.gold));
    draw_text_centered(fb, gfx, 20.0, "RACE RESULTS", 2.0, None);
    draw_text_ex(fb, gfx, 30.0, 44.0, "POS  RACER", 1.0, Some(&rm.gray));
    draw_text_ex(fb, gfx, 170.0, 44.0, "TIME", 1.0, Some(&rm.gray));
    draw_text_ex(fb, gfx, 228.0, 44.0, "PTS", 1.0, Some(&rm.gray));
    draw_text_ex(fb, gfx, 262.0, 44.0, "TOTAL", 1.0, Some(&rm.gray));
    let rows = ((tics / 4) as usize + 1).min(game.results.len());
    for (i, &k) in game.results.iter().take(rows).enumerate() {
        let kk = &race.karts[k];
        let def = &RACERS[kk.racer];
        let y = 56.0 + i as f32 * 13.0;
        if k == 0 {
            shade_rect(fb, assets, 24.0, y - 2.0, 276.0, 12.0, 12);
        }
        let name = if k == 0 { "YOU".to_string() } else { def.name.to_string() };
        draw_text_ex(fb, gfx, 30.0, y, &format!("{}", i + 1), 1.0, Some(&rm.gold));
        draw_text_ex(fb, gfx, 52.0, y, &name, 1.0, Some(&rm.kart[def.color]));
        let ts = match kk.finished {
            Some(t) => fmt_time(t),
            None => "--:--.--".into(),
        };
        draw_text(fb, gfx, 170.0, y, &ts);
        draw_text(fb, gfx, 230.0, y, &format!("+{}", game.awarded[k]));
        draw_text(fb, gfx, 270.0, y, &format!("{}", game.points[k]));
    }
    if tics > 40 {
        let (s, r) = if game.qualified { ("QUALIFIED! PRESS FIRE TO GO ON", &rm.green) } else { ("ONLY THE TOP 3 GO ON. PRESS FIRE TO RETRY", &rm.kart[1]) };
        if (tics / 10) % 2 == 0 {
            draw_text_centered(fb, gfx, 168.0, s, 1.0, Some(r));
        }
        let me = &race.karts[0];
        if !me.lap_times.is_empty() {
            let best = me.lap_times.iter().copied().min().unwrap_or(0);
            draw_text_centered(fb, gfx, 182.0, &format!("YOUR BEST LAP {}   HITS {}   SPUN {}", fmt_time(best), me.hits_dealt, me.hits_taken), 1.0, Some(&rm.gray));
        }
    }
}

pub fn draw_text_screen(fb: &mut Frame, gfx: &mut Gfx, assets: &Assets, text: &str, flat: &str, tics: i32) {
    fill_flat(fb, assets, flat);
    let n = ((tics - 10).max(0) / 3) as usize;
    let shown: String = text.chars().take(n).collect();
    draw_text(fb, gfx, 10.0, 10.0, &shown);
}

pub fn draw_game(fb: &mut Frame, vr: &mut ViewRenderer, gfx: &mut Gfx, assets: &Assets, game: &Game, cam: &ChaseCam, rm: &Remaps) {
    match &game.state {
        GameState::Text { text, flat, tics, .. } => {
            draw_text_screen(fb, gfx, assets, text, flat, *tics);
            return;
        }
        GameState::Done => {
            for p in fb.pixels.iter_mut() {
                *p = 0;
            }
            return;
        }
        _ => {}
    }
    let (w, race) = match (game.world.as_ref(), game.race.as_ref()) {
        (Some(w), Some(r)) => (w, r),
        _ => return,
    };
    let mut looks = kart_looks(w, race, assets);
    let camera = cam.camera(w, race, cam.follow, vr);
    // karts between the camera and the followed kart become see-through
    {
        let fm = w.m(race.karts[cam.follow].mobj);
        let d_follow = ((fm.x as f64 / 65536.0 - cam.x).powi(2) + (fm.y as f64 / 65536.0 - cam.y).powi(2)).sqrt();
        for (k, kk) in race.karts.iter().enumerate() {
            if k == cam.follow {
                continue;
            }
            let m = w.m(kk.mobj);
            let d = ((m.x as f64 / 65536.0 - cam.x).powi(2) + (m.y as f64 / 65536.0 - cam.y).powi(2)).sqrt();
            if d < d_follow - 16.0 || d < 72.0 {
                if let Some(l) = looks.get_mut(k) {
                    l.shadow = true;
                }
            }
        }
    }
    vr.render(fb, w, assets, &camera, &looks, &game.sky_name());
    match &game.state {
        GameState::Level => draw_hud(fb, gfx, assets, game, rm),
        GameState::Results { tics } => draw_results(fb, gfx, assets, game, rm, *tics),
        _ => {}
    }
}

// ---------------------------------------------------------------- automap

pub struct Automap {
    pub scale: f32, // pixels per map unit
    pub grid: bool,
}

impl Automap {
    pub fn new() -> Automap {
        Automap { scale: 0.18, grid: false }
    }
}

fn line(fb: &mut Frame, x0: f32, y0: f32, x1: f32, y1: f32, c: u8) {
    let dx = x1 - x0;
    let dy = y1 - y0;
    let n = dx.abs().max(dy.abs()).ceil() as i32;
    if n > 4000 {
        return;
    }
    for i in 0..=n {
        let t = if n == 0 { 0.0 } else { i as f32 / n as f32 };
        let x = (x0 + dx * t).round() as i32;
        let y = (y0 + dy * t).round() as i32;
        if x >= 0 && y >= 0 && (x as usize) < fb.width && (y as usize) < fb.height {
            fb.pixels[y as usize * fb.width + x as usize] = c;
        }
    }
}

pub fn draw_automap(fb: &mut Frame, gfx: &mut Gfx, game: &Game, am: &Automap, rm: &Remaps) {
    for p in fb.pixels.iter_mut() {
        *p = 0;
    }
    let (w, race) = match (game.world.as_ref(), game.race.as_ref()) {
        (Some(w), Some(r)) => (w, r),
        _ => return,
    };
    let me = w.m(race.karts[0].mobj);
    let (cx, cy) = (me.x as f32 / 65536.0, me.y as f32 / 65536.0);
    let s = am.scale * fb.width as f32 / 320.0;
    let (hw, hh) = (fb.width as f32 / 2.0, fb.height as f32 / 2.0);
    let tr = |x: f32, y: f32| (hw + (x - cx) * s, hh - (y - cy) * s);
    let sky = w.sky_flat;
    for l in &w.level.lines {
        if l.flags & crate::game::level::ML_DONTDRAW != 0 {
            continue;
        }
        let (x0, y0) = tr(l.v1.0 as f32 / 65536.0, l.v1.1 as f32 / 65536.0);
        let (x1, y1) = tr(l.v2.0 as f32 / 65536.0, l.v2.1 as f32 / 65536.0);
        let c = match l.backsector {
            None => 176,
            Some(b) => {
                let f = &w.level.sectors[l.frontsector];
                let bk = &w.level.sectors[b];
                if matches!(l.special, 39 | 97) {
                    200
                } else if crate::game::nav::is_exit_special(l.special) {
                    112
                } else if f.floorheight != bk.floorheight {
                    64
                } else if f.ceilingheight != bk.ceilingheight && !(f.ceilingpic == sky && bk.ceilingpic == sky) {
                    231
                } else {
                    continue;
                }
            }
        };
        let c = if crate::game::nav::is_exit_special(l.special) { 112 } else { c };
        line(fb, x0, y0, x1, y1, c);
    }
    // racing line from the player to the exit
    let mut c = race.nav.cell_of(me.x, me.y);
    let mut guard = 0;
    while let Some(cc) = c {
        guard += 1;
        if guard > 3000 {
            break;
        }
        // orange dashes
        let next = race.nav.next_cell(cc);
        if let Some(nc) = next {
            if (guard / 3) % 3 != 2 {
                let (x0, y0) = race.nav.center(cc);
                let (x1, y1) = race.nav.center(nc);
                let (px0, py0) = tr(x0 as f32 / 65536.0, y0 as f32 / 65536.0);
                let (px1, py1) = tr(x1 as f32 / 65536.0, y1 as f32 / 65536.0);
                if (px1 - px0).abs() + (py1 - py0).abs() < 40.0 {
                    line(fb, px0, py0, px1, py1, 216);
                }
            }
        }
        c = next;
    }
    // packs
    for p in &race.packs {
        if p.mobj.is_some() {
            let (px, py) = tr(p.x as f32 / 65536.0, p.y as f32 / 65536.0);
            for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                let (x, y) = (px as i32 + dx, py as i32 + dy);
                if x >= 0 && y >= 0 && (x as usize) < fb.width && (y as usize) < fb.height {
                    fb.pixels[y as usize * fb.width + x as usize] = 231;
                }
            }
        }
    }
    // karts as arrows
    for k in race.karts.iter().rev() {
        let m = w.m(k.mobj);
        let a = m.angle as f32 / 4294967296.0 * std::f32::consts::TAU;
        let (x, y) = (m.x as f32 / 65536.0, m.y as f32 / 65536.0);
        let len = 16.0 / s.max(0.05) * 0.6;
        let pts = [(len, 0.0), (-len * 0.7, len * 0.5), (-len * 0.7, -len * 0.5)];
        let rot = |p: (f32, f32)| tr(x + p.0 * a.cos() - p.1 * a.sin(), y + p.0 * a.sin() + p.1 * a.cos());
        let col = rm.kart[RACERS[k.racer].color][180];
        let col = if k.is_player { 4 } else { col };
        for i in 0..3 {
            let (a0, b0) = rot(pts[i]);
            let (a1, b1) = rot(pts[(i + 1) % 3]);
            line(fb, a0, b0, a1, b1, col);
        }
    }
    draw_text(fb, gfx, 4.0, 190.0, &game.level_title());
}
