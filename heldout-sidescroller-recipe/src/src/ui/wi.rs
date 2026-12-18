//! Intermission (chapter 10 §5).
use super::draw::*;
use crate::data::sound_num;
use crate::game::*;
use crate::render::Frame;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum WiPhase { #[default] Stats, Map, End }

#[derive(Clone, Copy, Default, Debug)]
pub struct Anim { pub ctr: i32, pub nexttic: i32 }

#[derive(Clone, Default, Debug)]
pub struct WiState {
    pub phase: WiPhase,
    pub bcnt: i32,
    pub accelerate: bool,
    pub cnt: i32,
    pub state: i32,
    pub cnt_pause: i32,
    pub pointer_on: bool,
    pub kills: [i32; 4], pub items: [i32; 4], pub secret: [i32; 4], pub frags: [i32; 4],
    pub time: i32, pub par: i32,
    pub dofrags: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub anims: Vec<Anim>,
}

/// (pictures, period, x, y) of the animations of episodes 1 to 3 (§5.7).
fn anim_defs(epsd: i32) -> Vec<(i32, i32, i32, i32)> {
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
            .iter().map(|&(x, y)| (3, 11, x, y)).collect(),
        1 => {
            let mut v: Vec<_> = (0..7).map(|_| (1, 11, 128, 136)).collect();
            v.push((3, 11, 192, 144));
            v.push((1, 11, 128, 136));
            v
        }
        2 => [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)].iter().enumerate()
            .map(|(i, &(x, y))| (3, if i == 5 { 8 } else { 11 }, x, y)).collect(),
        _ => vec![],
    }
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

impl Game {
    fn wsnd(&mut self, n: &str) { self.start_sound(None, sound_num(n)); }

    fn frag_sum(&self, i: usize) -> i32 {
        let pl = &self.wminfo.plyr;
        let mut f = 0;
        for j in 0..4 { if pl[j].ingame && j != i { f += pl[i].frags[j]; } }
        f - pl[i].frags[i]
    }

    fn init_anims(&mut self) {
        let e = self.wminfo.epsd;
        let mut v = Vec::new();
        if self.mode != Mode::Commercial {
            for (n, period, _, _) in anim_defs(e) {
                let _ = n;
                let nexttic = if e == 1 { self.ui.wi.bcnt + 1 } else { self.ui.wi.bcnt + 1 + (self.rng.m() % period) };
                v.push(Anim { ctr: -1, nexttic });
            }
        }
        self.ui.wi.anims = v;
    }

    fn update_anims(&mut self) {
        if self.mode == Mode::Commercial || self.wminfo.epsd > 2 { return; }
        let defs = anim_defs(self.wminfo.epsd);
        let bcnt = self.ui.wi.bcnt;
        let stats = self.ui.wi.phase == WiPhase::Stats;
        let next = self.wminfo.next;
        for (i, a) in self.ui.wi.anims.iter_mut().enumerate() {
            if bcnt != a.nexttic { continue; }
            let (n, period, _, _) = defs[i];
            if self.wminfo.epsd != 1 {
                a.ctr += 1;
                if a.ctr >= n { a.ctr = 0; }
                a.nexttic = bcnt + period;
            } else {
                let data1 = if i < 7 { i as i32 + 1 } else { 8 };
                if !(stats && i == 7) && next == data1 {
                    a.ctr += 1;
                    if a.ctr == n { a.ctr -= 1; }
                    a.nexttic = bcnt + period;
                }
            }
        }
    }

    pub fn wi_start(&mut self) {
        let w = &mut self.ui.wi;
        w.bcnt = 0;
        w.accelerate = false;
        w.phase = WiPhase::Stats;
        w.state = 1;
        w.cnt_pause = 35;
        if self.wminfo.maxkills == 0 { self.wminfo.maxkills = 1; }
        if self.wminfo.maxitems == 0 { self.wminfo.maxitems = 1; }
        if self.wminfo.maxsecret == 0 { self.wminfo.maxsecret = 1; }
        if self.deathmatch != 0 {
            w.dm_frags = [[0; 4]; 4];
            w.dm_totals = [0; 4];
        } else if self.netgame {
            w.kills = [0; 4]; w.items = [0; 4]; w.secret = [0; 4]; w.frags = [0; 4];
            let mut d = self.ui.wi.dofrags;
            for i in 0..4 { if self.wminfo.plyr[i].ingame { d += self.frag_sum(i); } }
            self.ui.wi.dofrags = (d != 0) as i32;
        } else {
            w.kills = [-1; 4]; w.items = [-1; 4]; w.secret = [-1; 4];
            w.time = -1; w.par = -1;
        }
        self.init_anims();
    }

