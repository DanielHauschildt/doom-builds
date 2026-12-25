//! 2D drawing: patches, text, and the race HUD.
use super::Frame;
use crate::game::{ordinal, Item, Phase, World, COUNTDOWN, DRIFT_TIER1, DRIFT_TIER2, LAPS, TICRATE};
use crate::gfx::{Gfx, Pic};

/// Colour translations for the red HUD font.
#[derive(Clone, Copy, PartialEq)]
pub enum Tint {
    None,
    Green,
    Gold,
    Gray,
    Blue,
}

fn tint(c: u8, t: Tint) -> u8 {
    match t {
        Tint::None => c,
        Tint::Green => {
            if (176..=191).contains(&c) {
                112 + (c - 176)
            } else if (16..=47).contains(&c) {
                112 + (c - 16) / 2
            } else {
                c
            }
        }
        Tint::Gold => {
            if (176..=191).contains(&c) {
                160 + (c - 176) / 2
            } else if (16..=47).contains(&c) {
                160 + (c - 16) / 4
            } else {
                c
            }
        }
        Tint::Gray => {
            if (176..=191).contains(&c) {
                80 + (c - 176)
            } else if (16..=47).contains(&c) {
                80 + (c - 16) / 2
            } else {
                c
            }
        }
        Tint::Blue => {
            if (176..=191).contains(&c) {
                192 + (c - 176)
            } else if (16..=47).contains(&c) {
                192 + (c - 16) / 2
            } else {
                c
            }
        }
    }
}

pub fn draw_pic(f: &mut Frame, pic: &Pic, x: i32, y: i32, scale: i32, t: Tint) {
    draw_pic_scaled(f, pic, x as f32, y as f32, scale as f32, t, true)
}

/// Draw a patch with its offsets, scaled. x,y are in screen pixels.
pub fn draw_pic_scaled(f: &mut Frame, pic: &Pic, x: f32, y: f32, scale: f32, t: Tint, use_offsets: bool) {
    let (ox, oy) = if use_offsets { (pic.left as f32, pic.top as f32) } else { (0.0, 0.0) };
    let x0 = x - ox * scale;
    let y0 = y - oy * scale;
    let sx0 = x0.max(0.0).floor() as i32;
    let sx1 = ((x0 + pic.w as f32 * scale).ceil() as i32).min(f.w as i32);
    let sy0 = y0.max(0.0).floor() as i32;
    let sy1 = ((y0 + pic.h as f32 * scale).ceil() as i32).min(f.h as i32);
    for sx in sx0..sx1 {
        let tx = ((sx as f32 + 0.5 - x0) / scale) as i32;
        if tx < 0 || tx >= pic.w {
            continue;
        }
        for sy in sy0..sy1 {
            let ty = ((sy as f32 + 0.5 - y0) / scale) as i32;
            if ty < 0 || ty >= pic.h {
                continue;
            }
            let i = (tx * pic.h + ty) as usize;
            if pic.mask[i] != 0 {
                f.pix[sy as usize * f.w + sx as usize] = tint(pic.pix[i], t);
            }
        }
    }
}

pub fn fill(f: &mut Frame, x: i32, y: i32, w: i32, h: i32, c: u8) {
    for yy in y.max(0)..(y + h).min(f.h as i32) {
        for xx in x.max(0)..(x + w).min(f.w as i32) {
            f.pix[yy as usize * f.w + xx as usize] = c;
        }
    }
}

/// Darken a rectangle using a colormap.
pub fn shade(f: &mut Frame, gfx: &Gfx, x: i32, y: i32, w: i32, h: i32, level: usize) {
    let cm = &gfx.colormaps[level.min(31)];
    for yy in y.max(0)..(y + h).min(f.h as i32) {
        for xx in x.max(0)..(x + w).min(f.w as i32) {
            let o = yy as usize * f.w + xx as usize;
            f.pix[o] = cm[f.pix[o] as usize];
        }
    }
}

pub fn text_width(gfx: &Gfx, s: &str, scale: i32) -> i32 {
    let mut w = 0;
    for ch in s.chars() {
        let c = ch.to_ascii_uppercase();
        if c == ' ' {
            w += 4 * scale;
            continue;
        }
        match gfx.pic(&format!("STCFN{:03}", c as u32)) {
            Some(p) => w += p.w * scale,
            None => w += 4 * scale,
        }
    }
    w
}

