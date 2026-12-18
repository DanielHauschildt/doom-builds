//! Intermission (chapter 10 §5).
use crate::data::tables::*;
use crate::game::{Game, GameMode, BT_ATTACK, BT_USE};
use crate::ui::display::Frontend;
use crate::ui::font;
use crate::video::Screen;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Phase { #[default] Stats, Map, End }

#[derive(Clone, Copy, Default)]
struct WiAnim { ctr: i32, nexttic: i32 }

#[derive(Default)]
pub struct InterState {
    /// countdown of the map and end phases
    pub cnt: i32,
    /// the intermission clock
    pub bcnt: i32,
    pub phase: Phase,
    accelerate: bool,
    me: usize,
    sp_state: i32,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    cnt_frags: [i32; 4],
    cnt_time: i32,
    cnt_par: i32,
    cnt_pause: i32,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    /// kept from intermission to intermission (original mistakes, §5.5 and §5.7)
    dofrags: i32,
    pointeron: bool,
    anims: [WiAnim; 10],
}

const TICRATE: i32 = 35;

/// (period, pictures, x, y, level: Some(next map index) for episode 2 kind)
struct AnimDef { period: i32, n: i32, x: i32, y: i32, level: Option<i32> }

fn anim_defs(epsd: i32) -> Vec<AnimDef> {
    let a = |period, n, x, y, level| AnimDef { period, n, x, y, level };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter().map(|&(x, y)| a(11, 3, x, y, None)).collect(),
        1 => {
            let mut v: Vec<AnimDef> = (1..=7).map(|l| a(11, 1, 128, 136, Some(l))).collect();
            v.push(a(11, 3, 192, 144, Some(8)));
            v.push(a(11, 1, 128, 136, Some(8)));
            v
        }
        2 => vec![a(11, 3, 104, 168, None), a(11, 3, 40, 136, None), a(11, 3, 160, 96, None), a(11, 3, 104, 80, None),
                  a(11, 3, 120, 32, None), a(8, 3, 40, 0, None)],
        _ => vec![],
    }
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn doom2(g: &Game) -> bool { g.gamemode == GameMode::Commercial }
fn has_anims(g: &Game) -> bool { !doom2(g) && g.wminfo.epsd >= 0 && g.wminfo.epsd <= 2 }

fn sound(g: &mut Game, sfx: i32) { g.start_sound(None, sfx); }

fn init_animated_back(g: &mut Game) {
    if !has_anims(g) { return; }
    let defs = anim_defs(g.wminfo.epsd);
    for (i, d) in defs.iter().enumerate() {
        g.inter.anims[i].ctr = -1;
        g.inter.anims[i].nexttic = match d.level {
            None => g.inter.bcnt + 1 + (g.rng.m() % d.period),
            Some(_) => g.inter.bcnt + 1,
        };
    }
}

fn update_animated_back(g: &mut Game) {
    if !has_anims(g) { return; }
    let defs = anim_defs(g.wminfo.epsd);
    let st = &mut g.inter;
    for (i, d) in defs.iter().enumerate() {
        let a = &mut st.anims[i];
        if st.bcnt != a.nexttic { continue; }
        match d.level {
            None => {
                a.ctr += 1;
                if a.ctr >= d.n { a.ctr = 0; }
                a.nexttic = st.bcnt + d.period;
            }
            Some(l) => {
                if !(st.phase == Phase::Stats && i == 7) && g.wminfo.next == l {
                    a.ctr += 1;
                    if a.ctr == d.n { a.ctr -= 1; }
                    a.nexttic = st.bcnt + d.period;
                }
            }
        }
    }
}

fn frag_sum(g: &Game, i: usize) -> i32 {
    let p = &g.wminfo.plyr[i];
    let mut f = 0;
    for j in 0..4 { if g.playeringame[j] && i != j { f += p.frags[j]; } }
    f - p.frags[i]
}

/// The intermission starts (chapter 01 §6.2 step 6): `g.wminfo` is filled.
pub fn start(g: &mut Game) {
    let st = &mut g.inter;
    st.accelerate = false;
    st.cnt = 0;
    st.bcnt = 0;
    st.me = g.wminfo.pnum;
    if g.wminfo.maxkills == 0 { g.wminfo.maxkills = 1; }
    if g.wminfo.maxitems == 0 { g.wminfo.maxitems = 1; }
    if g.wminfo.maxsecret == 0 { g.wminfo.maxsecret = 1; }
    st.phase = Phase::Stats;
    st.cnt_pause = TICRATE;
    if g.deathmatch != 0 {
        st.sp_state = 1;
        for i in 0..4 {
            if g.playeringame[i] {
                for j in 0..4 { if g.playeringame[j] { st.dm_frags[i][j] = 0; } }
                st.dm_totals[i] = 0;
            }
        }
    } else if g.netgame {
        st.sp_state = 1;
        let mut d = st.dofrags;
        for i in 0..4 {
            if !g.playeringame[i] { continue; }
            let s = &mut g.inter;
            s.cnt_kills[i] = 0; s.cnt_items[i] = 0; s.cnt_secret[i] = 0; s.cnt_frags[i] = 0;
            d += frag_sum(g, i);
        }
        g.inter.dofrags = (d != 0) as i32;
    } else {
        st.sp_state = 1;
        st.cnt_kills[0] = -1; st.cnt_items[0] = -1; st.cnt_secret[0] = -1;
        st.cnt_time = -1; st.cnt_par = -1;
    }
    init_animated_back(g);
}

fn init_show_next_loc(g: &mut Game) {
    g.inter.phase = Phase::Map;
    g.inter.accelerate = false;
    g.inter.cnt = 4 * TICRATE;
    init_animated_back(g);
}

fn init_no_state(g: &mut Game) {
    g.inter.phase = Phase::End;
    g.inter.accelerate = false;
    g.inter.cnt = 10;
}

fn next_phase(g: &mut Game) { if doom2(g) { init_no_state(g) } else { init_show_next_loc(g) } }

fn update_stats(g: &mut Game) {
    update_animated_back(g);
    let me = g.inter.me;
    let p = g.wminfo.plyr[me].clone();
    let w = g.wminfo.clone();
    let st = &mut g.inter;
    let pistol = st.bcnt & 3 == 0;
    let (gk, gi, gs, gt, gp) = (p.skills * 100 / w.maxkills, p.sitems * 100 / w.maxitems, p.ssecret * 100 / w.maxsecret, p.stime / TICRATE, w.partime / TICRATE);
    if st.accelerate && st.sp_state != 10 {
        st.accelerate = false;
        st.cnt_kills[0] = gk; st.cnt_items[0] = gi; st.cnt_secret[0] = gs; st.cnt_time = gt;
        if w.epsd < 3 { st.cnt_par = gp; }
        st.sp_state = 10;
        sound(g, SFX_BAREXP);
    }
    let st = &mut g.inter;
    match st.sp_state {
        2 | 4 | 6 => {
            let (v, goal) = match st.sp_state { 2 => (&mut st.cnt_kills[0], gk), 4 => (&mut st.cnt_items[0], gi), _ => (&mut st.cnt_secret[0], gs) };
            *v += 2;
            let reached = *v >= goal;
            if reached { *v = goal; st.sp_state += 1; }
            if pistol { sound(g, SFX_PISTOL); }
            if reached { sound(g, SFX_BAREXP); }
        }
        8 => {
            if pistol { sound(g, SFX_PISTOL); }
            let st = &mut g.inter;
            st.cnt_time += 3;
            if st.cnt_time >= gt { st.cnt_time = gt; }
            st.cnt_par += 3;
            if st.cnt_par >= gp {
                st.cnt_par = gp;
                if st.cnt_time >= gt { st.sp_state += 1; sound(g, SFX_BAREXP); }
            }
        }
        10 => {
            if st.accelerate { sound(g, SFX_SGCOCK); next_phase(g); }
        }
        s if s & 1 == 1 => {
            st.cnt_pause -= 1;
            if st.cnt_pause == 0 { st.sp_state += 1; st.cnt_pause = TICRATE; }
        }
        _ => {}
    }
}

fn update_netgame_stats(g: &mut Game) {
    update_animated_back(g);
    let w = g.wminfo.clone();
    let goal = |i: usize, k: usize| match k { 0 => w.plyr[i].skills * 100 / w.maxkills, 1 => w.plyr[i].sitems * 100 / w.maxitems, _ => w.plyr[i].ssecret * 100 / w.maxsecret };
    let fs: Vec<i32> = (0..4).map(|i| frag_sum(g, i)).collect();
    let ing = g.playeringame;
    if g.inter.accelerate && g.inter.sp_state != 10 {
        let st = &mut g.inter;
        st.accelerate = false;
        for i in 0..4 {
            if !ing[i] { continue; }
            st.cnt_kills[i] = goal(i, 0); st.cnt_items[i] = goal(i, 1); st.cnt_secret[i] = goal(i, 2);
            if st.dofrags != 0 { st.cnt_frags[i] = fs[i]; }
        }
        st.sp_state = 10;
        sound(g, SFX_BAREXP);
    }
    let pistol = g.inter.bcnt & 3 == 0;
    let s = g.inter.sp_state;
    match s {
        2 | 4 | 6 => {
            if pistol { sound(g, SFX_PISTOL); }
            let st = &mut g.inter;
            let k = (s / 2 - 1) as usize;
            let mut still = false;
            for i in 0..4 {
                if !ing[i] { continue; }
                let v = match k { 0 => &mut st.cnt_kills[i], 1 => &mut st.cnt_items[i], _ => &mut st.cnt_secret[i] };
                *v += 2;
                if *v >= goal(i, k) { *v = goal(i, k); } else { still = true; }
            }
            if !still {
                st.sp_state += if s == 6 { 1 + 2 * (st.dofrags == 0) as i32 } else { 1 };
                sound(g, SFX_BAREXP);
            }
        }
        8 => {
            if pistol { sound(g, SFX_PISTOL); }
            let st = &mut g.inter;
            let mut still = false;
            for i in 0..4 {
                if !ing[i] { continue; }
                st.cnt_frags[i] += 1;
                if st.cnt_frags[i] >= fs[i] { st.cnt_frags[i] = fs[i]; } else { still = true; }
            }
            if !still { st.sp_state += 1; sound(g, SFX_PLDETH); }
        }
        10 => {
            if g.inter.accelerate { sound(g, SFX_SGCOCK); next_phase(g); }
        }
        s if s & 1 == 1 => {
            let st = &mut g.inter;
            st.cnt_pause -= 1;
            if st.cnt_pause == 0 { st.sp_state += 1; st.cnt_pause = TICRATE; }
        }
        _ => {}
    }
}

fn update_deathmatch_stats(g: &mut Game) {
    update_animated_back(g);
    let w = g.wminfo.clone();
    let fs: Vec<i32> = (0..4).map(|i| frag_sum(g, i)).collect();
    let ing = g.playeringame;
    if g.inter.accelerate && g.inter.sp_state != 4 {
        let st = &mut g.inter;
        st.accelerate = false;
        for i in 0..4 {
            if !ing[i] { continue; }
            for j in 0..4 { if ing[j] { st.dm_frags[i][j] = w.plyr[i].frags[j]; } }
            st.dm_totals[i] = fs[i];
        }
        st.sp_state = 4;
        sound(g, SFX_BAREXP);
    }
    let pistol = g.inter.bcnt & 3 == 0;
    match g.inter.sp_state {
        2 => {
            if pistol { sound(g, SFX_PISTOL); }
            let st = &mut g.inter;
            let mut still = false;
            for i in 0..4 {
                if !ing[i] { continue; }
                for j in 0..4 {
                    if ing[j] && st.dm_frags[i][j] != w.plyr[i].frags[j] {
                        if w.plyr[i].frags[j] < 0 { st.dm_frags[i][j] -= 1; } else { st.dm_frags[i][j] += 1; }
                        st.dm_frags[i][j] = st.dm_frags[i][j].clamp(-99, 99);
                        still = true;
                    }
                }
                st.dm_totals[i] = fs[i].clamp(-99, 99);
            }
            if !still { st.sp_state += 1; sound(g, SFX_BAREXP); }
        }
        4 => {
            if g.inter.accelerate { sound(g, SFX_SLOP); next_phase(g); }
        }
        s if s & 1 == 1 => {
            let st = &mut g.inter;
            st.cnt_pause -= 1;
            if st.cnt_pause == 0 { st.sp_state += 1; st.cnt_pause = TICRATE; }
        }
        _ => {}
    }
}

/// One tic (§5.2).
pub fn ticker(g: &mut Game) {
    g.inter.bcnt += 1;
    if g.inter.bcnt == 1 {
        let m = if doom2(g) { "dm2int" } else { "inter" };
        crate::sound::change_music(g, crate::sound::music_num(m), true);
    }
    // buttons
    for i in 0..4 {
        if !g.playeringame[i] { continue; }
        let b = g.players[i].cmd.buttons;
        let p = &mut g.players[i];
        if b & BT_ATTACK != 0 { if !p.attackdown { g.inter.accelerate = true; } p.attackdown = true; } else { p.attackdown = false; }
        if b & BT_USE != 0 { if !p.usedown { g.inter.accelerate = true; } p.usedown = true; } else { p.usedown = false; }
    }
    match g.inter.phase {
        Phase::Stats => {
            if g.deathmatch != 0 { update_deathmatch_stats(g); }
            else if g.netgame { update_netgame_stats(g); }
            else { update_stats(g); }
        }
        Phase::Map => {
            update_animated_back(g);
            g.inter.cnt -= 1;
            if g.inter.cnt == 0 || g.inter.accelerate { init_no_state(g); }
            else { g.inter.pointeron = (g.inter.cnt & 31) < 20; }
        }
        Phase::End => {
            update_animated_back(g);
            g.inter.cnt -= 1;
            if g.inter.cnt == 0 { g.world_done(); }
        }
    }
}

// ---------------------------------------------------------------- drawing

fn lname(g: &Game, map: i32) -> String {
    if doom2(g) { format!("CWILV{:02}", map) } else { format!("WILV{}{}", g.wminfo.epsd, map) }
}

/// Right-aligned number ending at x (§5.3); returns the new left x.
fn draw_num(g: &Game, scr: &mut Screen, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
    let fw = font::width_of(g, "WINUM0");
    if digits < 0 {
        if n == 0 { digits = 1; } else { digits = 0; let mut t = n; while t != 0 { t /= 10; digits += 1; } }
    }
    let neg = n < 0;
    if neg { n = -n; }
    if n == 1994 { return 0; }
    while digits > 0 {
        digits -= 1;
        x -= fw;
        font::draw(g, scr, x, y, &format!("WINUM{}", n % 10));
        n /= 10;
    }
    if neg && g.wad.check("WIMINUS").is_some() { x -= 8; font::draw(g, scr, x, y, "WIMINUS"); }
    x
}

fn draw_percent(g: &Game, scr: &mut Screen, x: i32, y: i32, p: i32) {
    if p < 0 { return; }
    font::draw(g, scr, x, y, "WIPCNT");
    draw_num(g, scr, x, y, p, -1);
}

fn draw_time(g: &Game, scr: &mut Screen, mut x: i32, y: i32, t: i32) {
    if t < 0 { return; }
    if t <= 61 * 59 {
        let cw = font::width_of(g, "WICOLON");
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = draw_num(g, scr, x, y, n, 2) - cw;
            div *= 60;
            if div == 60 || t / div != 0 { font::draw(g, scr, x, y, "WICOLON"); }
            if t / div == 0 { break; }
        }
    } else {
        let w = font::width_of(g, "WISUCKS");
        font::draw(g, scr, x - w, y, "WISUCKS");
    }
}

