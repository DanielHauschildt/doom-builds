//! Intermission and finale (chapter 10 §5 and §6).
use super::canvas::{width, Canvas};
use super::status::draw_number;
use crate::draw::gfx::Gfx;
use crate::game::flow::{FinStage, CAST};
use crate::game::wi::WiPhase;
use crate::game::*;

const SPOTS: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn centered(cv: &mut Canvas, gfx: &Gfx, name: &str, y: i32) -> i32 {
    let p = gfx.need(name);
    cv.pic(&p, (320 - p.w) / 2, y);
    p.h
}
fn level_name(g: &Game, m: i32) -> String {
    if g.doom2() { format!("CWILV{m:02}") } else { format!("WILV{}{m}", g.wm.epsd) }
}

fn num(cv: &mut Canvas, gfx: &Gfx, x: i32, y: i32, v: i32, digits: i32) -> i32 {
    if digits == 2 && v >= 0 {
        let w = gfx.need("WINUM0").w;
        cv.named(gfx, &format!("WINUM{}", v % 10), x - w, y);
        cv.named(gfx, &format!("WINUM{}", v / 10 % 10), x - 2 * w, y);
        return x - 2 * w;
    }
    draw_number(cv, gfx, x, y, -1, v, "WINUM", "WIMINUS")
}
fn percent(cv: &mut Canvas, gfx: &Gfx, x: i32, y: i32, v: i32) {
    if v >= 0 {
        cv.named(gfx, "WIPCNT", x, y);
        num(cv, gfx, x, y, v, -1);
    }
}
fn time(cv: &mut Canvas, gfx: &Gfx, mut x: i32, y: i32, t: i32) {
    if t < 0 {
        return;
    }
    if t > 3599 {
        let p = gfx.need("WISUCKS");
        cv.pic(&p, x - p.w, y);
        return;
    }
    let colon = gfx.need("WICOLON");
    x = num(cv, gfx, x, y, t % 60, 2) - colon.w;
    cv.pic(&colon, x, y);
    if t >= 60 {
        num(cv, gfx, x, y, t / 60, 2);
    }
}

pub fn intermission(cv: &mut Canvas, gfx: &Gfx, g: &Game) {
    let (w, m) = (&g.wi, &g.wm);
    let maps = !g.doom2() && m.epsd <= 2;
    let back = if maps { format!("WIMAP{}", m.epsd) } else { "INTERPIC".into() };
    cv.named(gfx, &back, 0, 0);
    if maps {
        for (i, a) in w.anims.iter().enumerate() {
            if a.ctr >= 0 {
                // animation 8 of episode 2 shows the picture of number 4
                let j = if m.epsd == 1 && i == 8 { 4 } else { i };
                cv.named(gfx, &format!("WIA{}{j:02}{:02}", m.epsd, a.ctr), a.x, a.y);
            }
        }
    }
    if w.phase != WiPhase::Stats {
        if maps {
            let mut spot = |n: i32, names: &[&str]| {
                let (x, y) = SPOTS[m.epsd as usize][n as usize];
                for s in names {
                    let p = gfx.need(s);
                    let (l, t) = (x - p.left, y - p.top);
                    if l >= 0 && t >= 0 && l + p.w < 320 && t + p.h < 200 {
                        cv.pic(&p, x, y);
                        break;
                    }
                }
            };
            let last = if m.last == 8 { m.next - 1 } else { m.last };
            for i in 0..=last {
                spot(i, &["WISPLAT"]);
            }
            if m.didsecret {
                spot(8, &["WISPLAT"]);
            }
            if w.pointer || w.phase == WiPhase::End {
                spot(m.next, &["WIURH0", "WIURH1"]);
            }
        }
        if !(g.doom2() && m.next == 30) {
            centered(cv, gfx, "WIENTER", 2);
            let h = gfx.need(&level_name(g, m.next)).h;
            centered(cv, gfx, &level_name(g, m.next), 2 + 5 * h / 4);
        }
        return;
    }
    let mut y = 2;
    if !(g.doom2() && m.last == 32) {
        y += 5 * centered(cv, gfx, &level_name(g, m.last), 2) / 4;
    }
    centered(cv, gfx, "WIF", y);
    let h0 = gfx.need("WINUM0");
    if g.deathmatch != 0 {
        let p = gfx.need("WIMSTT");
        cv.pic(&p, 269 - p.w / 2, 45);
        cv.named(gfx, "WIKILRS", 10, 100);
        cv.named(gfx, "WIVCTMS", 5, 50);
        for i in 0..4 {
            if !m.plyr[i].inn {
                continue;
            }
            let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
            let b = gfx.need(&format!("STPB{i}"));
            cv.pic(&b, x - b.w / 2, 35);
            cv.pic(&b, 42 - b.w / 2, y);
            if i == m.pnum {
                cv.named(gfx, "STFDEAD0", x - b.w / 2, 35);
                cv.named(gfx, "STFST01", 42 - b.w / 2, y);
            }
            for j in 0..4 {
                if m.plyr[j].inn {
                    num(cv, gfx, 82 + 40 * j as i32 + h0.w, y + 10, w.dm[i][j], 2);
                }
            }
            num(cv, gfx, 269 + h0.w, y + 10, w.dmtotal[i], 2);
        }
    } else if g.netgame {
        let l = 32 + gfx.need("STFST01").w / 2 + if w.dofrags == 0 { 32 } else { 0 };
        let items = if gfx.pic("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        for (i, n) in ["WIOSTK", items, "WIOSTS", "WIFRGS"].iter().enumerate() {
            if i < 3 || w.dofrags != 0 {
                let p = gfx.need(n);
                cv.pic(&p, l + 64 * (i as i32 + 1) - p.w, 50);
            }
        }
        let mut y = 50 + gfx.need("WIOSTK").h;
        let pw = gfx.need("WIPCNT").w;
        for i in 0..4 {
            if !m.plyr[i].inn {
                continue;
            }
            let b = gfx.need(&format!("STPB{i}"));
            cv.pic(&b, l - b.w, y);
            if i == m.pnum {
                cv.named(gfx, "STFST01", l - b.w, y);
            }
            percent(cv, gfx, l + 64 - pw, y + 10, w.kills[i]);
            percent(cv, gfx, l + 128 - pw, y + 10, w.items[i]);
            percent(cv, gfx, l + 192 - pw, y + 10, w.secrets[i]);
            if w.dofrags != 0 {
                num(cv, gfx, l + 256, y + 10, w.frags[i], -1);
            }
            y += 33;
        }
    } else {
        let h = 3 * h0.h / 2;
        for (i, (n, v)) in [("WIOSTK", w.kills[0]), ("WIOSTI", w.items[0]), ("WISCRT2", w.secrets[0])].iter().enumerate() {
            let y = 50 + h * i as i32;
            cv.named(gfx, n, 50, y);
            percent(cv, gfx, 270, y, *v);
        }
        let y = 50 + 3 * h;
        cv.text(gfx, 50, y + (h0.h - 7) / 2, "PAINTED");
        percent(cv, gfx, 270, y, w.painted);
        cv.named(gfx, "WITIME", 16, 168);
        time(cv, gfx, 144, 168, w.time);
        if m.epsd < 3 {
            cv.named(gfx, "WIPAR", 176, 168);
            time(cv, gfx, 304, 168, w.par);
        }
    }
}

