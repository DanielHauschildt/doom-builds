//! Drawing the intermission (chapter 10 §5). The logic is in game/wi.rs.

use super::gfx;
use crate::draw::video;
use crate::game::wi::WiPhase;
use crate::game::*;

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn commercial(game: &Game) -> bool {
    game.gamemode == GameMode::Commercial
}

fn lname(game: &Game, map: i32) -> String {
    if commercial(game) {
        format!("CWILV{:02}", map)
    } else {
        format!("WILV{}{}", game.wminfo.epsd, map)
    }
}

/// WI_drawNum: returns the new x.
fn draw_num(game: &Game, screen: &mut [u8], mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
    let fontwidth = gfx::info(game, "WINUM0").width;
    if digits < 0 {
        if n == 0 {
            digits = 1;
        } else {
            digits = 0;
            let mut temp = n;
            while temp != 0 {
                temp /= 10;
                digits += 1;
            }
        }
    }
    let neg = n < 0;
    if neg {
        n = -n;
    }
    if n == 1994 {
        return 0;
    }
    while digits > 0 {
        digits -= 1;
        x -= fontwidth;
        gfx::draw(screen, game, x, y, &format!("WINUM{}", n % 10));
        n /= 10;
    }
    if neg && gfx::exists(game, "WIMINUS") {
        x -= 8;
        gfx::draw(screen, game, x, y, "WIMINUS");
    }
    x
}

fn draw_percent(game: &Game, screen: &mut [u8], x: i32, y: i32, p: i32) {
    if p < 0 {
        return;
    }
    gfx::draw(screen, game, x, y, "WIPCNT");
    draw_num(game, screen, x, y, p, -1);
}

fn draw_time(game: &Game, screen: &mut [u8], mut x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    if t <= 61 * 59 {
        let colon_w = gfx::info(game, "WICOLON").width;
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = draw_num(game, screen, x, y, n, 2) - colon_w;
            div *= 60;
            if div == 60 || t / div != 0 {
                gfx::draw(screen, game, x, y, "WICOLON");
            }
            if t / div == 0 {
                break;
            }
        }
    } else {
        let w = gfx::info(game, "WISUCKS").width;
        gfx::draw(screen, game, x - w, y, "WISUCKS");
    }
}

fn slam_background(game: &Game, screen: &mut [u8]) {
    let name = if commercial(game) || game.wminfo.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", game.wminfo.epsd) };
    gfx::draw(screen, game, 0, 0, &name);
}

fn draw_animated_back(game: &Game, screen: &mut [u8]) {
    if commercial(game) || game.wminfo.epsd > 2 {
        return;
    }
    let e = game.wminfo.epsd;
    for (i, a) in game.wi.anims.iter().enumerate() {
        if a.ctr >= 0 {
            let j = if e == 1 && i == 8 { 4 } else { i };
            gfx::draw(screen, game, a.x, a.y, &format!("WIA{}{:02}{:02}", e, j, a.ctr));
        }
    }
}

/// "Finished" (WI_drawLF).
fn draw_lf(game: &Game, screen: &mut [u8]) {
    let mut y = 2;
    let last = game.wminfo.last;
    if !commercial(game) || last < 32 {
        let n = lname(game, last);
        let pi = gfx::info(game, &n);
        gfx::draw(screen, game, (320 - pi.width) / 2, y, &n);
        y += (5 * pi.height) / 4;
        let f = gfx::info(game, "WIF");
        gfx::draw(screen, game, (320 - f.width) / 2, y, "WIF");
    } else if last == 32 {
        let f = gfx::info(game, "WIF");
        gfx::draw(screen, game, (320 - f.width) / 2, y, "WIF");
    } else {
        fatal("WI_drawLF: Bad map number");
    }
}

/// "Entering" (WI_drawEL).
fn draw_el(game: &Game, screen: &mut [u8]) {
    let mut y = 2;
    let e = gfx::info(game, "WIENTER");
    gfx::draw(screen, game, (320 - e.width) / 2, y, "WIENTER");
    let n = lname(game, game.wminfo.next);
    let pi = gfx::info(game, &n);
    y += (5 * pi.height) / 4;
    gfx::draw(screen, game, (320 - pi.width) / 2, y, &n);
}

fn draw_on_lnode(game: &Game, screen: &mut [u8], n: usize, cands: &[&str]) {
    let e = game.wminfo.epsd as usize;
    let (x, y) = LNODES[e][n];
    for c in cands {
        let pi = gfx::info(game, c);
        let left = x - pi.leftoffset;
        let top = y - pi.topoffset;
        let right = left + pi.width;
        let bottom = top + pi.height;
        if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
            gfx::draw(screen, game, x, y, c);
            return;
        }
    }
}

fn draw_show_next_loc(game: &Game, screen: &mut [u8]) {
    slam_background(game, screen);
    draw_animated_back(game, screen);
    if !commercial(game) {
        if game.wminfo.epsd > 2 {
            draw_el(game, screen);
            return;
        }
        let last = if game.wminfo.last == 8 { game.wminfo.next - 1 } else { game.wminfo.last };
        for i in 0..=last {
            if (0..9).contains(&i) {
                draw_on_lnode(game, screen, i as usize, &["WISPLAT"]);
            }
        }
        if game.wminfo.didsecret {
            draw_on_lnode(game, screen, 8, &["WISPLAT"]);
        }
        if game.wi.snl_pointeron && (0..9).contains(&game.wminfo.next) {
            draw_on_lnode(game, screen, game.wminfo.next as usize, &["WIURH0", "WIURH1"]);
        }
    }
    if !commercial(game) || game.wminfo.next != 30 {
        draw_el(game, screen);
    }
}