fn centered(g: &Game, scr: &mut Screen, y: i32, name: &str) {
    let w = font::width_of(g, name);
    font::draw(g, scr, (320 - w) / 2, y, name);
}

/// "Finished".
fn draw_lf(g: &Game, scr: &mut Screen) {
    let last = g.wminfo.last;
    if !doom2(g) || last < 32 {
        let n = lname(g, last);
        centered(g, scr, 2, &n);
        let y = 2 + 5 * font::height_of(g, &n) / 4;
        centered(g, scr, y, "WIF");
    } else if last == 32 {
        centered(g, scr, 2, "WIF");
    } else {
        crate::fatal(&format!("WI_drawLF: bad map MAP{}", last + 1));
    }
}

/// "Entering".
fn draw_el(g: &Game, scr: &mut Screen) {
    let n = lname(g, g.wminfo.next);
    centered(g, scr, 2, "WIENTER");
    let y = 2 + 5 * font::height_of(g, &n) / 4;
    centered(g, scr, y, &n);
}

fn slam_background(g: &Game, scr: &mut Screen) {
    let e = g.wminfo.epsd;
    let name = if !doom2(g) && (0..=2).contains(&e) { format!("WIMAP{}", e) } else { "INTERPIC".to_string() };
    font::draw(g, scr, 0, 0, &name);
}