pub fn draw_text(f: &mut Frame, gfx: &Gfx, s: &str, x: i32, y: i32, scale: i32, t: Tint) {
    let mut cx = x;
    let mut cy = y;
    for ch in s.chars() {
        if ch == '\n' {
            cx = x;
            cy += 11 * scale;
            continue;
        }
        let c = ch.to_ascii_uppercase();
        if c == ' ' {
            cx += 4 * scale;
            continue;
        }
        if let Some(p) = gfx.pic(&format!("STCFN{:03}", c as u32)) {
            draw_pic_scaled(f, p, cx as f32, cy as f32, scale as f32, t, false);
            cx += p.w * scale;
        } else {
            cx += 4 * scale;
        }
    }
}

pub fn draw_text_centered(f: &mut Frame, gfx: &Gfx, s: &str, cx: i32, y: i32, scale: i32, t: Tint) {
    for (i, line) in s.split('\n').enumerate() {
        let w = text_width(gfx, line, scale);
        draw_text(f, gfx, line, cx - w / 2, y + i as i32 * 11 * scale, scale, t);
    }
}

/// Big status bar numbers (STTNUM).
pub fn draw_bignum(f: &mut Frame, gfx: &Gfx, n: i32, x: i32, y: i32, scale: i32) -> i32 {
    let s = n.to_string();
    let mut cx = x;
    for ch in s.chars() {
        if let Some(p) = gfx.pic(&format!("STTNUM{}", ch)) {
            draw_pic_scaled(f, p, cx as f32, y as f32, scale as f32, Tint::None, false);
            cx += p.w * scale;
        }
    }
    cx - x
}

pub fn bignum_width(gfx: &Gfx, n: i32, scale: i32) -> i32 {
    n.to_string().chars().map(|c| gfx.pic(&format!("STTNUM{}", c)).map(|p| p.w).unwrap_or(14) * scale).sum()
}

pub fn fmt_time(tics: i32) -> String {
    let t = tics.max(0);
    let secs = t / TICRATE as i32;
    let hund = (t % TICRATE as i32) * 100 / TICRATE as i32;
    format!("{}:{:02}.{:02}", secs / 60, secs % 60, hund)
}

fn item_sprite<'a>(gfx: &'a Gfx, world: &World, item: Item) -> Option<&'a Pic> {
    let name = match item {
        Item::Rocket => "LAUN",
        Item::Plasma => "PLAS",
        Item::Slick => "POL5",
        Item::Turbo => "PSTR",
        Item::None => return None,
    };
    let si = world.info.sprnames.iter().position(|s| s == name)?;
    let fr = gfx.sprites.get(si)?.first()?;
    if !fr.present {
        return None;
    }
    Some(&gfx.sprite_pics[fr.rots[0].pic])
}