fn draw_stats(game: &Game, screen: &mut [u8]) {
    let lh = (3 * gfx::info(game, "WINUM0").height) / 2;
    slam_background(game, screen);
    draw_animated_back(game, screen);
    draw_lf(game, screen);
    let w = &game.wi;
    gfx::draw(screen, game, 50, 50, "WIOSTK");
    draw_percent(game, screen, 270, 50, w.cnt_kills[0]);
    gfx::draw(screen, game, 50, 50 + lh, "WIOSTI");
    draw_percent(game, screen, 270, 50 + lh, w.cnt_items[0]);
    gfx::draw(screen, game, 50, 50 + 2 * lh, "WISCRT2");
    draw_percent(game, screen, 270, 50 + 2 * lh, w.cnt_secret[0]);
    gfx::draw(screen, game, 16, 168, "WITIME");
    draw_time(game, screen, 144, 168, w.cnt_time);
    if game.wminfo.epsd < 3 {
        gfx::draw(screen, game, 176, 168, "WIPAR");
        draw_time(game, screen, 304, 168, w.cnt_par);
    }
}

fn draw_netgame_stats(game: &Game, screen: &mut [u8]) {
    let w = &game.wi;
    let dofrags = w.dofrags != 0;
    let pwidth = gfx::info(game, "WIPCNT").width;
    let star = gfx::info(game, "STFST01");
    let statsx = 32 + star.width / 2 + if dofrags { 0 } else { 32 };
    slam_background(game, screen);
    draw_animated_back(game, screen);
    draw_lf(game, screen);
    let items = if gfx::exists(game, "WIOBJ") { "WIOBJ" } else { "WIOSTI" };
    let right = |n: &str, x: i32, screen: &mut [u8]| {
        let pi = gfx::info(game, n);
        gfx::draw(screen, game, x - pi.width, 50, n);
    };
    right("WIOSTK", statsx + 64, screen);
    right(items, statsx + 128, screen);
    right("WIOSTS", statsx + 192, screen);
    if dofrags {
        right("WIFRGS", statsx + 256, screen);
    }
    let mut y = 50 + gfx::info(game, "WIOSTK").height;
    for i in 0..MAXPLAYERS {
        if !game.playeringame[i] {
            continue;
        }
        let mut x = statsx;
        let pn = format!("STPB{}", i);
        let pw = gfx::info(game, &pn).width;
        gfx::draw(screen, game, x - pw, y, &pn);
        if i == w.me {
            gfx::draw(screen, game, x - pw, y, "STFST01");
        }
        x += 64;
        draw_percent(game, screen, x - pwidth, y + 10, w.cnt_kills[i]);
        x += 64;
        draw_percent(game, screen, x - pwidth, y + 10, w.cnt_items[i]);
        x += 64;
        draw_percent(game, screen, x - pwidth, y + 10, w.cnt_secret[i]);
        x += 64;
        if dofrags {
            draw_num(game, screen, x, y + 10, w.cnt_frags[i], -1);
        }
        y += 33;
    }
}

fn draw_dm_stats(game: &Game, screen: &mut [u8]) {
    let w = &game.wi;
    slam_background(game, screen);
    draw_animated_back(game, screen);
    draw_lf(game, screen);
    let t = gfx::info(game, "WIMSTT");
    gfx::draw(screen, game, 269 - t.width / 2, 45, "WIMSTT");
    gfx::draw(screen, game, 10, 100, "WIKILRS");
    gfx::draw(screen, game, 5, 50, "WIVCTMS");
    let mut x = 42 + 40;
    let mut y = 68;
    for i in 0..MAXPLAYERS {
        if game.playeringame[i] {
            let pn = format!("STPB{}", i);
            let pw = gfx::info(game, &pn).width;
            gfx::draw(screen, game, x - pw / 2, 35, &pn);
            gfx::draw(screen, game, 42 - pw / 2, y, &pn);
            if i == w.me {
                gfx::draw(screen, game, x - pw / 2, 35, "STFDEAD0");
                gfx::draw(screen, game, 42 - pw / 2, y, "STFST01");
            }
        }
        x += 40;
        y += 33;
    }
    let mut y = 68 + 10;
    let nw = gfx::info(game, "WINUM0").width;
    for i in 0..MAXPLAYERS {
        let mut x = 42 + 40;
        if game.playeringame[i] {
            for j in 0..MAXPLAYERS {
                if game.playeringame[j] {
                    draw_num(game, screen, x + nw, y, w.dm_frags[i][j], 2);
                }
                x += 40;
            }
            draw_num(game, screen, 269 + nw, y, w.dm_totals[i], 2);
        }
        y += 33;
    }
}

/// WI_Drawer.
pub fn drawer(game: &mut Game, screen: &mut [u8]) {
    match game.wi.phase {
        WiPhase::StatCount => {
            if game.deathmatch != 0 {
                draw_dm_stats(game, screen);
            } else if game.netgame {
                draw_netgame_stats(game, screen);
            } else {
                draw_stats(game, screen);
            }
        }
        WiPhase::ShowNextLoc => draw_show_next_loc(game, screen),
        WiPhase::NoState => {
            game.wi.snl_pointeron = true;
            draw_show_next_loc(game, screen);
        }
    }
    let _ = video::SCREENWIDTH;
}
