//! Drawing of the intermission (chapter 10 §5.3 to §5.7, VARIANT §5.1).
use super::{draw_named, patch, Font};
use crate::draw::video::{patch_header, Screen};
use crate::game::defs::MAXPLAYERS;
use crate::game::ui::wi::{AnimKind, WiState};
use crate::game::{Game, GameMode};

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn width(g: &Game, name: &str) -> i32 {
    patch_header(patch(g, name)).width
}
fn height(g: &Game, name: &str) -> i32 {
    patch_header(patch(g, name)).height
}

fn lname(g: &Game, map: i32) -> String {
    if g.mode == GameMode::Commercial {
        format!("CWILV{:02}", map)
    } else {
        format!("WILV{}{}", g.ui.wi.wbs.epsd, map)
    }
}

/// WI_drawNum: right-aligned at x; `digits` < 0 for as many as needed.
/// Returns the new left x.
fn draw_num(g: &Game, scr: &mut Screen, x: i32, y: i32, n: i32, digits: i32) -> i32 {
    let fw = width(g, "WINUM0");
    let mut digits = digits;
    if digits < 0 {
        if n == 0 {
            digits = 1;
        } else {
            digits = 0;
            let mut t = n;
            while t != 0 {
                t /= 10;
                digits += 1;
            }
        }
    }
    let neg = n < 0;
    let mut n = if neg { n.wrapping_neg() } else { n };
    if n == 1994 {
        return 0;
    }
    let mut x = x;
    while digits > 0 {
        digits -= 1;
        x -= fw;
        draw_named(g, scr, x, y, &format!("WINUM{}", (n % 10).abs()));
        n /= 10;
    }
    if neg {
        if let Some(l) = g.wad.check_num("WIMINUS") {
            x -= 8;
            scr.draw_patch(x, y, g.wad.lump(l));
        }
    }
    x
}

fn draw_percent(g: &Game, scr: &mut Screen, x: i32, y: i32, p: i32) {
    if p < 0 {
        return;
    }
    draw_named(g, scr, x, y, "WIPCNT");
    draw_num(g, scr, x, y, p, -1);
}