pub fn draw_race_hud(f: &mut Frame, gfx: &Gfx, world: &World, kart: usize, map_title: &str) {
    let k = &world.karts[kart];
    let s = (f.h / 200).max(1) as i32;
    let w = f.w as i32;
    let h = f.h as i32;
    // lap and time
    let lap = k.lap.min(LAPS);
    draw_text(f, gfx, &format!("LAP {}/{}", lap, LAPS), 6 * s, 5 * s, s, Tint::None);
    let t = if world.phase == Phase::Countdown { 0 } else if k.finished { k.finish_tic } else { world.race_tic };
    draw_text(f, gfx, &fmt_time(t), 6 * s, 16 * s, s, Tint::Gold);
    // position
    let pl = k.place as i32;
    let suffix = &ordinal(k.place)[pl.to_string().len()..];
    let nw = bignum_width(gfx, pl, s * 2);
    let sw = text_width(gfx, suffix, s);
    let px = w - 6 * s - nw - sw;
    draw_bignum(f, gfx, pl, px, 4 * s, s * 2);
    draw_text(f, gfx, suffix, px + nw + s, 6 * s, s, if pl <= 3 { Tint::Green } else { Tint::None });
    // item box
    let bx = w / 2 - 18 * s;
    let by = 3 * s;
    shade(f, gfx, bx, by, 36 * s, 30 * s, 22);
    let frame_col = if k.item != Item::None { 231 } else { 100 };
    fill(f, bx, by, 36 * s, s, frame_col);
    fill(f, bx, by + 30 * s - s, 36 * s, s, frame_col);
    fill(f, bx, by, s, 30 * s, frame_col);
    fill(f, bx + 36 * s - s, by, s, 30 * s, frame_col);
    if let Some(p) = item_sprite(gfx, world, k.item) {
        let sc = (28.0 / p.w.max(p.h) as f32).min(1.2) * s as f32;
        let px = bx as f32 + 18.0 * s as f32 - p.w as f32 * sc / 2.0;
        let py = by as f32 + 15.0 * s as f32 - p.h as f32 * sc / 2.0;
        draw_pic_scaled(f, p, px, py, sc, Tint::None, false);
        if k.item_count > 1 {
            draw_text(f, gfx, &format!("X{}", k.item_count), bx + 36 * s + 2 * s, by + 20 * s, s, Tint::Gold);
        }
    }
    // standings
    let st = world.standings();
    let y0 = 30 * s;
    let ts = (s / 2).max(1);
    let rowh = 9 * ts + 2;
    shade(f, gfx, 3 * s, y0 - 2, 62 * ts + 14, rowh * st.len() as i32 + 3, 18);
    for (row, (ki, _)) in st.iter().enumerate() {
        let kk = &world.karts[*ki];
        let tint = if *ki == kart { Tint::Green } else if kk.finished { Tint::Gold } else { Tint::Gray };
        let ry = y0 + row as i32 * rowh;
        // colour chip
        fill(f, 3 * s + 2, ry, 4, 7 * ts, kk.color + 4);
        let name = if kk.name.len() > 12 { &kk.name[..12] } else { &kk.name };
        draw_text(f, gfx, &format!("{} {}", row + 1, name), 3 * s + 9, ry, ts, tint);
    }
    // speed and drift charge
    let sp = (k.speed() / 20.0).min(1.0);
    shade(f, gfx, 6 * s, h - 14 * s, 62 * s, 8 * s, 20);
    let col = if k.boost > 0 { 216 } else { 112 };
    fill(f, 7 * s, h - 13 * s, (60.0 * sp * s as f64) as i32, 6 * s, col);
    draw_text(f, gfx, "SPEED", 6 * s, h - 24 * s, s, Tint::Gray);
    if k.drifting != 0 {
        let c = if k.drift_charge >= DRIFT_TIER2 { 216 } else if k.drift_charge >= DRIFT_TIER1 { 200 } else { 4 };
        let frac = (k.drift_charge as f64 / DRIFT_TIER2 as f64).min(1.0);
        shade(f, gfx, w / 2 - 30 * s, h - 12 * s, 60 * s, 5 * s, 20);
        fill(f, w / 2 - 30 * s, h - 12 * s, (60.0 * frac * s as f64) as i32, 5 * s, c);
    }
    // countdown
    if world.phase == Phase::Countdown {
        let t = world.race_tic;
        if t >= 35 {
            let n = 3 - (t - 35) / 35;
            if n >= 1 {
                let nw = bignum_width(gfx, n, s * 4);
                draw_bignum(f, gfx, n, w / 2 - nw / 2, h / 2 - 40 * s, s * 4);
            }
        } else {
            // the level name in large letters, smaller if it would not fit
            let mut ts = s * 2;
            while ts > 1 && text_width(gfx, map_title, ts) > w - 16 {
                ts -= 1;
            }
            draw_text_centered(f, gfx, map_title, w / 2, h / 2 - 40 * s, ts, Tint::Gold);
            draw_text_centered(f, gfx, "GET READY", w / 2, h / 2 - 16 * s, s, Tint::None);
        }
        let _ = COUNTDOWN;
    }
    // messages
    let recent: Vec<&(i32, String)> = world.messages.iter().filter(|(t, _)| world.tic - *t < 70).collect();
    if let Some((_, m)) = recent.last() {
        let big = m == "GO!" || m.starts_with("FINAL") || m.starts_with("LAP") || m.starts_with("FINISHED");
        let sc = if big { s * 2 } else { s };
        let mut sc = sc;
        while sc > 1 && text_width(gfx, m, sc) > w - 16 {
            sc -= 1;
        }
        draw_text_centered(f, gfx, m, w / 2, h / 2 - 50 * s, sc, if m.starts_with("FINISHED") { Tint::Gold } else { Tint::None });
    }
    if k.wrong_way > 35 && (world.tic / 8) % 2 == 0 && !k.finished {
        draw_text_centered(f, gfx, "WRONG WAY!", w / 2, h / 2 - 20 * s, s * 2, Tint::None);
    }
}