    fn init_show_next_loc(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::Map;
        w.accelerate = false;
        w.cnt = 140;
        self.init_anims();
    }
    fn init_no_state(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::End;
        w.accelerate = false;
        w.cnt = 10;
    }
    fn after_stats(&mut self) {
        if self.mode == Mode::Commercial { self.init_no_state(); } else { self.init_show_next_loc(); }
    }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            let m = if self.mode == Mode::Commercial { "dm2int" } else { "inter" };
            self.change_music(Game::music_num(m), true);
        }
        for i in 0..4 {
            if !self.playeringame[i] { continue; }
            let b = self.players[i].cmd.buttons;
            let pl = &mut self.players[i];
            if b & BT_ATTACK != 0 { if !pl.attackdown { self.ui.wi.accelerate = true; } pl.attackdown = true; } else { pl.attackdown = false; }
            if b & BT_USE != 0 { if !pl.usedown { self.ui.wi.accelerate = true; } pl.usedown = true; } else { pl.usedown = false; }
        }
        match self.ui.wi.phase {
            WiPhase::Stats => {
                self.update_anims();
                if self.deathmatch != 0 { self.update_dm(); } else if self.netgame { self.update_net(); } else { self.update_sp(); }
            }
            WiPhase::Map => {
                self.update_anims();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accelerate { self.init_no_state(); }
                else { self.ui.wi.pointer_on = (self.ui.wi.cnt & 31) < 20; }
            }
            WiPhase::End => {
                self.update_anims();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 { self.world_done(); }
            }
        }
    }

    fn update_sp(&mut self) {
        let me = self.wminfo.pnum as usize;
        let pl = self.wminfo.plyr[me];
        let gk = pl.skills * 100 / self.wminfo.maxkills;
        let gi = pl.sitems * 100 / self.wminfo.maxitems;
        let gs = pl.ssecret * 100 / self.wminfo.maxsecret;
        let gt = pl.stime / 35;
        let gp = self.wminfo.partime / 35;
        let bcnt = self.ui.wi.bcnt;
        if self.ui.wi.accelerate && self.ui.wi.state != 10 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            w.kills[0] = gk; w.items[0] = gi; w.secret[0] = gs; w.time = gt; w.par = gp;
            w.state = 10;
            self.wsnd("barexp");
            return;
        }
        let st = self.ui.wi.state;
        match st {
            2 | 4 | 6 => {
                if bcnt & 3 == 0 { self.wsnd("pistol"); }
                let (v, goal) = match st { 2 => (&mut self.ui.wi.kills[0], gk), 4 => (&mut self.ui.wi.items[0], gi), _ => (&mut self.ui.wi.secret[0], gs) };
                *v += 2;
                if *v >= goal { *v = goal; self.wsnd("barexp"); self.ui.wi.state += 1; }
            }
            8 => {
                if bcnt & 3 == 0 { self.wsnd("pistol"); }
                let w = &mut self.ui.wi;
                w.time += 3;
                if w.time >= gt { w.time = gt; }
                w.par += 3;
                if w.par >= gp {
                    w.par = gp;
                    if w.time >= gt { self.wsnd("barexp"); self.ui.wi.state += 1; }
                }
            }
            10 => {
                if self.ui.wi.accelerate { self.wsnd("sgcock"); self.after_stats(); }
            }
            _ => {
                let w = &mut self.ui.wi;
                w.cnt_pause -= 1;
                if w.cnt_pause == 0 { w.state += 1; w.cnt_pause = 35; }
            }
        }
    }

    fn update_net(&mut self) {
        let bcnt = self.ui.wi.bcnt;
        let ingame: Vec<usize> = (0..4).filter(|&i| self.wminfo.plyr[i].ingame).collect();
        let goal = |g: &Game, i: usize, k: i32| -> i32 {
            let p = &g.wminfo.plyr[i];
            match k { 0 => p.skills * 100 / g.wminfo.maxkills, 1 => p.sitems * 100 / g.wminfo.maxitems, _ => p.ssecret * 100 / g.wminfo.maxsecret }
        };
        if self.ui.wi.accelerate && self.ui.wi.state != 10 {
            self.ui.wi.accelerate = false;
            for &i in &ingame {
                let (a, b, c, d) = (goal(self, i, 0), goal(self, i, 1), goal(self, i, 2), self.frag_sum(i));
                let w = &mut self.ui.wi;
                w.kills[i] = a; w.items[i] = b; w.secret[i] = c;
                if w.dofrags != 0 { w.frags[i] = d; }
            }
            self.wsnd("barexp");
            self.ui.wi.state = 10;
        }
        let st = self.ui.wi.state;
        match st {
            2 | 4 | 6 => {
                if bcnt & 3 == 0 { self.wsnd("pistol"); }
                let k = (st / 2 - 1) as i32;
                let mut still = false;
                for &i in &ingame {
                    let gl = goal(self, i, k);
                    let w = &mut self.ui.wi;
                    let v = match k { 0 => &mut w.kills[i], 1 => &mut w.items[i], _ => &mut w.secret[i] };
                    *v += 2;
                    if *v >= gl { *v = gl; } else { still = true; }
                }
                if !still {
                    self.wsnd("barexp");
                    if st == 6 { self.ui.wi.state += 1 + 2 * (self.ui.wi.dofrags == 0) as i32; } else { self.ui.wi.state += 1; }
                }
            }
            8 => {
                if bcnt & 3 == 0 { self.wsnd("pistol"); }
                let mut still = false;
                for &i in &ingame {
                    let fs = self.frag_sum(i);
                    let w = &mut self.ui.wi;
                    w.frags[i] += 1;
                    if w.frags[i] >= fs { w.frags[i] = fs; } else { still = true; }
                }
                if !still { self.wsnd("pldeth"); self.ui.wi.state += 1; }
            }
            10 => { if self.ui.wi.accelerate { self.wsnd("sgcock"); self.after_stats(); } }
            _ => {
                let w = &mut self.ui.wi;
                w.cnt_pause -= 1;
                if w.cnt_pause == 0 { w.state += 1; w.cnt_pause = 35; }
            }
        }
    }

    fn update_dm(&mut self) {
        let bcnt = self.ui.wi.bcnt;
        let ingame: Vec<usize> = (0..4).filter(|&i| self.wminfo.plyr[i].ingame).collect();
        if self.ui.wi.accelerate && self.ui.wi.state != 4 {
            self.ui.wi.accelerate = false;
            for &i in &ingame {
                for &j in &ingame { self.ui.wi.dm_frags[i][j] = self.wminfo.plyr[i].frags[j]; }
                self.ui.wi.dm_totals[i] = self.frag_sum(i);
            }
            self.wsnd("barexp");
            self.ui.wi.state = 4;
        }
        match self.ui.wi.state {
            2 => {
                if bcnt & 3 == 0 { self.wsnd("pistol"); }
                let mut still = false;
                for &i in &ingame {
                    for &j in &ingame {
                        let goal = self.wminfo.plyr[i].frags[j];
                        let v = &mut self.ui.wi.dm_frags[i][j];
                        if *v != goal {
                            if goal < 0 { *v -= 1; } else { *v += 1; }
                            *v = (*v).clamp(-99, 99);
                            still = true;
                        }
                    }
                    let t = self.frag_sum(i).clamp(-99, 99);
                    self.ui.wi.dm_totals[i] = t;
                }
                if !still { self.wsnd("barexp"); self.ui.wi.state += 1; }
            }
            4 => { if self.ui.wi.accelerate { self.wsnd("slop"); self.after_stats(); } }
            _ => {
                let w = &mut self.ui.wi;
                w.cnt_pause -= 1;
                if w.cnt_pause == 0 { w.state += 1; w.cnt_pause = 35; }
            }
        }
    }
}