fn draw_animated_back(g: &Game, scr: &mut Screen) {
    if !has_anims(g) { return; }
    let e = g.wminfo.epsd;
    for (i, d) in anim_defs(e).iter().enumerate() {
        let c = g.inter.anims[i].ctr;
        if c < 0 { continue; }
        let n = if e == 1 && i == 8 { format!("WIA1{:02}{:02}", 4, c) } else { format!("WIA{}{:02}{:02}", e, i, c) };
        font::draw(g, scr, d.x, d.y, &n);
    }
}

fn draw_on_lnode(g: &Game, scr: &mut Screen, n: i32, names: &[&str]) {
    let e = g.wminfo.epsd as usize;
    if !(0..9).contains(&n) { return; }
    let (x, y) = LNODES[e][n as usize];
    for name in names {
        let Some(l) = g.wad.check(name) else { continue };
        let (w, h, lo, to) = crate::video::patch_size(g.wad.data(l));
        let (left, top) = (x - lo, y - to);
        if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
            scr.draw_patch(x, y, g.wad.data(l));
            return;
        }
    }
}

fn draw_show_next_loc(g: &Game, scr: &mut Screen) {
    slam_background(g, scr);
    draw_animated_back(g, scr);
    let w = g.wminfo.clone();
    if !doom2(g) {
        if w.epsd > 2 { draw_el(g, scr); return; }
        let last = if w.last == 8 { w.next - 1 } else { w.last };
        for i in 0..=last { draw_on_lnode(g, scr, i, &["WISPLAT"]); }
        if w.didsecret { draw_on_lnode(g, scr, 8, &["WISPLAT"]); }
        if g.inter.pointeron { draw_on_lnode(g, scr, w.next, &["WIURH0", "WIURH1"]); }
    }
    if !doom2(g) || w.next != 30 { draw_el(g, scr); }
}

