//! Intermission (chapter 10 §5).
use crate::game::{Game, GameAction, GameState, GameVersion, UiEvent, WbStart, MAXPLAYERS};
use crate::game::types::{BT_ATTACK, BT_USE};
use crate::tables::*;
use crate::ui::gfx2::{self, draw, height, lump, lump_opt, sound, width};
use crate::video::{draw_patch, Video, SCREENWIDTH, SCREENHEIGHT};
use crate::wad::Wad;

const TICRATE: i32 = 35;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum WiState { StatCount, ShowNextLoc, NoState }

#[derive(Clone, Copy, PartialEq, Eq)]
enum AnimKind { Always, Level }

#[derive(Clone, Copy)]
struct AnimDef { kind: AnimKind, period: i32, nanims: i32, x: i32, y: i32, data1: i32 }
#[derive(Clone, Copy, Default)]
struct AnimState { ctr: i32, nexttic: i32 }

const fn al(period: i32, x: i32, y: i32) -> AnimDef { AnimDef { kind: AnimKind::Always, period, nanims: 3, x, y, data1: 0 } }
const fn lv(nanims: i32, x: i32, y: i32, data1: i32) -> AnimDef { AnimDef { kind: AnimKind::Level, period: TICRATE / 3, nanims, x, y, data1 } }

static ANIMS0: [AnimDef; 10] = [al(11, 224, 104), al(11, 184, 160), al(11, 112, 136), al(11, 72, 112), al(11, 88, 96),
    al(11, 64, 48), al(11, 192, 40), al(11, 136, 16), al(11, 80, 16), al(11, 64, 24)];
static ANIMS1: [AnimDef; 9] = [lv(1, 128, 136, 1), lv(1, 128, 136, 2), lv(1, 128, 136, 3), lv(1, 128, 136, 4), lv(1, 128, 136, 5),
    lv(1, 128, 136, 6), lv(1, 128, 136, 7), lv(3, 192, 144, 8), lv(1, 128, 136, 8)];
static ANIMS2: [AnimDef; 6] = [al(11, 104, 168), al(11, 40, 136), al(11, 160, 96), al(11, 104, 80), al(11, 120, 32), al(8, 40, 0)];

static LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn anim_defs(epsd: i32) -> &'static [AnimDef] {
    match epsd { 0 => &ANIMS0, 1 => &ANIMS1, 2 => &ANIMS2, _ => &[] }
}

pub struct Intermission {
    wbs: WbStart,
    state: WiState,
    accelerate: bool,
    me: usize,
    /// intermission clock
    bcnt: i32,
    cnt: i32,
    cnt_pause: i32,
    sp_state: i32,
    ng_state: i32,
    dm_state: i32,
    cnt_kills: [i32; 4], cnt_items: [i32; 4], cnt_secret: [i32; 4], cnt_frags: [i32; 4],
    cnt_time: i32, cnt_par: i32,
    dm_frags: [[i32; 4]; 4], dm_totals: [i32; 4],
    /// kept from one cooperative intermission to the next (10 §5.5, an original mistake)
    dofrags: i32,
    /// kept across intermissions (10 §5.7)
    snl_pointeron: bool,
    anims: Vec<AnimState>,
    commercial: bool,
    deathmatch: bool,
    netgame: bool,
}

impl Intermission {
    pub fn new() -> Intermission {
        Intermission {
            wbs: WbStart::default(), state: WiState::NoState, accelerate: false, me: 0, bcnt: 0, cnt: 0, cnt_pause: 0,
            sp_state: 0, ng_state: 0, dm_state: 0, cnt_kills: [0; 4], cnt_items: [0; 4], cnt_secret: [0; 4], cnt_frags: [0; 4],
            cnt_time: 0, cnt_par: 0, dm_frags: [[0; 4]; 4], dm_totals: [0; 4], dofrags: 0, snl_pointeron: false, anims: Vec::new(),
            commercial: false, deathmatch: false, netgame: false,
        }
    }