// ---------- drawing ----------
fn pic(g: &Game, name: &str) -> std::rc::Rc<crate::wad::Pic> {
    g.res.pic(name).unwrap_or_else(|| crate::fatal(&format!("missing graphic {}", name)))
}
fn centered(g: &Game, f: &mut Frame, y: i32, name: &str) -> i32 {
    let p = pic(g, name);
    patch(f, (320 - p.w) / 2, y, &p, false);
    p.h
}
fn lname(g: &Game, map: i32) -> String {
    if g.mode == Mode::Commercial { format!("CWILV{:02}", map) } else { format!("WILV{}{}", g.wminfo.epsd, map) }
}

/// Right-aligned number (§5.3); returns the new left x.
fn wi_num(g: &Game, f: &mut Frame, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
    let fw = pic(g, "WINUM0").w;
    if digits < 0 {
        if n == 0 { digits = 1; } else { digits = 0; let mut t = n; while t != 0 { t /= 10; digits += 1; } }
    }
    let neg = n < 0;
    if neg { n = n.wrapping_neg(); }
    if n == 1994 { return 0; }
    while digits > 0 {
        digits -= 1;
        x -= fw;
        patch(f, x, y, &pic(g, &format!("WINUM{}", (n % 10).abs())), false);
        n /= 10;
    }
    if neg { if let Some(m) = g.res.pic("WIMINUS") { x -= 8; patch(f, x, y, &m, false); } }
    x
}
fn wi_percent(g: &Game, f: &mut Frame, x: i32, y: i32, p: i32) {
    if p < 0 { return; }
    patch(f, x, y, &pic(g, "WIPCNT"), false);
    wi_num(g, f, x, y, p, -1);
}
fn wi_time(g: &Game, f: &mut Frame, mut x: i32, y: i32, t: i32) {
    if t < 0 { return; }
    if t <= 61 * 59 {
        let colon = pic(g, "WICOLON");
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = wi_num(g, f, x, y, n, 2) - colon.w;
            div *= 60;
            if div == 60 || t / div != 0 { patch(f, x, y, &colon, false); }
            if t / div == 0 { break; }
        }
    } else {
        let s = pic(g, "WISUCKS");
        patch(f, x - s.w, y, &s, false);
    }
}

