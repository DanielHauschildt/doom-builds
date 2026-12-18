// Intermission (chapter 10 §5).
use crate::defs::*;
use crate::game::{Game, WbStart};
use crate::tables::{mus, sfx};

const TICRATE: i32 = 35;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum WiPhase {
    #[default]
    Stats,
    NextLoc,
    NoState,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimKind {
    Always,
    Level,
}

#[derive(Clone)]
struct Anim {
    kind: AnimKind,
    period: i32,
    nanims: i32,
    x: i32,
    y: i32,
    data1: i32,
    ctr: i32,
    nexttic: i32,
    pics: Vec<usize>,
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

#[derive(Default)]
pub struct WiState {
    wbs: WbStart,
    phase: WiPhase,
    accelerate: bool,
    bcnt: i32,
    cnt: i32,
    cnt_pause: i32,
    sp_state: i32,
    ng_state: i32,
    dm_state: i32,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    cnt_frags: [i32; 4],
    cnt_time: i32,
    cnt_par: i32,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    /// persists over intermissions (§5.5)
    dofrags: i32,
    /// persists over intermissions (§5.7)
    pointeron: bool,
    anims: Vec<Anim>,
    me: usize,
    commercial: bool,
}

impl Game {
    fn wi_lump(&self, name: &str) -> usize {
        self.lump_num(name)
    }

    pub fn wi_start(&mut self, wm: &WbStart) {
        self.st_level_end();
        let mut wbs = wm.clone();
        let w = &mut self.ui.wi;
        w.accelerate = false;
        w.cnt = 0;
        w.bcnt = 0;
        w.me = wbs.pnum;
        w.commercial = self.mode == GameMode::Commercial;
        if wbs.maxkills == 0 {
            wbs.maxkills = 1;
        }
        if wbs.maxitems == 0 {
            wbs.maxitems = 1;
        }
        if wbs.maxsecret == 0 {
            wbs.maxsecret = 1;
        }
        if self.version < GameVersion::Ultimate && wbs.epsd > 2 {
            wbs.epsd -= 3;
        }
        w.wbs = wbs;
        self.wi_load_anims();
        if self.deathmatch != 0 {
            self.wi_init_dm();
        } else if self.netgame {
            self.wi_init_ng();
        } else {
            self.wi_init_sp();
        }
    }

    fn wi_load_anims(&mut self) {
        let epsd = self.ui.wi.wbs.epsd;
        let mut anims = Vec::new();
        if !self.ui.wi.commercial && (0..3).contains(&epsd) {
            let defs: Vec<(AnimKind, i32, i32, i32, i32, i32)> = match epsd {
                0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)]
                    .iter()
                    .map(|&(x, y)| (AnimKind::Always, TICRATE / 3, 3, x, y, 0))
                    .collect(),
                1 => {
                    // animation n from 0 to 6 appears if the next map is n + 2 (data1 is the 0-based next map)
                    let mut v: Vec<_> = (1..=7).map(|n| (AnimKind::Level, TICRATE / 3, 1, 128, 136, n)).collect();
                    v.push((AnimKind::Level, TICRATE / 3, 3, 192, 144, 8));
                    v.push((AnimKind::Level, TICRATE / 3, 1, 128, 136, 8));
                    v
                }
                _ => {
                    let mut v: Vec<_> = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32)]
                        .iter()
                        .map(|&(x, y)| (AnimKind::Always, TICRATE / 3, 3, x, y, 0))
                        .collect();
                    v.push((AnimKind::Always, TICRATE / 4, 3, 40, 0, 0));
                    v
                }
            };
            for (j, &(kind, period, nanims, x, y, data1)) in defs.iter().enumerate() {
                let mut pics = Vec::new();
                for i in 0..nanims {
                    if epsd == 1 && j == 8 {
                        pics.push(0); // filled below from animation 4
                    } else {
                        pics.push(self.wi_lump(&format!("WIA{}{:02}{:02}", epsd, j, i)));
                    }
                }
                anims.push(Anim { kind, period, nanims, x, y, data1, ctr: -1, nexttic: 0, pics });
            }
            if epsd == 1 {
                anims[8].pics[0] = anims[4].pics[0];
            }
        }
        self.ui.wi.anims = anims;
    }

    fn wi_init_animated_back(&mut self) {
        if self.ui.wi.commercial || self.ui.wi.wbs.epsd > 2 {
            return;
        }
        for i in 0..self.ui.wi.anims.len() {
            let bcnt = self.ui.wi.bcnt;
            let kind = self.ui.wi.anims[i].kind;
            let period = self.ui.wi.anims[i].period;
            let next = match kind {
                AnimKind::Always => bcnt + 1 + (self.rng.m_random() % period),
                AnimKind::Level => bcnt + 1,
            };
            let a = &mut self.ui.wi.anims[i];
            a.ctr = -1;
            a.nexttic = next;
        }
    }

    fn wi_update_animated_back(&mut self) {
        let w = &mut self.ui.wi;
        if w.commercial || w.wbs.epsd > 2 {
            return;
        }
        let (bcnt, phase, next) = (w.bcnt, w.phase, w.wbs.next);
        for (i, a) in w.anims.iter_mut().enumerate() {
            if bcnt == a.nexttic {
                match a.kind {
                    AnimKind::Always => {
                        a.ctr += 1;
                        if a.ctr >= a.nanims {
                            a.ctr = 0;
                        }
                        a.nexttic = bcnt + a.period;
                    }
                    AnimKind::Level => {
                        if !(phase == WiPhase::Stats && i == 7) && next == a.data1 {
                            a.ctr += 1;
                            if a.ctr == a.nanims {
                                a.ctr -= 1;
                            }
                            a.nexttic = bcnt + a.period;
                        }
                    }
                }
            }
        }
    }

    fn wi_init_sp(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::Stats;
        w.accelerate = false;
        w.sp_state = 1;
        w.cnt_kills[0] = -1;
        w.cnt_items[0] = -1;
        w.cnt_secret[0] = -1;
        w.cnt_time = -1;
        w.cnt_par = -1;
        w.cnt_pause = TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_frag_sum(&self, p: usize) -> i32 {
        let w = &self.ui.wi;
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] && i != p {
                f += w.wbs.plyr[p].frags[i];
            }
        }
        f - w.wbs.plyr[p].frags[p]
    }

    fn wi_init_ng(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::Stats;
        w.accelerate = false;
        w.ng_state = 1;
        w.cnt_pause = TICRATE;
        let mut sum = self.ui.wi.dofrags;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let w = &mut self.ui.wi;
            w.cnt_kills[i] = 0;
            w.cnt_items[i] = 0;
            w.cnt_secret[i] = 0;
            w.cnt_frags[i] = 0;
            sum += self.wi_frag_sum(i);
        }
        self.ui.wi.dofrags = (sum != 0) as i32;
        self.wi_init_animated_back();
    }

    fn wi_init_dm(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::Stats;
        w.accelerate = false;
        w.dm_state = 1;
        w.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        w.dm_frags[i][j] = 0;
                    }
                }
                w.dm_totals[i] = 0;
            }
        }
        self.wi_init_animated_back();
    }

    fn wi_init_show_next_loc(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::NextLoc;
        w.accelerate = false;
        w.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        let w = &mut self.ui.wi;
        w.phase = WiPhase::NoState;
        w.accelerate = false;
        w.cnt = 10;
    }

    pub fn wi_ticker(&mut self) {
        self.ui.wi.bcnt += 1;
        if self.ui.wi.bcnt == 1 {
            if self.mode == GameMode::Commercial {
                self.s_change_music(mus::DM2INT as usize, true);
            } else {
                self.s_change_music(mus::INTER as usize, true);
            }
        }
        // buttons (§5.2)
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let b = self.players[i].cmd.buttons;
            let p = &mut self.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.ui.wi.accelerate = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    self.ui.wi.accelerate = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        match self.ui.wi.phase {
            WiPhase::Stats => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_ng();
                } else {
                    self.wi_update_sp();
                }
            }
            WiPhase::NextLoc => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 || self.ui.wi.accelerate {
                    self.wi_init_no_state();
                } else {
                    self.ui.wi.pointeron = (self.ui.wi.cnt & 31) < 20;
                }
            }
            WiPhase::NoState => {
                self.wi_update_animated_back();
                self.ui.wi.cnt -= 1;
                if self.ui.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_after_wait(&mut self) {
        if self.mode == GameMode::Commercial {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    fn wi_update_sp(&mut self) {
        self.wi_update_animated_back();
        let me = self.ui.wi.me;
        let p = self.ui.wi.wbs.plyr[me].clone();
        let wbs = self.ui.wi.wbs.clone();
        let gk = p.skills * 100 / wbs.maxkills;
        let gi = p.sitems * 100 / wbs.maxitems;
        let gs = p.ssecret * 100 / wbs.maxsecret;
        let gt = p.stime / TICRATE;
        let gp = wbs.partime / TICRATE;
        let bcnt = self.ui.wi.bcnt;
        if self.ui.wi.accelerate && self.ui.wi.sp_state != 10 {
            let w = &mut self.ui.wi;
            w.accelerate = false;
            w.cnt_kills[0] = gk;
            w.cnt_items[0] = gi;
            w.cnt_secret[0] = gs;
            w.cnt_time = gt;
            if wbs.epsd < 3 {
                w.cnt_par = gp;
            }
            self.snd(sfx::BAREXP);
            self.ui.wi.sp_state = 10;
        }
        let st = self.ui.wi.sp_state;
        if st == 2 || st == 4 || st == 6 {
            let goal = match st {
                2 => gk,
                4 => gi,
                _ => gs,
            };
            let w = &mut self.ui.wi;
            let v = match st {
                2 => &mut w.cnt_kills[0],
                4 => &mut w.cnt_items[0],
                _ => &mut w.cnt_secret[0],
            };
            *v += 2;
            let done = *v >= goal;
            if done {
                *v = goal;
            }
            if bcnt & 3 == 0 {
                self.snd(sfx::PISTOL);
            }
            if done {
                self.snd(sfx::BAREXP);
                self.ui.wi.sp_state += 1;
            }
        } else if st == 8 {
            if bcnt & 3 == 0 {
                self.snd(sfx::PISTOL);
            }
            let w = &mut self.ui.wi;
            w.cnt_time += 3;
            if w.cnt_time >= gt {
                w.cnt_time = gt;
            }
            w.cnt_par += 3;
            if w.cnt_par >= gp {
                w.cnt_par = gp;
                if w.cnt_time >= gt {
                    self.snd(sfx::BAREXP);
                    self.ui.wi.sp_state += 1;
                }
            }
        } else if st == 10 {
            if self.ui.wi.accelerate {
                self.snd(sfx::SGCOCK);
                self.wi_after_wait();
            }
        } else if st & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.sp_state += 1;
                self.ui.wi.cnt_pause = TICRATE;
            }
        }
    }

    fn wi_update_ng(&mut self) {
        self.wi_update_animated_back();
        let wbs = self.ui.wi.wbs.clone();
        let bcnt = self.ui.wi.bcnt;
        let goals: Vec<(i32, i32, i32, i32)> = (0..MAXPLAYERS)
            .map(|i| {
                let p = &wbs.plyr[i];
                (p.skills * 100 / wbs.maxkills, p.sitems * 100 / wbs.maxitems, p.ssecret * 100 / wbs.maxsecret, self.wi_frag_sum(i))
            })
            .collect();
        let dofrags = self.ui.wi.dofrags != 0;
        if self.ui.wi.accelerate && self.ui.wi.ng_state != 10 {
            self.ui.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let w = &mut self.ui.wi;
                w.cnt_kills[i] = goals[i].0;
                w.cnt_items[i] = goals[i].1;
                w.cnt_secret[i] = goals[i].2;
                if dofrags {
                    w.cnt_frags[i] = goals[i].3;
                }
            }
            self.snd(sfx::BAREXP);
            self.ui.wi.ng_state = 10;
        }
        let st = self.ui.wi.ng_state;
        if st == 2 || st == 4 || st == 6 {
            if bcnt & 3 == 0 {
                self.snd(sfx::PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let w = &mut self.ui.wi;
                let (v, goal) = match st {
                    2 => (&mut w.cnt_kills[i], goals[i].0),
                    4 => (&mut w.cnt_items[i], goals[i].1),
                    _ => (&mut w.cnt_secret[i], goals[i].2),
                };
                *v += 2;
                if *v >= goal {
                    *v = goal;
                } else {
                    still = true;
                }
            }
            if !still {
                self.snd(sfx::BAREXP);
                if st == 6 {
                    self.ui.wi.ng_state += 1 + 2 * (!dofrags) as i32;
                } else {
                    self.ui.wi.ng_state += 1;
                }
            }
        } else if st == 8 {
            if bcnt & 3 == 0 {
                self.snd(sfx::PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                let w = &mut self.ui.wi;
                w.cnt_frags[i] += 1;
                if w.cnt_frags[i] >= goals[i].3 {
                    w.cnt_frags[i] = goals[i].3;
                } else {
                    still = true;
                }
            }
            if !still {
                self.snd(sfx::PLDETH);
                self.ui.wi.ng_state += 1;
            }
        } else if st == 10 {
            if self.ui.wi.accelerate {
                self.snd(sfx::SGCOCK);
                self.wi_after_wait();
            }
        } else if st & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.ng_state += 1;
                self.ui.wi.cnt_pause = TICRATE;
            }
        }
    }

    fn wi_update_dm(&mut self) {
        self.wi_update_animated_back();
        let wbs = self.ui.wi.wbs.clone();
        let bcnt = self.ui.wi.bcnt;
        let sums: Vec<i32> = (0..MAXPLAYERS).map(|i| self.wi_frag_sum(i)).collect();
        if self.ui.wi.accelerate && self.ui.wi.dm_state != 4 {
            self.ui.wi.accelerate = false;
            for i in 0..MAXPLAYERS {
                if self.playeringame[i] {
                    for j in 0..MAXPLAYERS {
                        if self.playeringame[j] {
                            self.ui.wi.dm_frags[i][j] = wbs.plyr[i].frags[j];
                        }
                    }
                    self.ui.wi.dm_totals[i] = sums[i];
                }
            }
            self.snd(sfx::BAREXP);
            self.ui.wi.dm_state = 4;
        }
        let st = self.ui.wi.dm_state;
        if st == 2 {
            if bcnt & 3 == 0 {
                self.snd(sfx::PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !self.playeringame[i] {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] && self.ui.wi.dm_frags[i][j] != wbs.plyr[i].frags[j] {
                        let v = &mut self.ui.wi.dm_frags[i][j];
                        if wbs.plyr[i].frags[j] < 0 {
                            *v -= 1;
                        } else {
                            *v += 1;
                        }
                        *v = (*v).clamp(-99, 99);
                        still = true;
                    }
                }
                self.ui.wi.dm_totals[i] = sums[i].clamp(-99, 99);
            }
            if !still {
                self.snd(sfx::BAREXP);
                self.ui.wi.dm_state += 1;
            }
        } else if st == 4 {
            if self.ui.wi.accelerate {
                self.snd(sfx::SLOP);
                self.wi_after_wait();
            }
        } else if st & 1 != 0 {
            self.ui.wi.cnt_pause -= 1;
            if self.ui.wi.cnt_pause == 0 {
                self.ui.wi.dm_state += 1;
                self.ui.wi.cnt_pause = TICRATE;
            }
        }
    }

    // ---------------- drawing ----------------

    /// right-aligned number (§5.3); returns the new x
    fn wi_draw_num(&mut self, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let num0 = self.wi_lump("WINUM0");
        let fw = self.patch_size(num0).0;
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
            let l = self.wi_lump(&format!("WINUM{}", (n % 10).abs()));
            self.draw_patch(x, y, l);
            n /= 10;
        }
        if neg {
            if let Some(m) = self.wad.check("WIMINUS") {
                x -= 8;
                self.draw_patch(x, y, m);
            }
        }
        x
    }

    fn wi_draw_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        let l = self.wi_lump("WIPCNT");
        self.draw_patch(x, y, l);
        self.wi_draw_num(x, y, p, -1);
    }

    fn wi_draw_time(&mut self, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        let colon = self.wi_lump("WICOLON");
        if t <= 61 * 59 {
            let cw = self.patch_size(colon).0;
            let mut div = 1;
            let mut x = x;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.draw_patch(x, y, colon);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let s = self.wi_lump("WISUCKS");
            let w = self.patch_size(s).0;
            self.draw_patch(x - w, y, s);
        }
    }

    fn wi_level_name(&self, map: i32) -> usize {
        if self.ui.wi.commercial {
            self.wi_lump(&format!("CWILV{:02}", map))
        } else {
            self.wi_lump(&format!("WILV{}{}", self.ui.wi.wbs.epsd, map))
        }
    }

    fn wi_center(&mut self, y: i32, l: usize) {
        let w = self.patch_size(l).0;
        self.draw_patch((320 - w) / 2, y, l);
    }

    /// "finished"
    fn wi_draw_lf(&mut self) {
        let last = self.ui.wi.wbs.last;
        let fin = self.wi_lump("WIF");
        let mut y = 2;
        if !self.ui.wi.commercial || last < 32 {
            let l = self.wi_level_name(last);
            self.wi_center(y, l);
            y += (5 * self.patch_size(l).1) / 4;
            self.wi_center(y, fin);
        } else if last == 32 {
            self.wi_center(y, fin);
        } else {
            crate::fatal(&format!("WI_drawLF: Cannot draw level name for MAP{}", last + 1));
        }
    }

    /// "entering"
    fn wi_draw_el(&mut self) {
        let ent = self.wi_lump("WIENTER");
        self.wi_center(2, ent);
        let next = self.ui.wi.wbs.next;
        let l = self.wi_level_name(next);
        let y = 2 + (5 * self.patch_size(l).1) / 4;
        self.wi_center(y, l);
    }

    fn wi_draw_background(&mut self) {
        let e = self.ui.wi.wbs.epsd;
        let name = if self.ui.wi.commercial || !(0..3).contains(&e) { "INTERPIC".to_string() } else { format!("WIMAP{}", e) };
        self.draw_patch_name(0, 0, &name);
        if self.ui.wi.commercial || e > 2 {
            return;
        }
        for i in 0..self.ui.wi.anims.len() {
            let a = &self.ui.wi.anims[i];
            if a.ctr >= 0 {
                let (x, y, l) = (a.x, a.y, a.pics[a.ctr as usize]);
                self.draw_patch(x, y, l);
            }
        }
    }

    fn wi_draw_on_lnode(&mut self, n: i32, pics: &[usize]) {
        let e = self.ui.wi.wbs.epsd as usize;
        if e > 2 || !(0..9).contains(&n) {
            return;
        }
        let (x, y) = LNODES[e][n as usize];
        for &l in pics {
            let (w, h, lo, to) = self.patch_size(l);
            let left = x - lo;
            let top = y - to;
            if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
                self.draw_patch(x, y, l);
                return;
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self) {
        self.wi_draw_background();
        let wbs = self.ui.wi.wbs.clone();
        if !self.ui.wi.commercial {
            if wbs.epsd > 2 {
                self.wi_draw_el();
                return;
            }
            let last = if wbs.last == 8 { wbs.next - 1 } else { wbs.last };
            let splat = [self.wi_lump("WISPLAT")];
            for i in 0..=last {
                self.wi_draw_on_lnode(i, &splat);
            }
            if wbs.didsecret {
                self.wi_draw_on_lnode(8, &splat);
            }
            if self.ui.wi.pointeron {
                let yah = [self.wi_lump("WIURH0"), self.wi_lump("WIURH1")];
                self.wi_draw_on_lnode(wbs.next, &yah);
            }
        }
        if !self.ui.wi.commercial || wbs.next != 30 {
            self.wi_draw_el();
        }
    }

    fn wi_draw_sp(&mut self) {
        let num0 = self.wi_lump("WINUM0");
        let lh = (3 * self.patch_size(num0).1) / 2;
        self.wi_draw_background();
        self.wi_draw_lf();
        let w = &self.ui.wi;
        let (k, it, s, t, p, e) = (w.cnt_kills[0], w.cnt_items[0], w.cnt_secret[0], w.cnt_time, w.cnt_par, w.wbs.epsd);
        self.draw_patch_name(50, 50, "WIOSTK");
        self.wi_draw_percent(270, 50, k);
        self.draw_patch_name(50, 50 + lh, "WIOSTI");
        self.wi_draw_percent(270, 50 + lh, it);
        self.draw_patch_name(50, 50 + 2 * lh, "WISCRT2");
        self.wi_draw_percent(270, 50 + 2 * lh, s);
        self.draw_patch_name(16, 168, "WITIME");
        self.wi_draw_time(144, 168, t);
        if e < 3 {
            self.draw_patch_name(176, 168, "WIPAR");
            self.wi_draw_time(304, 168, p);
        }
    }

    fn wi_draw_ng(&mut self) {
        let dofrags = self.ui.wi.dofrags != 0;
        let star = self.wi_lump("STFST01");
        let statsx = 32 + self.patch_size(star).0 / 2 + if dofrags { 0 } else { 32 };
        let pwidth = self.patch_size(self.wi_lump("WIPCNT")).0;
        self.wi_draw_background();
        self.wi_draw_lf();
        let kills = self.wi_lump("WIOSTK");
        let items = match self.wad.check("WIOBJ") {
            Some(l) => l,
            None => self.wi_lump("WIOSTI"),
        };
        let secret = self.wi_lump("WIOSTS");
        let frags = self.wi_lump("WIFRGS");
        let kw = self.patch_size(kills).0;
        self.draw_patch(statsx + 64 - kw, 50, kills);
        let iw = self.patch_size(items).0;
        self.draw_patch(statsx + 128 - iw, 50, items);
        let sw = self.patch_size(secret).0;
        self.draw_patch(statsx + 192 - sw, 50, secret);
        if dofrags {
            let fw = self.patch_size(frags).0;
            self.draw_patch(statsx + 256 - fw, 50, frags);
        }
        let mut y = 50 + self.patch_size(kills).1;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let p = self.wi_lump(&format!("STPB{}", i));
            let pw = self.patch_size(p).0;
            let mut x = statsx;
            self.draw_patch(x - pw, y, p);
            if i == self.ui.wi.me {
                self.draw_patch(x - pw, y, star);
            }
            let w = &self.ui.wi;
            let (k, it, s, f) = (w.cnt_kills[i], w.cnt_items[i], w.cnt_secret[i], w.cnt_frags[i]);
            x += 64;
            self.wi_draw_percent(x - pwidth, y + 10, k);
            x += 64;
            self.wi_draw_percent(x - pwidth, y + 10, it);
            x += 64;
            self.wi_draw_percent(x - pwidth, y + 10, s);
            x += 64;
            if dofrags {
                self.wi_draw_num(x, y + 10, f, -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self) {
        self.wi_draw_background();
        self.wi_draw_lf();
        let total = self.wi_lump("WIMSTT");
        let tw = self.patch_size(total).0;
        self.draw_patch(269 - tw / 2, 45, total);
        self.draw_patch_name(10, 100, "WIKILRS");
        self.draw_patch_name(5, 50, "WIVCTMS");
        let star = self.wi_lump("STFST01");
        let bstar = self.wi_lump("STFDEAD0");
        let mut x = 82;
        let mut y = 68;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let p = self.wi_lump(&format!("STPB{}", i));
                let pw = self.patch_size(p).0;
                self.draw_patch(x - pw / 2, 35, p);
                self.draw_patch(42 - pw / 2, y, p);
                if i == self.ui.wi.me {
                    self.draw_patch(x - pw / 2, 35, bstar);
                    self.draw_patch(42 - pw / 2, y, star);
                }
            }
            x += 40;
            y += 33;
        }
        let mut y = 78;
        let w = self.patch_size(self.wi_lump("WINUM0")).0;
        for i in 0..MAXPLAYERS {
            let mut x = 82;
            if self.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        let v = self.ui.wi.dm_frags[i][j];
                        self.wi_draw_num(x + w, y, v, 2);
                    }
                    x += 40;
                }
                let t = self.ui.wi.dm_totals[i];
                self.wi_draw_num(269 + w, y, t, 2);
            }
            y += 33;
        }
    }

    pub(crate) fn wi_drawer(&mut self) {
        match self.ui.wi.phase {
            WiPhase::Stats => {
                if self.deathmatch != 0 {
                    self.wi_draw_dm();
                } else if self.netgame {
                    self.wi_draw_ng();
                } else {
                    self.wi_draw_sp();
                }
            }
            WiPhase::NextLoc => self.wi_draw_show_next_loc(),
            WiPhase::NoState => {
                self.ui.wi.pointeron = true;
                self.wi_draw_show_next_loc();
            }
        }
    }
}