    /// Start with the data of game.wminfo (01 §6.2). Makes the display draws of the animation setup.
    pub fn start(&mut self, game: &mut Game) {
        let mut w = game.wminfo.clone();
        if w.maxkills == 0 { w.maxkills = 1; }
        if w.maxitems == 0 { w.maxitems = 1; }
        if w.maxsecret == 0 { w.maxsecret = 1; }
        if game.version != GameVersion::Ultimate && !game.commercial() && w.epsd > 2 { w.epsd -= 3; }
        self.wbs = w;
        self.accelerate = false;
        self.cnt = 0;
        self.bcnt = 0;
        self.me = self.wbs.pnum;
        self.commercial = game.commercial();
        self.deathmatch = game.deathmatch != 0;
        self.netgame = game.netgame;
        self.anims = vec![AnimState::default(); anim_defs(self.wbs.epsd).len()];
        if self.deathmatch { self.init_deathmatch_stats(game); }
        else if self.netgame { self.init_netgame_stats(game); }
        else { self.init_stats(game); }
    }

    fn anims_on(&self) -> bool { !self.commercial && self.wbs.epsd <= 2 }

    fn init_animated_back(&mut self, game: &mut Game) {
        if !self.anims_on() { return; }
        let defs = anim_defs(self.wbs.epsd);
        for (i, a) in defs.iter().enumerate() {
            let s = &mut self.anims[i];
            s.ctr = -1;
            s.nexttic = match a.kind {
                AnimKind::Always => self.bcnt + 1 + game.rng.m() % a.period,
                AnimKind::Level => self.bcnt + 1,
            };
        }
    }

    fn update_animated_back(&mut self) {
        if !self.anims_on() { return; }
        let defs = anim_defs(self.wbs.epsd);
        for (i, a) in defs.iter().enumerate() {
            let s = &mut self.anims[i];
            if self.bcnt != s.nexttic { continue; }
            match a.kind {
                AnimKind::Always => {
                    s.ctr += 1;
                    if s.ctr >= a.nanims { s.ctr = 0; }
                    s.nexttic = self.bcnt + a.period;
                }
                AnimKind::Level => {
                    if !(self.state == WiState::StatCount && i == 7) && self.wbs.next == a.data1 {
                        s.ctr += 1;
                        if s.ctr == a.nanims { s.ctr -= 1; }
                        s.nexttic = self.bcnt + a.period;
                    }
                }
            }
        }
    }

    /// One tic (10 §5.2). Reads game.players[i].cmd, writes the held marks back into the players.
    /// When the intermission is over, calls [`world_done`] (game.gameaction = WorldDone, or the Doom II text screen).
    pub fn ticker(&mut self, game: &mut Game) {
        self.bcnt += 1;
        if self.bcnt == 1 {
            let m = if self.commercial { "dm2int" } else { "inter" };
            game.sound.change_music(gfx2::music_num(m), true);
        }
        // buttons
        for i in 0..MAXPLAYERS {
            if !game.playeringame[i] { continue; }
            let p = &mut game.players[i];
            if p.cmd.buttons & BT_ATTACK != 0 {
                if !p.attackdown { self.accelerate = true; }
                p.attackdown = true;
            } else { p.attackdown = false; }
            if p.cmd.buttons & BT_USE != 0 {
                if !p.usedown { self.accelerate = true; }
                p.usedown = true;
            } else { p.usedown = false; }
        }
        match self.state {
            WiState::StatCount => {
                if self.deathmatch { self.update_deathmatch_stats(game); }
                else if self.netgame { self.update_netgame_stats(game); }
                else { self.update_stats(game); }
            }
            WiState::ShowNextLoc => {
                self.update_animated_back();
                self.cnt -= 1;
                if self.cnt == 0 || self.accelerate { self.init_no_state(); }
                else { self.snl_pointeron = (self.cnt & 31) < 20; }
            }
            WiState::NoState => {
                self.update_animated_back();
                self.cnt -= 1;
                if self.cnt == 0 { world_done(game); }
            }
        }
    }