fn draw_finished(g: &Game, f: &mut Frame) {
    let last = g.wminfo.last;
    if g.mode != Mode::Commercial || last < 32 {
        let h = centered(g, f, 2, &lname(g, last));
        centered(g, f, 2 + 5 * h / 4, "WIF");
    } else if last == 32 {
        centered(g, f, 2, "WIF");
    } else {
        crate::fatal(&format!("intermission: bad last map {}", last + 1));
    }
}
fn draw_entering(g: &Game, f: &mut Frame) {
    if g.mode == Mode::Commercial && g.wminfo.next == 30 { return; }
    centered(g, f, 2, "WIENTER");
    let name = lname(g, g.wminfo.next);
    let h = pic(g, &name).h;
    centered(g, f, 2 + 5 * h / 4, &name);
}

fn draw_background(g: &Game, f: &mut Frame) {
    let bg = if g.mode != Mode::Commercial && g.wminfo.epsd < 3 { format!("WIMAP{}", g.wminfo.epsd) } else { "INTERPIC".into() };
    patch(f, 0, 0, &pic(g, &bg), false);
    if g.mode == Mode::Commercial || g.wminfo.epsd > 2 { return; }
    let e = g.wminfo.epsd;
    for (i, a) in g.ui.wi.anims.iter().enumerate() {
        if a.ctr < 0 { continue; }
        let (_, _, x, y) = anim_defs(e)[i];
        let num = if e == 1 && i == 8 { 4 } else { i };
        patch(f, x, y, &pic(g, &format!("WIA{}{:02}{:02}", e, num, a.ctr)), false);
    }
}

fn on_lnode(g: &Game, f: &mut Frame, n: usize, names: &[&str]) {
    let (x, y) = LNODES[g.wminfo.epsd as usize][n];
    for nm in names {
        let Some(p) = g.res.pic(nm) else { continue };
        let left = x - p.left; let top = y - p.top;
        if left >= 0 && left + p.w < 320 && top >= 0 && top + p.h < 200 { patch(f, x, y, &p, false); return; }
    }
}