/// `last_end` is the number of the last picture of THE END. Returns true if its sound is due.
pub fn finale(cv: &mut Canvas, gfx: &Gfx, g: &Game, last_end: &mut i32) -> bool {
    let f = &g.fin;
    match f.stage {
        FinStage::Text => {
            let i = g.res.flat(&g.wad, &f.flat) as usize;
            let t = g.res.flattrans.get(i).copied().unwrap_or(0) as usize;
            cv.tiles(&gfx.flats[t], 0, 0, 320, 200);
            let n = ((f.clock - 10) / 3).max(0) as usize;
            let s: String = f.text.chars().take(n).collect();
            cv.lines(gfx, 10, 10, 11, &s);
        }
        FinStage::Art => match g.episode {
            1 => cv.named(gfx, if g.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }, 0, 0),
            2 => cv.named(gfx, "VICTORY2", 0, 0),
            3 => {
                let (a, b) = (gfx.need("PFUB2"), gfx.need("PFUB1"));
                let s = (320 - (f.clock - 230) / 2).clamp(0, 320);
                for x in 0..320 {
                    let c = x + s;
                    let (p, c) = if c < 320 { (&a, c) } else { (&b, c - 320) };
                    for y in 0..p.h.min(200) {
                        let i = (y * p.w + c) as usize;
                        if c < p.w && p.on[i] {
                            cv.put(x, y, p.px[i]);
                        }
                    }
                }
                if f.clock >= 1130 {
                    let n = ((f.clock - 1180) / 5).clamp(0, 6);
                    let n = if f.clock < 1180 { 0 } else { n };
                    cv.named(gfx, &format!("END{n}"), 108, 68);
                    let due = n > *last_end;
                    *last_end = n;
                    return due;
                }
                *last_end = 0;
            }
            4 => cv.named(gfx, "ENDPIC", 0, 0),
            _ => {}
        },
        FinStage::Cast => {
            let back = g.pat.texts.bg.get("BGCASTCALL").cloned().unwrap_or_default();
            cv.named(gfx, if back.is_empty() { "BOSSBACK" } else { &back }, 0, 0);
            let s = g.text(CAST[f.who].0);
            cv.text(gfx, 160 - width(gfx, &s) / 2, 180, &s);
            let st = &g.pat.states[f.state];
            if let Some(fr) = gfx.frames[st.sprite as usize].get((st.frame & 0x7FFF) as usize) {
                let p = &gfx.sprites[fr.lump[0] as usize];
                cv.pic_flip(p, 160, 170, fr.flip[0]);
            }
        }
    }
    false
}