    fn init_no_state(&mut self) {
        self.state = WiState::NoState;
        self.accelerate = false;
        self.cnt = 10;
        // the end phase always shows the pointer (WI_drawNoState); it stays visible for the next intermission
        self.snl_pointeron = true;
    }
    fn init_show_next_loc(&mut self, game: &mut Game) {
        self.state = WiState::ShowNextLoc;
        self.accelerate = false;
        self.cnt = 4 * TICRATE;
        self.init_animated_back(game);
    }
    fn next_phase(&mut self, game: &mut Game) {
        if self.commercial { self.init_no_state(); } else { self.init_show_next_loc(game); }
    }

    fn frag_sum(&self, game: &Game, p: usize) -> i32 {
        let mut f = 0i32;
        for i in 0..MAXPLAYERS {
            if game.playeringame[i] && i != p { f = f.wrapping_add(self.wbs.plyr[p].frags[i]); }
        }
        f.wrapping_sub(self.wbs.plyr[p].frags[p])
    }

    // ---- single player (10 §5.4) ----
    fn init_stats(&mut self, game: &mut Game) {
        self.state = WiState::StatCount;
        self.accelerate = false;
        self.sp_state = 1;
        self.cnt_kills[0] = -1; self.cnt_items[0] = -1; self.cnt_secret[0] = -1;
        self.cnt_time = -1; self.cnt_par = -1;
        self.cnt_pause = TICRATE;
        self.init_animated_back(game);
    }

    fn update_stats(&mut self, game: &mut Game) {
        self.update_animated_back();
        let p = self.wbs.plyr[self.me].clone();
        let gk = p.skills.wrapping_mul(100) / self.wbs.maxkills;
        let gi = p.sitems.wrapping_mul(100) / self.wbs.maxitems;
        let gs = p.ssecret.wrapping_mul(100) / self.wbs.maxsecret;
        let gt = p.stime / TICRATE;
        let gp = self.wbs.partime / TICRATE;
        if self.accelerate && self.sp_state != 10 {
            self.accelerate = false;
            self.cnt_kills[0] = gk; self.cnt_items[0] = gi; self.cnt_secret[0] = gs;
            self.cnt_time = gt;
            if self.wbs.partime != -1 { self.cnt_par = gp; }
            sound(game, SFX_BAREXP);
            self.sp_state = 10;
        }
        match self.sp_state {
            2 | 4 | 6 => {
                let (v, goal) = match self.sp_state { 2 => (&mut self.cnt_kills[0], gk), 4 => (&mut self.cnt_items[0], gi), _ => (&mut self.cnt_secret[0], gs) };
                *v += 2;
                if self.bcnt & 3 == 0 { sound(game, SFX_PISTOL); }
                if *v >= goal {
                    *v = goal;
                    sound(game, SFX_BAREXP);
                    self.sp_state += 1;
                }
            }
            8 => {
                if self.bcnt & 3 == 0 { sound(game, SFX_PISTOL); }
                self.cnt_time += 3;
                if self.cnt_time >= gt { self.cnt_time = gt; }
                self.cnt_par += 3;
                if self.cnt_par >= gp {
                    self.cnt_par = gp;
                    if self.cnt_time >= gt {
                        sound(game, SFX_BAREXP);
                        self.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.accelerate {
                    sound(game, SFX_SGCOCK);
                    self.next_phase(game);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 { self.sp_state += 1; self.cnt_pause = TICRATE; }
            }
            _ => {}
        }
    }

    // ---- cooperative (10 §5.5) ----
    fn init_netgame_stats(&mut self, game: &mut Game) {
        self.state = WiState::StatCount;
        self.accelerate = false;
        self.ng_state = 1;
        self.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if !game.playeringame[i] { continue; }
            self.cnt_kills[i] = 0; self.cnt_items[i] = 0; self.cnt_secret[i] = 0; self.cnt_frags[i] = 0;
            self.dofrags = self.dofrags.wrapping_add(self.frag_sum(game, i));
        }
        self.dofrags = (self.dofrags != 0) as i32;
        self.init_animated_back(game);
    }

    fn update_netgame_stats(&mut self, game: &mut Game) {
        self.update_animated_back();
        let goal = |s: &Self, i: usize, k: usize| -> i32 {
            let p = &s.wbs.plyr[i];
            match k { 0 => p.skills.wrapping_mul(100) / s.wbs.maxkills, 1 => p.sitems.wrapping_mul(100) / s.wbs.maxitems, _ => p.ssecret.wrapping_mul(100) / s.wbs.maxsecret }
        };
        if self.accelerate && self.ng_state != 10 {
            self.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !game.playeringame[i] { continue; }
                self.cnt_kills[i] = goal(self, i, 0);
                self.cnt_items[i] = goal(self, i, 1);
                self.cnt_secret[i] = goal(self, i, 2);
                if self.dofrags != 0 { self.cnt_frags[i] = self.frag_sum(game, i); }
            }
            sound(game, SFX_BAREXP);
            self.ng_state = 10;
        }
        match self.ng_state {
            2 | 4 | 6 => {
                if self.bcnt & 3 == 0 { sound(game, SFX_PISTOL); }
                let k = ((self.ng_state - 2) / 2) as usize;
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !game.playeringame[i] { continue; }
                    let g = goal(self, i, k);
                    let v = match k { 0 => &mut self.cnt_kills[i], 1 => &mut self.cnt_items[i], _ => &mut self.cnt_secret[i] };
                    *v += 2;
                    if *v >= g { *v = g; } else { still = true; }
                }
                if !still {
                    sound(game, SFX_BAREXP);
                    if self.ng_state == 6 { self.ng_state += 1 + 2 * (self.dofrags == 0) as i32; } else { self.ng_state += 1; }
                }
            }
            8 => {
                if self.bcnt & 3 == 0 { sound(game, SFX_PISTOL); }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !game.playeringame[i] { continue; }
                    self.cnt_frags[i] += 1;
                    let f = self.frag_sum(game, i);
                    if self.cnt_frags[i] >= f { self.cnt_frags[i] = f; } else { still = true; }
                }
                if !still { sound(game, SFX_PLDETH); self.ng_state += 1; }
            }
            10 => {
                if self.accelerate {
                    sound(game, SFX_SGCOCK);
                    self.next_phase(game);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 { self.ng_state += 1; self.cnt_pause = TICRATE; }
            }
            _ => {}
        }
    }