fn draw_time(g: &Game, scr: &mut Screen, x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    if t <= 61 * 59 {
        let cw = width(g, "WICOLON");
        let mut div = 1;
        let mut x = x;
        loop {
            let n = (t / div) % 60;
            x = draw_num(g, scr, x, y, n, 2) - cw;
            div *= 60;
            if div == 60 || t / div != 0 {
                draw_named(g, scr, x, y, "WICOLON");
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        draw_named(g, scr, x - width(g, "WISUCKS"), y, "WISUCKS");
    }
}

fn slam_background(g: &Game, scr: &mut Screen) {
    let epsd = g.ui.wi.wbs.epsd;
    let name = if g.mode == GameMode::Commercial || epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", epsd) };
    draw_named(g, scr, 0, 0, &name);
}

fn draw_animated_back(g: &Game, scr: &mut Screen) {
    let wi = &g.ui.wi;
    if g.mode == GameMode::Commercial || wi.wbs.epsd > 2 {
        return;
    }
    let e = wi.wbs.epsd;
    for (i, a) in wi.anims.iter().enumerate() {
        if a.ctr >= 0 {
            // episode 2, animation 8 uses the picture of animation 4
            let n = if e == 1 && i == 8 && a.kind == AnimKind::Level { 4 } else { i };
            draw_named(g, scr, a.x, a.y, &format!("WIA{}{:02}{:02}", e, n, a.ctr));
        }
    }
}

/// "Finished": the completed map's name and `wif`.
fn draw_lf(g: &Game, scr: &mut Screen) {
    let last = g.ui.wi.wbs.last;
    let mut y = 2;
    if g.mode != GameMode::Commercial || last < 32 {
        let n = lname(g, last);
        draw_named(g, scr, (320 - width(g, &n)) / 2, y, &n);
        y += 5 * height(g, &n) / 4;
        draw_named(g, scr, (320 - width(g, "WIF")) / 2, y, "WIF");
    } else if last == 32 {
        draw_named(g, scr, (320 - width(g, "WIF")) / 2, y, "WIF");
    } else {
        crate::fatal(&format!("WI_drawLF: Bad wbs->last {}!", last));
    }
}

/// "Entering": `wienter` and the next map's name.
fn draw_el(g: &Game, scr: &mut Screen) {
    let next = g.ui.wi.wbs.next;
    let mut y = 2;
    draw_named(g, scr, (320 - width(g, "WIENTER")) / 2, y, "WIENTER");
    let n = lname(g, next);
    y += 5 * height(g, &n) / 4;
    draw_named(g, scr, (320 - width(g, &n)) / 2, y, &n);
}

fn draw_on_lnode(g: &Game, scr: &mut Screen, n: i32, names: &[&str]) {
    let e = g.ui.wi.wbs.epsd as usize;
    if e > 2 || !(0..9).contains(&n) {
        return;
    }
    let (x, y) = LNODES[e][n as usize];
    for name in names {
        let h = patch_header(patch(g, name));
        let left = x - h.leftoffset;
        let top = y - h.topoffset;
        let right = left + h.width;
        let bottom = top + h.height;
        if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
            draw_named(g, scr, x, y, name);
            return;
        }
    }
}

fn draw_show_next_loc(g: &Game, scr: &mut Screen) {
    slam_background(g, scr);
    draw_animated_back(g, scr);
    let wi = &g.ui.wi;
    if g.mode != GameMode::Commercial {
        if wi.wbs.epsd > 2 {
            draw_el(g, scr);
            return;
        }
        let last = if wi.wbs.last == 8 { wi.wbs.next - 1 } else { wi.wbs.last };
        for i in 0..=last {
            draw_on_lnode(g, scr, i, &["WISPLAT"]);
        }
        if wi.wbs.didsecret {
            draw_on_lnode(g, scr, 8, &["WISPLAT"]);
        }
        if wi.snl_pointeron {
            draw_on_lnode(g, scr, wi.wbs.next, &["WIURH0", "WIURH1"]);
        }
    }
    if g.mode != GameMode::Commercial || wi.wbs.next != 30 {
        draw_el(g, scr);
    }
}

fn draw_stats(g: &Game, font: &Font, scr: &mut Screen) {
    let wi = &g.ui.wi;
    let lh = 3 * height(g, "WINUM0") / 2;
    slam_background(g, scr);
    draw_animated_back(g, scr);
    draw_lf(g, scr);
    draw_named(g, scr, 50, 50, "WIOSTK");
    draw_percent(g, scr, 270, 50, wi.cnt_kills[0]);
    draw_named(g, scr, 50, 50 + lh, "WIOSTI");
    draw_percent(g, scr, 270, 50 + lh, wi.cnt_items[0]);
    draw_named(g, scr, 50, 50 + 2 * lh, "WISCRT2");
    draw_percent(g, scr, 270, 50 + 2 * lh, wi.cnt_secret[0]);
    draw_named(g, scr, 16, 168, "WITIME");
    draw_time(g, scr, 160 - 16, 168, wi.cnt_time);
    if wi.wbs.epsd < 3 {
        draw_named(g, scr, 160 + 16, 168, "WIPAR");
        draw_time(g, scr, 320 - 16, 168, wi.cnt_par);
    }
    // VARIANT §5.1
    if let Some(s) = g.sr_intermission_line() {
        let x = 160 - font.text_width(g, &s) / 2;
        font.draw_line(g, scr, x, 190, &s, false);
    }
}

fn draw_netgame_stats(g: &Game, scr: &mut Screen) {
    let wi = &g.ui.wi;
    let pwidth = width(g, "WIPCNT");
    let dofrags = wi.dofrags != 0;
    let statsx = 32 + width(g, "STFST01") / 2 + if dofrags { 0 } else { 32 };
    slam_background(g, scr);
    draw_animated_back(g, scr);
    draw_lf(g, scr);
    let items = if g.wad.check_num("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
    draw_named(g, scr, statsx + 64 - width(g, "WIOSTK"), 50, "WIOSTK");
    draw_named(g, scr, statsx + 128 - width(g, items), 50, items);
    draw_named(g, scr, statsx + 192 - width(g, "WIOSTS"), 50, "WIOSTS");
    if dofrags {
        draw_named(g, scr, statsx + 256 - width(g, "WIFRGS"), 50, "WIFRGS");
    }
    let mut y = 50 + height(g, "WIOSTK");
    for i in 0..MAXPLAYERS {
        if !g.playeringame[i] {
            continue;
        }
        let mut x = statsx;
        let pn = format!("STPB{}", i);
        let pw = width(g, &pn);
        draw_named(g, scr, x - pw, y, &pn);
        if i == wi.me {
            draw_named(g, scr, x - pw, y, "STFST01");
        }
        x += 64;
        draw_percent(g, scr, x - pwidth, y + 10, wi.cnt_kills[i]);
        x += 64;
        draw_percent(g, scr, x - pwidth, y + 10, wi.cnt_items[i]);
        x += 64;
        draw_percent(g, scr, x - pwidth, y + 10, wi.cnt_secret[i]);
        x += 64;
        if dofrags {
            draw_num(g, scr, x, y + 10, wi.cnt_frags[i], -1);
        }
        y += 33;
    }
}

fn draw_deathmatch_stats(g: &Game, scr: &mut Screen) {
    let wi = &g.ui.wi;
    slam_background(g, scr);
    draw_animated_back(g, scr);
    draw_lf(g, scr);
    draw_named(g, scr, 269 - width(g, "WIMSTT") / 2, 68 - 33 + 10, "WIMSTT");
    draw_named(g, scr, 10, 100, "WIKILRS");
    draw_named(g, scr, 5, 50, "WIVCTMS");
    let mut x = 42 + 40;
    let mut y = 68;
    for i in 0..MAXPLAYERS {
        if g.playeringame[i] {
            let pn = format!("STPB{}", i);
            let pw = width(g, &pn);
            draw_named(g, scr, x - pw / 2, 68 - 33, &pn);
            draw_named(g, scr, 42 - pw / 2, y, &pn);
            if i == wi.me {
                draw_named(g, scr, x - pw / 2, 68 - 33, "STFDEAD0");
                draw_named(g, scr, 42 - pw / 2, y, "STFST01");
            }
        }
        x += 40;
        y += 33;
    }
    let mut y = 68 + 10;
    let w = width(g, "WINUM0");
    for i in 0..MAXPLAYERS {
        let mut x = 42 + 40;
        if g.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if g.playeringame[j] {
                    draw_num(g, scr, x + w, y, wi.dm_frags[i][j], 2);
                }
                x += 40;
            }
            draw_num(g, scr, 269 + w, y, wi.dm_totals[i], 2);
        }
        y += 33;
    }
}

/// WI_Drawer.
pub fn draw(g: &mut Game, font: &Font, scr: &mut Screen) {
    match g.ui.wi.state {
        WiState::StatCount => {
            if g.deathmatch != 0 {
                draw_deathmatch_stats(g, scr);
            } else if g.netgame {
                draw_netgame_stats(g, scr);
            } else {
                draw_stats(g, font, scr);
            }
        }
        WiState::ShowNextLoc => draw_show_next_loc(g, scr),
        WiState::NoState => {
            g.ui.wi.snl_pointeron = true;
            draw_show_next_loc(g, scr);
        }
    }
}