fn draw_stats(g: &Game, scr: &mut Screen) {
    let lh = 3 * font::height_of(g, "WINUM0") / 2;
    slam_background(g, scr);
    draw_animated_back(g, scr);
    draw_lf(g, scr);
    let st = &g.inter;
    font::draw(g, scr, 50, 50, "WIOSTK");
    draw_percent(g, scr, 270, 50, st.cnt_kills[0]);
    font::draw(g, scr, 50, 50 + lh, "WIOSTI");
    draw_percent(g, scr, 270, 50 + lh, st.cnt_items[0]);
    font::draw(g, scr, 50, 50 + 2 * lh, "WISCRT2");
    draw_percent(g, scr, 270, 50 + 2 * lh, st.cnt_secret[0]);
    font::draw(g, scr, 16, 168, "WITIME");
    draw_time(g, scr, 160 - 16, 168, st.cnt_time);
    if g.wminfo.epsd < 3 {
        font::draw(g, scr, 160 + 16, 168, "WIPAR");
        draw_time(g, scr, 320 - 16, 168, st.cnt_par);
    }
}

fn draw_netgame_stats(g: &Game, scr: &mut Screen) {
    let st = &g.inter;
    let pw = font::width_of(g, "WIPCNT");
    slam_background(g, scr);
    draw_animated_back(g, scr);
    draw_lf(g, scr);
    let sx = 32 + font::width_of(g, "STFST01") / 2 + if st.dofrags == 0 { 32 } else { 0 };
    let items = if g.wad.check("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
    font::draw(g, scr, sx + 64 - font::width_of(g, "WIOSTK"), 50, "WIOSTK");
    font::draw(g, scr, sx + 128 - font::width_of(g, items), 50, items);
    font::draw(g, scr, sx + 192 - font::width_of(g, "WIOSTS"), 50, "WIOSTS");
    if st.dofrags != 0 { font::draw(g, scr, sx + 256 - font::width_of(g, "WIFRGS"), 50, "WIFRGS"); }
    let mut y = 50 + font::height_of(g, "WIOSTK");
    for i in 0..4 {
        if !g.playeringame[i] { continue; }
        let pn = format!("STPB{}", i);
        let pwid = font::width_of(g, &pn);
        font::draw(g, scr, sx - pwid, y, &pn);
        if i == st.me { font::draw(g, scr, sx - pwid, y, "STFST01"); }
        draw_percent(g, scr, sx + 64 - pw, y + 10, st.cnt_kills[i]);
        draw_percent(g, scr, sx + 128 - pw, y + 10, st.cnt_items[i]);
        draw_percent(g, scr, sx + 192 - pw, y + 10, st.cnt_secret[i]);
        if st.dofrags != 0 { draw_num(g, scr, sx + 256, y + 10, st.cnt_frags[i], -1); }
        y += 33;
    }
}

fn draw_deathmatch_stats(g: &Game, scr: &mut Screen) {
    let st = &g.inter;
    slam_background(g, scr);
    draw_animated_back(g, scr);
    draw_lf(g, scr);
    font::draw(g, scr, 269 - font::width_of(g, "WIMSTT") / 2, 45, "WIMSTT");
    font::draw(g, scr, 10, 100, "WIKILRS");
    font::draw(g, scr, 5, 50, "WIVCTMS");
    let (mut x, mut y) = (82, 68);
    for i in 0..4 {
        if g.playeringame[i] {
            let pn = format!("STPB{}", i);
            let hw = font::width_of(g, &pn) / 2;
            font::draw(g, scr, x - hw, 35, &pn);
            font::draw(g, scr, 42 - hw, y, &pn);
            if i == st.me {
                font::draw(g, scr, x - hw, 35, "STFDEAD0");
                font::draw(g, scr, 42 - hw, y, "STFST01");
            }
        }
        x += 40;
        y += 33;
    }
    let w = font::width_of(g, "WINUM0");
    let mut y = 68 + 10;
    for i in 0..4 {
        let mut x = 82;
        if g.playeringame[i] {
            for j in 0..4 {
                if g.playeringame[j] { draw_num(g, scr, x + w, y, st.dm_frags[i][j], 2); }
                x += 40;
            }
            draw_num(g, scr, 269 + w, y, st.dm_totals[i], 2);
        }
        y += 33;
    }
}

pub fn drawer(g: &mut Game, f: &mut Frontend) {
    let scr = &mut f.screen;
    match g.inter.phase {
        Phase::Stats => {
            if g.deathmatch != 0 { draw_deathmatch_stats(g, scr); }
            else if g.netgame { draw_netgame_stats(g, scr); }
            else { draw_stats(g, scr); }
        }
        Phase::Map => draw_show_next_loc(g, scr),
        Phase::End => { g.inter.pointeron = true; draw_show_next_loc(g, scr); }
    }
}