    // ---- deathmatch (10 §5.6) ----
    fn init_deathmatch_stats(&mut self, game: &mut Game) {
        self.state = WiState::StatCount;
        self.accelerate = false;
        self.dm_state = 1;
        self.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if game.playeringame[i] {
                for j in 0..MAXPLAYERS { if game.playeringame[j] { self.dm_frags[i][j] = 0; } }
                self.dm_totals[i] = 0;
            }
        }
        self.init_animated_back(game);
    }

    fn update_deathmatch_stats(&mut self, game: &mut Game) {
        self.update_animated_back();
        if self.accelerate && self.dm_state != 4 {
            self.accelerate = false;
            for i in 0..MAXPLAYERS {
                if game.playeringame[i] {
                    for j in 0..MAXPLAYERS { if game.playeringame[j] { self.dm_frags[i][j] = self.wbs.plyr[i].frags[j]; } }
                    self.dm_totals[i] = self.frag_sum(game, i);
                }
            }
            sound(game, SFX_BAREXP);
            self.dm_state = 4;
        }
        match self.dm_state {
            2 => {
                if self.bcnt & 3 == 0 { sound(game, SFX_PISTOL); }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !game.playeringame[i] { continue; }
                    for j in 0..MAXPLAYERS {
                        if game.playeringame[j] && self.dm_frags[i][j] != self.wbs.plyr[i].frags[j] {
                            if self.wbs.plyr[i].frags[j] < 0 { self.dm_frags[i][j] -= 1; } else { self.dm_frags[i][j] += 1; }
                            self.dm_frags[i][j] = self.dm_frags[i][j].clamp(-99, 99);
                            still = true;
                        }
                    }
                    self.dm_totals[i] = self.frag_sum(game, i).clamp(-99, 99);
                }
                if !still { sound(game, SFX_BAREXP); self.dm_state += 1; }
            }
            4 => {
                if self.accelerate {
                    sound(game, SFX_SLOP);
                    self.next_phase(game);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 { self.dm_state += 1; self.cnt_pause = TICRATE; }
            }
            _ => {}
        }
    }

    // ---- drawing ----
    /// Draw the whole intermission picture into screen 0 (10 §5.3 - §5.7).
    pub fn drawer(&self, game: &Game, video: &mut Video) {
        let wad = game.wad.clone();
        let wad = &*wad;
        let scr = &mut video.screens[0][..];
        // background
        let bg = if self.commercial || self.wbs.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", self.wbs.epsd) };
        draw(scr, wad, 0, 0, &bg);
        // animations
        if self.anims_on() {
            for (i, a) in anim_defs(self.wbs.epsd).iter().enumerate() {
                let s = &self.anims[i];
                if s.ctr >= 0 {
                    let j = if self.wbs.epsd == 1 && i == 8 { 4 } else { i };
                    draw(scr, wad, a.x, a.y, &format!("WIA{}{:02}{:02}", self.wbs.epsd, j, s.ctr));
                }
            }
        }
        match self.state {
            WiState::StatCount => {
                if self.deathmatch { self.draw_deathmatch_stats(game, scr, wad); }
                else if self.netgame { self.draw_netgame_stats(game, scr, wad); }
                else { self.draw_stats(scr, wad); }
            }
            WiState::ShowNextLoc | WiState::NoState => self.draw_show_next_loc(scr, wad, self.state == WiState::NoState || self.snl_pointeron),
        }
    }

    fn lname(&self, map: i32) -> String {
        if self.commercial { format!("CWILV{:02}", map) } else { format!("WILV{}{}", self.wbs.epsd, map) }
    }

    /// "Finished" (10 §5.3).
    fn draw_lf(&self, scr: &mut [u8], wad: &Wad) {
        let mut y = 2;
        if self.commercial && self.wbs.last == 32 {
            // MAP33: only "finished"
        } else {
            if self.commercial && self.wbs.last > 32 { crate::fatal(&format!("WI: no level name for map {}", self.wbs.last + 1)); }
            let ln = lump(wad, &self.lname(self.wbs.last));
            draw_patch(scr, (320 - width(ln)) / 2, y, ln);
            y += (5 * height(ln)) / 4;
        }
        let f = lump(wad, "WIF");
        draw_patch(scr, (320 - width(f)) / 2, y, f);
    }

    /// "Entering" (10 §5.3).
    fn draw_el(&self, scr: &mut [u8], wad: &Wad) {
        let e = lump(wad, "WIENTER");
        draw_patch(scr, (320 - width(e)) / 2, 2, e);
        let ln = lump(wad, &self.lname(self.wbs.next));
        let y = 2 + (5 * height(ln)) / 4;
        draw_patch(scr, (320 - width(ln)) / 2, y, ln);
    }

    fn draw_on_lnode(&self, scr: &mut [u8], wad: &Wad, n: usize, names: &[&str]) {
        let (x, y) = LNODES[self.wbs.epsd as usize][n];
        for name in names {
            let p = lump(wad, name);
            let h = crate::video::patch_header(p);
            let left = x - h.leftoffset;
            let top = y - h.topoffset;
            let right = left + h.width;
            let bottom = top + h.height;
            if left >= 0 && right < SCREENWIDTH as i32 && top >= 0 && bottom < SCREENHEIGHT as i32 {
                draw_patch(scr, x, y, p);
                return;
            }
        }
    }

    fn draw_show_next_loc(&self, scr: &mut [u8], wad: &Wad, pointer: bool) {
        if !self.commercial {
            if self.wbs.epsd > 2 { self.draw_el(scr, wad); return; }
            let last = if self.wbs.last == 8 { self.wbs.next - 1 } else { self.wbs.last };
            for i in 0..=last.min(8) { if i >= 0 { self.draw_on_lnode(scr, wad, i as usize, &["WISPLAT"]); } }
            if self.wbs.didsecret { self.draw_on_lnode(scr, wad, 8, &["WISPLAT"]); }
            if pointer && (0..9).contains(&self.wbs.next) { self.draw_on_lnode(scr, wad, self.wbs.next as usize, &["WIURH0", "WIURH1"]); }
        }
        if !self.commercial || self.wbs.next != 30 { self.draw_el(scr, wad); }
    }

    fn draw_stats(&self, scr: &mut [u8], wad: &Wad) {
        let lh = (3 * height(lump(wad, "WINUM0"))) / 2;
        self.draw_lf(scr, wad);
        draw(scr, wad, 50, 50, "WIOSTK");
        draw_percent(scr, wad, 270, 50, self.cnt_kills[0]);
        draw(scr, wad, 50, 50 + lh, "WIOSTI");
        draw_percent(scr, wad, 270, 50 + lh, self.cnt_items[0]);
        draw(scr, wad, 50, 50 + 2 * lh, "WISCRT2");
        draw_percent(scr, wad, 270, 50 + 2 * lh, self.cnt_secret[0]);
        draw(scr, wad, 16, 168, "WITIME");
        draw_time(scr, wad, 160 - 16, 168, self.cnt_time);
        if self.wbs.epsd < 3 {
            draw(scr, wad, 160 + 16, 168, "WIPAR");
            draw_time(scr, wad, 320 - 16, 168, self.cnt_par);
        }
    }

    fn draw_netgame_stats(&self, game: &Game, scr: &mut [u8], wad: &Wad) {
        let star = lump(wad, "STFST01");
        let statsx = 32 + width(star) / 2 + 32 * (self.dofrags == 0) as i32;
        let pwidth = width(lump(wad, "WIPCNT"));
        self.draw_lf(scr, wad);
        let kills = lump(wad, "WIOSTK");
        draw_patch(scr, statsx + 64 - width(kills), 50, kills);
        let items = lump_opt(wad, "WIOBJ").unwrap_or_else(|| lump(wad, "WIOSTI"));
        draw_patch(scr, statsx + 128 - width(items), 50, items);
        let secret = lump(wad, "WIOSTS");
        draw_patch(scr, statsx + 192 - width(secret), 50, secret);
        if self.dofrags != 0 {
            let frags = lump(wad, "WIFRGS");
            draw_patch(scr, statsx + 256 - width(frags), 50, frags);
        }
        let mut y = 50 + height(kills);
        for i in 0..MAXPLAYERS {
            if !game.playeringame[i] { continue; }
            let mut x = statsx;
            let p = lump(wad, &format!("STPB{}", i));
            draw_patch(scr, x - width(p), y, p);
            if i == self.me { draw_patch(scr, x - width(p), y, star); }
            x += 64;
            draw_percent(scr, wad, x - pwidth, y + 10, self.cnt_kills[i]); x += 64;
            draw_percent(scr, wad, x - pwidth, y + 10, self.cnt_items[i]); x += 64;
            draw_percent(scr, wad, x - pwidth, y + 10, self.cnt_secret[i]); x += 64;
            if self.dofrags != 0 { draw_num(scr, wad, x, y + 10, self.cnt_frags[i], -1); }
            y += 33;
        }
    }

    fn draw_deathmatch_stats(&self, game: &Game, scr: &mut [u8], wad: &Wad) {
        self.draw_lf(scr, wad);
        let total = lump(wad, "WIMSTT");
        draw_patch(scr, 269 - width(total) / 2, 68 - 33 + 10, total);
        draw(scr, wad, 10, 100, "WIKILRS");
        draw(scr, wad, 5, 50, "WIVCTMS");
        let mut x = 42 + 40;
        let mut y = 68;
        for i in 0..MAXPLAYERS {
            if game.playeringame[i] {
                let p = lump(wad, &format!("STPB{}", i));
                draw_patch(scr, x - width(p) / 2, 68 - 33, p);
                draw_patch(scr, 42 - width(p) / 2, y, p);
                if i == self.me {
                    draw_patch(scr, x - width(p) / 2, 68 - 33, lump(wad, "STFDEAD0"));
                    draw_patch(scr, 42 - width(p) / 2, y, lump(wad, "STFST01"));
                }
            }
            x += 40;
            y += 33;
        }
        let mut y = 68 + 10;
        let w = width(lump(wad, "WINUM0"));
        for i in 0..MAXPLAYERS {
            let mut x = 42 + 40;
            if game.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if game.playeringame[j] { draw_num(scr, wad, x + w, y, self.dm_frags[i][j], 2); }
                    x += 40;
                }
                draw_num(scr, wad, 269 + w, y, self.dm_totals[i], 2);
            }
            y += 33;
        }
    }
}