pub fn draw_intermission(g: &Game, f: &mut Frame) {
    let w = &g.ui.wi;
    match w.phase {
        WiPhase::Stats => {
            draw_background(g, f);
            draw_finished(g, f);
            if g.deathmatch != 0 { draw_dm(g, f); } else if g.netgame { draw_net(g, f); } else {
                let lh = 3 * pic(g, "WINUM0").h / 2;
                patch(f, 50, 50, &pic(g, "WIOSTK"), false); wi_percent(g, f, 270, 50, w.kills[0]);
                patch(f, 50, 50 + lh, &pic(g, "WIOSTI"), false); wi_percent(g, f, 270, 50 + lh, w.items[0]);
                patch(f, 50, 50 + 2 * lh, &pic(g, "WISCRT2"), false); wi_percent(g, f, 270, 50 + 2 * lh, w.secret[0]);
                patch(f, 16, 168, &pic(g, "WITIME"), false); wi_time(g, f, 144, 168, w.time);
                if g.wminfo.epsd < 3 { patch(f, 176, 168, &pic(g, "WIPAR"), false); wi_time(g, f, 304, 168, w.par); }
            }
        }
        WiPhase::Map | WiPhase::End => {
            draw_background(g, f);
            let pointer = w.phase == WiPhase::End || w.pointer_on;
            if g.mode != Mode::Commercial {
                if g.wminfo.epsd > 2 { draw_entering(g, f); return; }
                let last = if g.wminfo.last == 8 { g.wminfo.next - 1 } else { g.wminfo.last };
                for i in 0..=last.max(-1) { if i >= 0 { on_lnode(g, f, i as usize, &["WISPLAT"]); } }
                if g.wminfo.didsecret { on_lnode(g, f, 8, &["WISPLAT"]); }
                if pointer { on_lnode(g, f, g.wminfo.next as usize, &["WIURH0", "WIURH1"]); }
            }
            draw_entering(g, f);
        }
    }
}

fn draw_net(g: &Game, f: &mut Frame) {
    let w = &g.ui.wi;
    let star = pic(g, "STFST01");
    let sx = 32 + star.w / 2 + if w.dofrags == 0 { 32 } else { 0 };
    let kills = pic(g, "WIOSTK");
    let items = pic(g, if g.res.pic("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" });
    let secret = pic(g, "WIOSTS");
    patch(f, sx + 64 - kills.w, 50, &kills, false);
    patch(f, sx + 128 - items.w, 50, &items, false);
    patch(f, sx + 192 - secret.w, 50, &secret, false);
    if w.dofrags != 0 { let fr = pic(g, "WIFRGS"); patch(f, sx + 256 - fr.w, 50, &fr, false); }
    let pw = pic(g, "WIPCNT").w;
    let mut y = 50 + kills.h;
    for i in 0..4 {
        if !g.wminfo.plyr[i].ingame { continue; }
        let p = pic(g, &format!("STPB{}", i));
        patch(f, sx - p.w, y, &p, false);
        if i as i32 == g.wminfo.pnum { patch(f, sx - p.w, y, &star, false); }
        wi_percent(g, f, sx + 64 - pw, y + 10, w.kills[i]);
        wi_percent(g, f, sx + 128 - pw, y + 10, w.items[i]);
        wi_percent(g, f, sx + 192 - pw, y + 10, w.secret[i]);
        if w.dofrags != 0 { wi_num(g, f, sx + 256, y + 10, w.frags[i], -1); }
        y += 33;
    }
}

fn draw_dm(g: &Game, f: &mut Frame) {
    let w = &g.ui.wi;
    let total = pic(g, "WIMSTT");
    patch(f, 269 - total.w / 2, 45, &total, false);
    patch(f, 10, 100, &pic(g, "WIKILRS"), false);
    patch(f, 5, 50, &pic(g, "WIVCTMS"), false);
    for i in 0..4 {
        let (x, y) = (82 + 40 * i as i32, 68 + 33 * i as i32);
        if !g.wminfo.plyr[i].ingame { continue; }
        let p = pic(g, &format!("STPB{}", i));
        patch(f, x - p.w / 2, 35, &p, false);
        patch(f, 42 - p.w / 2, y, &p, false);
        if i as i32 == g.wminfo.pnum {
            patch(f, x - p.w / 2, 35, &pic(g, "STFDEAD0"), false);
            patch(f, 42 - p.w / 2, y, &pic(g, "STFST01"), false);
        }
    }
    let nw = pic(g, "WINUM0").w;
    for i in 0..4 {
        let y = 68 + 10 + 33 * i as i32;
        if !g.wminfo.plyr[i].ingame { continue; }
        let mut x = 82;
        for j in 0..4 {
            if g.wminfo.plyr[j].ingame { wi_num(g, f, x + nw, y, w.dm_frags[i][j], 2); }
            x += 40;
        }
        wi_num(g, f, 269 + nw, y, w.dm_totals[i], 2);
    }
}
