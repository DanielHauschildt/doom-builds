//! Intermission pictures (chapter 10 §5) and its animations (§5.7), plus the paint row PAINTED.
use super::gfx::*;
use crate::game::wi::{WiKind, WiPhase};
use crate::game::*;

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

#[derive(Clone, Copy, Default)]
struct Anim {
    /// 0 always, 1 level
    kind: i32,
    period: i32,
    nanims: i32,
    x: i32,
    y: i32,
    data1: i32,
    ctr: i32,
    nexttic: i32,
    /// graphic index used (anim 8 of episode 2 uses that of 4)
    gfx: i32,
}

#[derive(Default)]
pub struct InterAnims {
    anims: Vec<Anim>,
    epsd: i32,
    last_phase: Option<WiPhase>,
    last_bcnt: i32,
}

fn anims_for(epsd: i32) -> Vec<Anim> {
    let a = |kind, period, n, x, y, data1| Anim { kind, period, nanims: n, x, y, data1, ctr: -1, nexttic: 0, gfx: -1 };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)].iter().map(|&(x, y)| a(0, 11, 3, x, y, 0)).collect(),
        1 => {
            let mut v: Vec<Anim> = (0..7).map(|n| a(1, 11, 1, 128, 136, n + 1)).collect();
            v.push(a(1, 11, 3, 192, 144, 8));
            let mut last = a(1, 11, 1, 128, 136, 8);
            last.gfx = 4;
            v.push(last);
            v
        }
        2 => {
            let pos = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)];
            pos.iter().enumerate().map(|(i, &(x, y))| a(0, if i == 5 { 8 } else { 11 }, 3, x, y, 0)).collect()
        }
        _ => vec![],
    }
}