impl Default for Intermission { fn default() -> Self { Self::new() } }

/// The end of the intermission (G_WorldDone, 01 §6.4): going to the next level becomes the pending change
/// (game.gameaction = WorldDone, which the game carries out as "make the next map current and start it").
/// A secret exit marks the local player as having visited the secret level. In Doom II, after maps 6, 11, 20, 30
/// and after 15 and 31 with a secret exit, the text screen comes at once instead: game.gameaction = Nothing,
/// game.gamestate = Finale, and UiEvent::StartFinale is pushed — the engine must call Finale::start before the next tic.
pub fn world_done(game: &mut Game) {
    game.gameaction = GameAction::WorldDone;
    if game.secretexit { game.players[game.consoleplayer].didsecret = true; }
    if game.commercial() {
        let finale = match game.gamemap {
            15 | 31 => game.secretexit,
            6 | 11 | 20 | 30 => true,
            _ => false,
        };
        if finale {
            game.gameaction = GameAction::Nothing;
            game.gamestate = GameState::Finale;
            game.viewactive = false;
            game.ui_events.push(UiEvent::StartFinale);
        }
    }
}

/// Number right-aligned at x (10 §5.3). digits < 0: as many as needed. Returns the new left x.
fn draw_num(scr: &mut [u8], wad: &Wad, mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
    let fontwidth = width(lump(wad, "WINUM0"));
    let mut digits = digits;
    if digits < 0 {
        if n == 0 { digits = 1; } else {
            digits = 0;
            let mut t = n;
            while t != 0 { t /= 10; digits += 1; }
        }
    }
    let neg = n < 0;
    let mut n = if neg { n.wrapping_neg() } else { n };
    if n == 1994 { return 0; }
    while digits > 0 {
        digits -= 1;
        x -= fontwidth;
        let d = (n % 10).unsigned_abs();
        draw_patch(scr, x, y, lump(wad, &format!("WINUM{}", d)));
        n /= 10;
    }
    if neg {
        if let Some(m) = lump_opt(wad, "WIMINUS") { x -= 8; draw_patch(scr, x, y, m); }
    }
    x
}

fn draw_percent(scr: &mut [u8], wad: &Wad, x: i32, y: i32, p: i32) {
    if p < 0 { return; }
    draw(scr, wad, x, y, "WIPCNT");
    draw_num(scr, wad, x, y, p, -1);
}

fn draw_time(scr: &mut [u8], wad: &Wad, mut x: i32, y: i32, t: i32) {
    if t < 0 { return; }
    let colon = lump(wad, "WICOLON");
    if t <= 61 * 59 {
        let mut div = 1;
        loop {
            let n = (t / div) % 60;
            x = draw_num(scr, wad, x, y, n, 2) - width(colon);
            div *= 60;
            if div == 60 || t / div != 0 { draw_patch(scr, x, y, colon); }
            if t / div == 0 { break; }
        }
    } else {
        let s = lump(wad, "WISUCKS");
        draw_patch(scr, x - width(s), y, s);
    }
}
