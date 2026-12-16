//! Chapter 10 §4 to §6: drawing menus, the intermission and the finale.
use crate::canvas::*;
use crate::first::sprite_frame;
use crate::tex::{strips, Pic};
use doom_core::finale::{Stage, CAST};
use doom_core::menu::MenuId;
use doom_core::sound::Src;
use doom_core::tables::SFX_PISTOL;
use doom_core::wad::Wad;
use doom_core::wi::{Table, WiPhase};
use doom_core::*;

// ---- §4 ----
/// Draws the menu or question. True if a help page is shown.
pub fn menu(g: &Game, c: &mut Canvas) -> bool {
    let m = &g.menu;
    let wad = &g.wad;
    if let Some((t, _)) = &m.ask {
        let h = font_height(g);
        let lines: Vec<&str> = t.split('\n').collect();
        let mut y = 100 - lines.len() as i32 * h / 2;
        for l in lines {
            c.text(wad, l, 160 - g.text_width(l) / 2, y, 12, usize::MAX);
            y += h;
        }
        return false;
    }
    if !m.active {
        return false;
    }
    let mut help = false;
    let slider = |c: &mut Canvas, x: i32, y: i32, n: i32, v: i32| {
        c.pic(wad, "M_THERML", x, y);
        for k in 0..n {
            c.pic(wad, "M_THERMM", x + 8 + 8 * k, y);
        }
        c.pic(wad, "M_THERMR", x + 8 + 8 * n, y);
        c.pic(wad, "M_THERMO", x + 8 + 8 * v.min(n), y);
    };
    match m.cur {
        MenuId::Main => c.pic(wad, "M_DOOM", 94, 2),
        MenuId::Episode => c.pic(wad, "M_EPISOD", 54, 38),
        MenuId::Skill => {
            c.pic(wad, "M_NEWG", 96, 14);
            c.pic(wad, "M_SKILL", 54, 38);
        }
        MenuId::Options => {
            c.pic(wad, "M_OPTTTL", 108, 15);
            c.pic(wad, if g.set.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" }, 235, 69);
            c.pic(wad, if g.set.show_messages != 0 { "M_MSGON" } else { "M_MSGOFF" }, 180, 53);
            slider(c, 60, 133, 10, g.set.mouse_sensitivity);
            slider(c, 60, 101, 9, g.set.screenblocks - 3);
        }
        MenuId::Sound => {
            c.pic(wad, "M_SVOL", 60, 38);
            slider(c, 80, 80, 16, g.set.sfx_volume);
            slider(c, 80, 112, 16, g.set.music_volume);
        }
        MenuId::Load | MenuId::Save => {
            c.pic(wad, if m.cur == MenuId::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
            for i in 0..6 {
                let y = 54 + 16 * i as i32;
                c.pic(wad, "M_LSLEFT", 72, y + 7);
                for k in 0..24 {
                    c.pic(wad, "M_LSCNTR", 80 + 8 * k, y + 7);
                }
                c.pic(wad, "M_LSRGHT", 272, y + 7);
                c.text(wad, &m.desc[i], 80, y, 12, usize::MAX);
                if m.typing == Some(i) {
                    c.text(wad, "_", 80 + g.text_width(&m.desc[i]), y, 12, 1);
                }
            }
        }
        MenuId::Help1 | MenuId::Help2 => {
            c.pic(wad, g.help_page(m.cur == MenuId::Help2).0, 0, 0);
            help = true;
        }
    }
    let (x, y) = g.menu_pos(m.cur);
    for (i, it) in g.menu_items(m.cur).iter().enumerate() {
        if !it.0.is_empty() {
            c.pic_if(wad, it.0, x, y + 16 * i as i32);
        }
    }
    c.pic(wad, if m.skull == 0 { "M_SKULL1" } else { "M_SKULL2" }, x - 32, y - 5 + 16 * m.on as i32);
    help
}

// ---- §5 ----
fn map_name(g: &Game, m: i32) -> String { if g.doom2() { format!("CWILV{m:02}") } else { format!("WILV{}{m}", g.wi.epsd) } }
fn center(c: &mut Canvas, wad: &Wad, n: &str, y: i32) { c.pic(wad, n, (320 - pic_w(wad, n)) / 2, y) }
fn num(c: &mut Canvas, wad: &Wad, x: i32, y: i32, n: i32, digits: i32) -> i32 {
    if n == 1994 {
        return 0;
    }
    let w = pic_w(wad, "WINUM0");
    let neg = n < 0;
    let mut v = n.abs();
    let digits = if digits < 0 { if v == 0 { 1 } else { v.ilog10() as i32 + 1 } } else { digits };
    let mut x = x;
    for _ in 0..digits {
        x -= w;
        c.pic(wad, &format!("WINUM{}", v % 10), x, y);
        v /= 10;
    }
    if neg {
        x -= 8;
        c.pic_if(wad, "WIMINUS", x, y);
    }
    x
}
fn percent(c: &mut Canvas, wad: &Wad, x: i32, y: i32, p: i32) {
    if p >= 0 {
        c.pic(wad, "WIPCNT", x, y);
        num(c, wad, x, y, p, -1);
    }
}
fn time(c: &mut Canvas, wad: &Wad, mut x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    if t > 3599 {
        c.pic(wad, "WISUCKS", x - pic_w(wad, "WISUCKS"), y);
        return;
    }
    let mut div = 1;
    loop {
        x = num(c, wad, x, y, t / div % 60, 2) - pic_w(wad, "WICOLON");
        div *= 60;
        if div == 60 || t / div != 0 {
            c.pic(wad, "WICOLON", x, y);
        }
        if t / div == 0 {
            break;
        }
    }
}
const PLACES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];
pub fn intermission(g: &Game, c: &mut Canvas) {
    let w = &g.wi;
    let wad = &g.wad;
    let has_map = !g.doom2() && (0..3).contains(&w.epsd);
    c.pic(wad, &if has_map { format!("WIMAP{}", w.epsd) } else { "INTERPIC".into() }, 0, 0);
    for (i, a) in w.anims.iter().enumerate() {
        if a.pic >= 0 {
            // animation 8 of episode 2 shows the picture of number 4
            let n = if w.epsd == 1 && i == 8 { 4 } else { i };
            c.pic(wad, &format!("WIA{}{n:02}{:02}", w.epsd, a.pic), a.x, a.y);
        }
    }
    if w.phase == WiPhase::Stats {
        let mut y = 2;
        if !(g.doom2() && w.last == 32) {
            let n = map_name(g, w.last);
            center(c, wad, &n, y);
            y += 5 * pic_h(wad, &n) / 4;
        }
        center(c, wad, "WIF", y);
        return match w.table { Table::Single => single(g, c), Table::Coop => coop(g, c), Table::Deathmatch => deathmatch(g, c) };
    }
    if has_map {
        let place = |c: &mut Canvas, n: usize, names: &[&str]| {
            let (x, y) = PLACES[w.epsd as usize][n];
            for name in names {
                let p = Pic::new(wad.lump(name));
                let (l, t) = (x - p.left, y - p.top);
                if l >= 0 && t >= 0 && l + p.w < 320 && t + p.h < 200 {
                    c.pic(wad, name, x, y);
                    break;
                }
            }
        };
        let last = if w.last == 8 { w.next - 1 } else { w.last };
        for i in 0..=last {
            place(c, i as usize, &["WISPLAT"]);
        }
        if w.didsecret {
            place(c, 8, &["WISPLAT"]);
        }
        if w.pointer || w.phase == WiPhase::End {
            place(c, w.next as usize, &["WIURH0", "WIURH1"]);
        }
    }
    if !g.doom2() || w.next != 30 {
        center(c, wad, "WIENTER", 2);
        let n = map_name(g, w.next);
        center(c, wad, &n, 2 + 5 * pic_h(wad, &n) / 4);
    }
}
fn single(g: &Game, c: &mut Canvas) {
    let (w, wad) = (&g.wi, &g.wad);
    let h = 3 * pic_h(wad, "WINUM0") / 2;
    for (k, n) in ["WIOSTK", "WIOSTI", "WISCRT2"].into_iter().enumerate() {
        let y = 50 + h * k as i32;
        c.pic(wad, n, 50, y);
        percent(c, wad, 270, y, w.shown[0][k]);
    }
    c.pic(wad, "WITIME", 16, 168);
    time(c, wad, 144, 168, w.time);
    if w.epsd < 3 {
        c.pic(wad, "WIPAR", 176, 168);
        time(c, wad, 304, 168, w.partime);
    }
}
fn coop(g: &Game, c: &mut Canvas) {
    let (w, wad) = (&g.wi, &g.wad);
    let l = 32 + pic_w(wad, "STFST01") / 2 + if w.dofrags { 0 } else { 32 };
    let items = if wad.find("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
    for (k, n) in ["WIOSTK", items, "WIOSTS"].into_iter().enumerate() {
        c.pic(wad, n, l + 64 * (k as i32 + 1) - pic_w(wad, n), 50);
    }
    if w.dofrags {
        c.pic(wad, "WIFRGS", l + 256 - pic_w(wad, "WIFRGS"), 50);
    }
    let mut y = 50 + pic_h(wad, "WIOSTK");
    let pw = pic_w(wad, "WIPCNT");
    for i in 0..4 {
        if !w.plr[i].here {
            continue;
        }
        let b = format!("STPB{i}");
        let x = l - pic_w(wad, &b);
        c.pic(wad, &b, x, y);
        if i == w.me {
            c.pic(wad, "STFST01", x, y);
        }
        for k in 0..3 {
            percent(c, wad, l + 64 * (k as i32 + 1) - pw, y + 10, w.shown[i][k]);
        }
        if w.dofrags {
            num(c, wad, l + 256, y + 10, w.frags[i], -1);
        }
        y += 33;
    }
}
fn deathmatch(g: &Game, c: &mut Canvas) {
    let (w, wad) = (&g.wi, &g.wad);
    c.pic(wad, "WIMSTT", 269 - pic_w(wad, "WIMSTT") / 2, 45);
    c.pic(wad, "WIKILRS", 10, 100);
    c.pic(wad, "WIVCTMS", 5, 50);
    let nw = pic_w(wad, "WINUM0");
    for i in (0..4).filter(|&i| w.plr[i].here) {
        let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
        let b = format!("STPB{i}");
        let half = pic_w(wad, &b) / 2;
        c.pic(wad, &b, x - half, 35);
        c.pic(wad, &b, 42 - half, y);
        if i == w.me {
            c.pic(wad, "STFDEAD0", x - half, 35);
            c.pic(wad, "STFST01", 42 - half, y);
        }
    }
    for i in (0..4).filter(|&i| w.plr[i].here) {
        let y = 68 + 33 * i as i32 + 10;
        for j in (0..4).filter(|&j| w.plr[j].here) {
            num(c, wad, 82 + 40 * j as i32 + nw, y, w.dm[i][j], 2);
        }
        num(c, wad, 269 + nw, y, w.dm_total[i], 2);
    }
}

// ---- §6 ----
pub fn finale(g: &mut Game, c: &mut Canvas) {
    match g.fin.stage {
        Stage::Text => {
            let d = g.wad.find(&g.fin.flat).map(|l| g.wad.data(l)).filter(|d| d.len() >= 4096).unwrap_or_else(|| fatal(format!("flat {} not found", g.fin.flat)));
            c.tiles(d, 200);
            let n = ((g.fin.clock - 10) / 3).max(0) as usize;
            c.text(&g.wad, &g.fin.text, 10, 10, 11, n);
        }
        Stage::Picture => match g.episode {
            1 => c.pic(&g.wad, if g.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }, 0, 0),
            2 => c.pic(&g.wad, "VICTORY2", 0, 0),
            3 => scroll(g, c),
            4 => c.pic(&g.wad, "ENDPIC", 0, 0),
            _ => {}
        },
        Stage::Cast => {
            let bg = g.backgrounds.get("BGCASTCALL").map_or("BOSSBACK", |s| s.as_str());
            c.pic(&g.wad, bg, 0, 0);
            let name = g.text(CAST[g.fin.cast].0);
            c.text(&g.wad, &name, 160 - g.text_width(&name) / 2, 180, 12, usize::MAX);
            let st = g.states[g.fin.state as usize];
            let f = sprite_frame(g, st.sprite, st.frame);
            c.lump(&g.wad, f.lump[0] as usize, "of the cast", 160, 170, f.flip[0]);
        }
    }
}
fn scroll(g: &mut Game, c: &mut Canvas) {
    let clock = g.fin.clock;
    let first = (320 - (clock - 230) / 2).clamp(0, 320);
    for x in 0..320 {
        let sx = first + x;
        let (n, sx) = if sx < 320 { ("PFUB2", sx) } else { ("PFUB1", sx - 320) };
        let d = g.wad.lump(n);
        let p = Pic::new(d);
        if sx < p.w {
            strips(d, p.col(sx), |row, src, len| {
                for k in 0..len as i32 {
                    if row + k < 200 {
                        c.put(x, row + k, d[src + k as usize]);
                    }
                }
            });
        }
    }
    if clock < 1130 {
        return;
    }
    let n = if clock < 1180 { 0 } else { ((clock - 1180) / 5).min(6) };
    c.pic(&g.wad, &format!("END{n}"), 108, 68);
    if clock < 1180 {
        g.fin.end_pic = 0;
    } else if n > g.fin.end_pic {
        g.sound(Src::None, SFX_PISTOL);
        g.fin.end_pic = n;
    }
}