impl InterAnims {
    fn setup(&mut self, g: &mut Game, bcnt: i32) {
        self.epsd = g.wminfo.epsd;
        self.anims = if g.commercial || g.wminfo.epsd > 2 { vec![] } else { anims_for(g.wminfo.epsd) };
        for a in self.anims.iter_mut() {
            a.ctr = -1;
            if a.kind == 0 {
                a.nexttic = bcnt + 1 + g.rng.m_random() % a.period;
            } else {
                a.nexttic = bcnt + 1;
            }
        }
    }
    fn update(&mut self, g: &Game) {
        let bcnt = g.wi.bcnt;
        let next = g.wminfo.next;
        let stats = g.wi.phase == WiPhase::Stats;
        for (i, a) in self.anims.iter_mut().enumerate() {
            if bcnt != a.nexttic {
                continue;
            }
            if a.kind == 0 {
                a.ctr += 1;
                if a.ctr >= a.nanims {
                    a.ctr = 0;
                }
                a.nexttic = bcnt + a.period;
            } else {
                if stats && i == 7 {
                    continue;
                }
                if next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = bcnt + a.period;
                }
            }
        }
    }
    /// Once per tic while the intermission runs.
    pub fn tick(&mut self, g: &mut Game) {
        if g.gamestate != GameState::Intermission {
            self.last_phase = None;
            return;
        }
        let phase = g.wi.phase;
        if self.last_phase.is_none() || (g.wi.bcnt < self.last_bcnt) {
            // statistics began (in the tic before this one's counting)
            self.setup(g, g.wi.bcnt - 1);
            self.update(g);
        } else if phase == WiPhase::ShowNext && self.last_phase == Some(WiPhase::Stats) {
            self.setup(g, g.wi.bcnt);
        } else {
            self.update(g);
        }
        self.last_phase = Some(phase);
        self.last_bcnt = g.wi.bcnt;
    }

    fn draw_anims(&self, cv: &mut Canvas, g: &Game) {
        for (i, a) in self.anims.iter().enumerate() {
            if a.ctr >= 0 {
                let n = if a.gfx >= 0 { a.gfx } else { i as i32 };
                cv.named(g, a.x, a.y, &format!("WIA{}{:02}{:02}", self.epsd, n, a.ctr));
            }
        }
    }

    // ------------------------------------------------------------- numbers

    fn num(cv: &mut Canvas, g: &Game, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let Some(d0) = lump(g, "WINUM0") else { return x };
        let fw = patch_w(d0);
        let mut digits = digits;
        let mut n = n;
        if digits < 0 {
            if n == 0 {
                digits = 1;
            } else {
                digits = 0;
                let mut t = n.abs();
                while t != 0 {
                    t /= 10;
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
        let mut x = x;
        while digits > 0 {
            x -= fw;
            cv.named(g, x, y, &format!("WINUM{}", n % 10));
            n /= 10;
            digits -= 1;
        }
        if neg {
            if let Some(m) = lump(g, "WIMINUS") {
                x -= 8;
                cv.patch(x, y, m);
            }
        }
        x
    }
    fn percent(cv: &mut Canvas, g: &Game, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        cv.named(g, x, y, "WIPCNT");
        Self::num(cv, g, x, y, p, -1);
    }
    fn time(cv: &mut Canvas, g: &Game, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let colon_w = lump(g, "WICOLON").map(patch_w).unwrap_or(0);
            let mut div = 1;
            let mut x = x;
            loop {
                let n = (t / div) % 60;
                x = Self::num(cv, g, x, y, n, 2) - colon_w;
                div *= 60;
                if div == 60 || t / div != 0 {
                    cv.named(g, x, y, "WICOLON");
                }
                if t / div == 0 {
                    break;
                }
            }
        } else if let Some(s) = lump(g, "WISUCKS") {
            cv.patch(x - patch_w(s), y, s);
        }
    }

    fn lvname(g: &Game, map: i32) -> String {
        if g.commercial {
            format!("CWILV{:02}", map)
        } else {
            format!("WILV{}{}", g.wminfo.epsd, map)
        }
    }
    fn finished(cv: &mut Canvas, g: &Game) {
        let mut y = 2;
        if let Some(p) = lump(g, &Self::lvname(g, g.wminfo.last)).filter(|_| !(g.commercial && g.wminfo.last >= 32)) {
            cv.patch((320 - patch_w(p)) / 2, y, p);
            y += 5 * patch_h(p) / 4;
        }
        if let Some(f) = lump(g, "WIF") {
            cv.patch((320 - patch_w(f)) / 2, y, f);
        }
    }
    fn entering(cv: &mut Canvas, g: &Game) {
        if g.commercial && g.wminfo.next == 30 {
            return;
        }
        if let Some(e) = lump(g, "WIENTER") {
            cv.patch((320 - patch_w(e)) / 2, 2, e);
            if let Some(p) = lump(g, &Self::lvname(g, g.wminfo.next)) {
                cv.patch((320 - patch_w(p)) / 2, 2 + 5 * patch_h(p) / 4, p);
            }
        }
    }

    pub fn draw(&self, cv: &mut Canvas, g: &Game, font: &Font) {
        let bg = if g.commercial || g.wminfo.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", g.wminfo.epsd) };
        cv.named(g, 0, 0, &bg);
        self.draw_anims(cv, g);
        let w = &g.wi;
        match w.phase {
            WiPhase::Stats => match w.kind {
                WiKind::Single => {
                    Self::finished(cv, g);
                    let h = 3 * lump(g, "WINUM0").map(patch_h).unwrap_or(12) / 2;
                    cv.named(g, 50, 50, "WIOSTK");
                    Self::percent(cv, g, 270, 50, w.cnt_kills[0]);
                    cv.named(g, 50, 50 + h, "WIOSTI");
                    Self::percent(cv, g, 270, 50 + h, w.cnt_items[0]);
                    cv.named(g, 50, 50 + 2 * h, "WISCRT2");
                    Self::percent(cv, g, 270, 50 + 2 * h, w.cnt_secret[0]);
                    if g.variant_on {
                        let y = 50 + 3 * h;
                        font.text(g, cv, 50, y + 2, "PAINTED", 12);
                        Self::percent(cv, g, 270, y, w.cnt_painted);
                    }
                    cv.named(g, 16, 168, "WITIME");
                    Self::time(cv, g, 144, 168, w.cnt_time);
                    if g.wminfo.epsd < 3 || g.commercial {
                        cv.named(g, 176, 168, "WIPAR");
                        Self::time(cv, g, 304, 168, w.cnt_par);
                    }
                }
                WiKind::Coop => self.draw_coop(cv, g),
                WiKind::Deathmatch => self.draw_dm(cv, g),
            },
            _ => {
                if !g.commercial && g.wminfo.epsd < 3 {
                    let e = g.wminfo.epsd as usize;
                    let last = if g.wminfo.last == 8 { g.wminfo.next - 1 } else { g.wminfo.last };
                    for i in 0..=last.min(8) {
                        Self::splat(cv, g, LNODES[e][i as usize], "WISPLAT");
                    }
                    if g.wminfo.didsecret {
                        Self::splat(cv, g, LNODES[e][8], "WISPLAT");
                    }
                    if w.snl_pointeron || w.phase == WiPhase::NoState {
                        let n = LNODES[e][g.wminfo.next.clamp(0, 8) as usize];
                        if !Self::splat(cv, g, n, "WIURH0") {
                            Self::splat(cv, g, n, "WIURH1");
                        }
                    }
                }
                Self::entering(cv, g);
            }
        }
    }

    /// Draws a graphic at a map node if it fits completely.
    fn splat(cv: &mut Canvas, g: &Game, (x, y): (i32, i32), name: &str) -> bool {
        let Some(p) = lump(g, name) else { return false };
        let l = x - patch_lo(p);
        let t = y - patch_to(p);
        if l >= 0 && t >= 0 && l + patch_w(p) < 320 && t + patch_h(p) < 200 {
            cv.patch(x, y, p);
            true
        } else {
            false
        }
    }

    fn draw_coop(&self, cv: &mut Canvas, g: &Game) {
        let w = &g.wi;
        let star = lump(g, "STFST01");
        let l0 = 32 + star.map(patch_w).unwrap_or(24) / 2 + if !w.dofrags { 32 } else { 0 };
        Self::finished(cv, g);
        let rx = |cv: &mut Canvas, name: &str, x: i32| {
            if let Some(p) = lump(g, name) {
                cv.patch(x - patch_w(p), 50, p);
            }
        };
        rx(cv, "WIOSTK", l0 + 64);
        rx(cv, if g.wad.check_num("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" }, l0 + 128);
        rx(cv, "WIOSTS", l0 + 192);
        if w.dofrags {
            rx(cv, "WIFRGS", l0 + 256);
        }
        let pw = lump(g, "WIPCNT").map(patch_w).unwrap_or(0);
        let mut y = 50 + lump(g, "WIOSTK").map(patch_h).unwrap_or(12);
        for i in 0..MAXPLAYERS {
            if !g.playeringame[i] {
                continue;
            }
            if let Some(p) = lump(g, &format!("STPB{}", i)) {
                let x = l0 - patch_w(p);
                cv.patch(x, y, p);
                if i == g.consoleplayer {
                    cv.named(g, x, y, "STFST01");
                }
            }
            Self::percent(cv, g, l0 + 64 - pw, y + 10, w.cnt_kills[i]);
            Self::percent(cv, g, l0 + 128 - pw, y + 10, w.cnt_items[i]);
            Self::percent(cv, g, l0 + 192 - pw, y + 10, w.cnt_secret[i]);
            if w.dofrags {
                Self::num(cv, g, l0 + 256, y + 10, w.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn draw_dm(&self, cv: &mut Canvas, g: &Game) {
        let w = &g.wi;
        Self::finished(cv, g);
        if let Some(p) = lump(g, "WIMSTT") {
            cv.patch(269 - patch_w(p) / 2, 45, p);
        }
        cv.named(g, 10, 100, "WIKILRS");
        cv.named(g, 5, 50, "WIVCTMS");
        let nw = lump(g, "WINUM0").map(patch_w).unwrap_or(0);
        for i in 0..MAXPLAYERS {
            let col = 82 + 40 * i as i32;
            let row = 68 + 33 * i as i32;
            if g.playeringame[i] {
                if let Some(p) = lump(g, &format!("STPB{}", i)) {
                    cv.patch(col - patch_w(p) / 2, 35, p);
                    cv.patch(42 - patch_w(p) / 2, row, p);
                    if i == g.consoleplayer {
                        cv.named(g, col - patch_w(p) / 2, 35, "STFDEAD0");
                        cv.named(g, 42 - patch_w(p) / 2, row, "STFST01");
                    }
                }
            }
        }
        for i in 0..MAXPLAYERS {
            if !g.playeringame[i] {
                continue;
            }
            let row = 68 + 33 * i as i32 + 10;
            for j in 0..MAXPLAYERS {
                if g.playeringame[j] {
                    Self::num(cv, g, 82 + 40 * j as i32 + nw, row, w.dm_frags[i][j], 2);
                }
            }
            Self::num(cv, g, 269 + nw, row, w.dm_totals[i], 2);
        }
    }
}
