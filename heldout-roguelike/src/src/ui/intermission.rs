//! The intermission between levels (chapter 10 §5).
use super::{draw, patch, patch_dims, sfx, GameId, UiHost};
use crate::play::world::{Player, BT_ATTACK, BT_USE, MAXPLAYERS};
use crate::wad::Wad;

/// The numbers of one player given to the intermission (chapter 01 §6.2 step 6).
#[derive(Clone, Copy, Default, Debug)]
pub struct WbPlayer {
    pub in_game: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    /// the level clock, in tics
    pub time: i32,
    pub frags: [i32; 4],
}

/// What the intermission is given (chapter 01 §6.2 step 6).
#[derive(Clone, Copy, Default, Debug)]
pub struct WbStart {
    /// episode, from 1 (1 in Doom II)
    pub episode: i32,
    /// the completed map, from 1
    pub last: i32,
    /// the next map, from 1
    pub next: i32,
    /// the local player has visited the secret level
    pub didsecret: bool,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    /// par time in tics (or the raw value of chapter 01 §6.5)
    pub partime: i32,
    /// the local player's number
    pub pnum: usize,
    pub plyr: [WbPlayer; 4],
    /// network game (cooperative table unless `deathmatch`)
    pub netgame: bool,
    pub deathmatch: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Phase {
    Stats,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Mode {
    Single,
    Coop,
    Deathmatch,
}

/// One animation of the episode maps: always cycling (period) or shown for a next map (level).
#[derive(Clone, Copy)]
struct AnimDef {
    always: bool,
    period: i32,
    nanims: i32,
    x: i32,
    y: i32,
    /// for level animations: the next map (from 0) for which it appears
    level: i32,
}

const fn al(period: i32, x: i32, y: i32) -> AnimDef {
    AnimDef { always: true, period, nanims: 3, x, y, level: 0 }
}
const fn lv(nanims: i32, x: i32, y: i32, level: i32) -> AnimDef {
    AnimDef { always: false, period: 11, nanims, x, y, level }
}

static ANIMS_E1: [AnimDef; 10] = [
    al(11, 224, 104),
    al(11, 184, 160),
    al(11, 112, 136),
    al(11, 72, 112),
    al(11, 88, 96),
    al(11, 64, 48),
    al(11, 192, 40),
    al(11, 136, 16),
    al(11, 80, 16),
    al(11, 64, 24),
];
static ANIMS_E2: [AnimDef; 9] = [
    lv(1, 128, 136, 1),
    lv(1, 128, 136, 2),
    lv(1, 128, 136, 3),
    lv(1, 128, 136, 4),
    lv(1, 128, 136, 5),
    lv(1, 128, 136, 6),
    lv(1, 128, 136, 7),
    lv(3, 192, 144, 8),
    lv(1, 128, 136, 8),
];
static ANIMS_E3: [AnimDef; 6] = [
    al(11, 104, 168),
    al(11, 40, 136),
    al(11, 160, 96),
    al(11, 104, 80),
    al(11, 120, 32),
    al(8, 40, 0),
];

/// Places of the maps on the episode maps (chapter 10 §5.7).
static LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

const TICRATE: i32 = 35;

#[derive(Clone, Copy, Default)]
struct AnimState {
    ctr: i32,
    nexttic: i32,
}

/// The intermission. Create one with `new()` at program start and keep it: the pointer visibility
/// and the cooperative "frags were shown" mark outlive one intermission.
pub struct Intermission {
    wb: WbStart,
    commercial: bool,
    /// episode from 0, corrected (episodes above 3 count 3 less before Ultimate Doom)
    epsd: i32,
    /// completed and next map, from 0
    last: i32,
    next: i32,
    mode: Mode,
    phase: Phase,
    accelerate: bool,
    /// intermission clock
    bcnt: i32,
    cnt: i32,
    cnt_pause: i32,
    /// sp_state / ng_state / dm_state
    st: i32,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    cnt_frags: [i32; 4],
    cnt_time: i32,
    cnt_par: i32,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    anims: Vec<AnimState>,
    /// pointer visible ("you are here"); persists between intermissions
    pointeron: bool,
    /// frags shown in the cooperative table; persists (chapter 10 §5.5)
    dofrags: i32,
    finished: bool,
}

impl Default for Intermission {
    fn default() -> Self {
        Self::new()
    }
}

impl Intermission {
    pub fn new() -> Intermission {
        Intermission {
            wb: WbStart::default(),
            commercial: false,
            epsd: 0,
            last: 0,
            next: 0,
            mode: Mode::Single,
            phase: Phase::Stats,
            accelerate: false,
            bcnt: 0,
            cnt: 0,
            cnt_pause: 0,
            st: 0,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            cnt_frags: [0; 4],
            cnt_time: 0,
            cnt_par: 0,
            dm_frags: [[0; 4]; 4],
            dm_totals: [0; 4],
            anims: Vec::new(),
            pointeron: false,
            dofrags: 0,
            finished: false,
        }
    }

    /// Starts the intermission: the statistics begin, with the animation setup (and its display
    /// draws in episodes 1 and 3).
    pub fn start(&mut self, wb: &WbStart, game: &GameId, host: &mut dyn UiHost) {
        let mut wb = *wb;
        if wb.maxkills == 0 {
            wb.maxkills = 1;
        }
        if wb.maxitems == 0 {
            wb.maxitems = 1;
        }
        if wb.maxsecret == 0 {
            wb.maxsecret = 1;
        }
        self.commercial = game.commercial();
        self.epsd = wb.episode - 1;
        if !self.commercial && !game.ultimate_or_later() && self.epsd > 2 {
            self.epsd -= 3;
        }
        self.last = wb.last - 1;
        self.next = wb.next - 1;
        self.wb = wb;
        self.accelerate = false;
        self.bcnt = 0;
        self.cnt = 0;
        self.finished = false;
        self.mode = if wb.deathmatch {
            Mode::Deathmatch
        } else if wb.netgame {
            Mode::Coop
        } else {
            Mode::Single
        };
        self.phase = Phase::Stats;
        self.st = 1;
        self.cnt_pause = TICRATE;
        match self.mode {
            Mode::Single => {
                self.cnt_kills[0] = -1;
                self.cnt_items[0] = -1;
                self.cnt_secret[0] = -1;
                self.cnt_time = -1;
                self.cnt_par = -1;
            }
            Mode::Coop => {
                let mut df = self.dofrags;
                for i in 0..MAXPLAYERS {
                    if !self.wb.plyr[i].in_game {
                        continue;
                    }
                    self.cnt_kills[i] = 0;
                    self.cnt_items[i] = 0;
                    self.cnt_secret[i] = 0;
                    self.cnt_frags[i] = 0;
                    df = df.wrapping_add(self.frag_sum(i));
                }
                self.dofrags = (df != 0) as i32;
            }
            Mode::Deathmatch => {
                for i in 0..MAXPLAYERS {
                    if self.wb.plyr[i].in_game {
                        for j in 0..MAXPLAYERS {
                            if self.wb.plyr[j].in_game {
                                self.dm_frags[i][j] = 0;
                            }
                        }
                        self.dm_totals[i] = 0;
                    }
                }
            }
        }
        self.init_animated_back(host);
    }

    /// True once the end phase is over.
    pub fn finished(&self) -> bool {
        self.finished
    }

    fn anim_defs(&self) -> &'static [AnimDef] {
        if self.commercial {
            return &[];
        }
        match self.epsd {
            0 => &ANIMS_E1,
            1 => &ANIMS_E2,
            2 => &ANIMS_E3,
            _ => &[],
        }
    }

    fn init_animated_back(&mut self, host: &mut dyn UiHost) {
        let defs = self.anim_defs();
        self.anims = vec![AnimState::default(); defs.len()];
        for (i, a) in defs.iter().enumerate() {
            self.anims[i].ctr = -1;
            if a.always {
                self.anims[i].nexttic = self.bcnt + 1 + host.m_random() % a.period;
            } else {
                self.anims[i].nexttic = self.bcnt + 1;
            }
        }
    }

    fn update_animated_back(&mut self) {
        let defs = self.anim_defs();
        for (i, a) in defs.iter().enumerate() {
            let s = &mut self.anims[i];
            if self.bcnt != s.nexttic {
                continue;
            }
            if a.always {
                s.ctr += 1;
                if s.ctr >= a.nanims {
                    s.ctr = 0;
                }
                s.nexttic = self.bcnt + a.period;
            } else if !(self.phase == Phase::Stats && i == 7) && self.next == a.level {
                s.ctr += 1;
                if s.ctr == a.nanims {
                    s.ctr -= 1;
                }
                s.nexttic = self.bcnt + a.period;
            }
        }
    }

    fn frag_sum(&self, i: usize) -> i32 {
        let mut f: i32 = 0;
        for j in 0..MAXPLAYERS {
            if self.wb.plyr[j].in_game && j != i {
                f = f.wrapping_add(self.wb.plyr[i].frags[j]);
            }
        }
        f.wrapping_sub(self.wb.plyr[i].frags[i])
    }

    fn init_show_next_loc(&mut self, host: &mut dyn UiHost) {
        self.phase = Phase::ShowNextLoc;
        self.accelerate = false;
        self.cnt = 4 * TICRATE;
        self.init_animated_back(host);
    }

    fn init_no_state(&mut self) {
        self.phase = Phase::NoState;
        self.accelerate = false;
        self.cnt = 10;
        // the end phase always shows the pointer, and it stays visible for the next time
        self.pointeron = true;
    }

    fn after_stats(&mut self, host: &mut dyn UiHost) {
        if self.commercial {
            self.init_no_state();
        } else {
            self.init_show_next_loc(host);
        }
    }

    /// One tic (chapter 10 §5.2). `players` are the four players with this tic's command; fire
    /// and use are marked as held or not (`attackdown`, `usedown`). Returns true when the
    /// intermission is over (then going to the next level becomes the pending change).
    pub fn ticker(&mut self, players: &mut [Player; 4], ingame: &[bool; 4], host: &mut dyn UiHost) -> bool {
        if self.finished {
            return true;
        }
        self.bcnt += 1;
        if self.bcnt == 1 {
            host.change_music(if self.commercial { "dm2int" } else { "inter" }, true);
        }
        for i in 0..MAXPLAYERS {
            if !ingame[i] {
                continue;
            }
            let p = &mut players[i];
            if p.cmd.buttons & BT_ATTACK != 0 {
                if !p.attackdown {
                    self.accelerate = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if p.cmd.buttons & BT_USE != 0 {
                if !p.usedown {
                    self.accelerate = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
        match self.phase {
            Phase::Stats => match self.mode {
                Mode::Single => self.update_stats(host),
                Mode::Coop => self.update_netgame_stats(host),
                Mode::Deathmatch => self.update_deathmatch_stats(host),
            },
            Phase::ShowNextLoc => {
                self.update_animated_back();
                self.cnt -= 1;
                if self.cnt == 0 || self.accelerate {
                    self.init_no_state();
                } else {
                    self.pointeron = (self.cnt & 31) < 20;
                }
            }
            Phase::NoState => {
                self.update_animated_back();
                self.cnt -= 1;
                if self.cnt == 0 {
                    self.finished = true;
                }
            }
        }
        self.finished
    }

    fn update_stats(&mut self, host: &mut dyn UiHost) {
        self.update_animated_back();
        let me = self.wb.pnum;
        let pl = self.wb.plyr[me];
        let gk = pl.kills.wrapping_mul(100) / self.wb.maxkills;
        let gi = pl.items.wrapping_mul(100) / self.wb.maxitems;
        let gs = pl.secrets.wrapping_mul(100) / self.wb.maxsecret;
        let gt = pl.time / TICRATE;
        let gp = self.wb.partime / TICRATE;
        if self.accelerate && self.st != 10 {
            self.accelerate = false;
            self.cnt_kills[0] = gk;
            self.cnt_items[0] = gi;
            self.cnt_secret[0] = gs;
            self.cnt_time = gt;
            self.cnt_par = gp;
            host.start_sound(sfx("barexp"));
            self.st = 10;
        }
        match self.st {
            2 | 4 | 6 => {
                let (v, goal) = match self.st {
                    2 => (&mut self.cnt_kills[0], gk),
                    4 => (&mut self.cnt_items[0], gi),
                    _ => (&mut self.cnt_secret[0], gs),
                };
                *v += 2;
                if self.bcnt & 3 == 0 {
                    host.start_sound(sfx("pistol"));
                }
                if *v >= goal {
                    *v = goal;
                    host.start_sound(sfx("barexp"));
                    self.st += 1;
                }
            }
            8 => {
                if self.bcnt & 3 == 0 {
                    host.start_sound(sfx("pistol"));
                }
                self.cnt_time += 3;
                if self.cnt_time >= gt {
                    self.cnt_time = gt;
                }
                self.cnt_par += 3;
                if self.cnt_par >= gp {
                    self.cnt_par = gp;
                    if self.cnt_time >= gt {
                        host.start_sound(sfx("barexp"));
                        self.st += 1;
                    }
                }
            }
            10 => {
                if self.accelerate {
                    host.start_sound(sfx("sgcock"));
                    self.after_stats(host);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.st += 1;
                    self.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn update_netgame_stats(&mut self, host: &mut dyn UiHost) {
        self.update_animated_back();
        let goal = |s: &Self, i: usize, k: i32| -> i32 {
            let p = s.wb.plyr[i];
            match k {
                0 => p.kills.wrapping_mul(100) / s.wb.maxkills,
                1 => p.items.wrapping_mul(100) / s.wb.maxitems,
                _ => p.secrets.wrapping_mul(100) / s.wb.maxsecret,
            }
        };
        if self.accelerate && self.st != 10 {
            self.accelerate = false;
            for i in 0..MAXPLAYERS {
                if !self.wb.plyr[i].in_game {
                    continue;
                }
                self.cnt_kills[i] = goal(self, i, 0);
                self.cnt_items[i] = goal(self, i, 1);
                self.cnt_secret[i] = goal(self, i, 2);
                if self.dofrags != 0 {
                    self.cnt_frags[i] = self.frag_sum(i);
                }
            }
            host.start_sound(sfx("barexp"));
            self.st = 10;
        }
        match self.st {
            2 | 4 | 6 => {
                if self.bcnt & 3 == 0 {
                    host.start_sound(sfx("pistol"));
                }
                let k = (self.st / 2 - 1) as i32;
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !self.wb.plyr[i].in_game {
                        continue;
                    }
                    let g = goal(self, i, k);
                    let v = match k {
                        0 => &mut self.cnt_kills[i],
                        1 => &mut self.cnt_items[i],
                        _ => &mut self.cnt_secret[i],
                    };
                    *v += 2;
                    if *v >= g {
                        *v = g;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    host.start_sound(sfx("barexp"));
                    if self.st == 6 {
                        self.st += 1 + 2 * (self.dofrags == 0) as i32;
                    } else {
                        self.st += 1;
                    }
                }
            }
            8 => {
                if self.bcnt & 3 == 0 {
                    host.start_sound(sfx("pistol"));
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !self.wb.plyr[i].in_game {
                        continue;
                    }
                    self.cnt_frags[i] += 1;
                    let f = self.frag_sum(i);
                    if self.cnt_frags[i] >= f {
                        self.cnt_frags[i] = f;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    host.start_sound(sfx("pldeth"));
                    self.st += 1;
                }
            }
            10 => {
                if self.accelerate {
                    host.start_sound(sfx("sgcock"));
                    self.after_stats(host);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.st += 1;
                    self.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    fn update_deathmatch_stats(&mut self, host: &mut dyn UiHost) {
        self.update_animated_back();
        if self.accelerate && self.st != 4 {
            self.accelerate = false;
            for i in 0..MAXPLAYERS {
                if self.wb.plyr[i].in_game {
                    for j in 0..MAXPLAYERS {
                        if self.wb.plyr[j].in_game {
                            self.dm_frags[i][j] = self.wb.plyr[i].frags[j];
                        }
                    }
                    self.dm_totals[i] = self.frag_sum(i);
                }
            }
            host.start_sound(sfx("barexp"));
            self.st = 4;
        }
        match self.st {
            2 => {
                if self.bcnt & 3 == 0 {
                    host.start_sound(sfx("pistol"));
                }
                let mut still = false;
                for i in 0..MAXPLAYERS {
                    if !self.wb.plyr[i].in_game {
                        continue;
                    }
                    for j in 0..MAXPLAYERS {
                        if self.wb.plyr[j].in_game && self.dm_frags[i][j] != self.wb.plyr[i].frags[j] {
                            if self.wb.plyr[i].frags[j] < 0 {
                                self.dm_frags[i][j] -= 1;
                            } else {
                                self.dm_frags[i][j] += 1;
                            }
                            self.dm_frags[i][j] = self.dm_frags[i][j].clamp(-99, 99);
                            still = true;
                        }
                    }
                    self.dm_totals[i] = self.frag_sum(i).clamp(-99, 99);
                }
                if !still {
                    host.start_sound(sfx("barexp"));
                    self.st += 1;
                }
            }
            4 => {
                if self.accelerate {
                    host.start_sound(sfx("slop"));
                    self.after_stats(host);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.st += 1;
                    self.cnt_pause = TICRATE;
                }
            }
            _ => {}
        }
    }

    // ------------------------------------------------------------ drawing

    fn lname(&self, map0: i32) -> String {
        if self.commercial {
            format!("CWILV{:02}", map0)
        } else {
            format!("WILV{}{}", self.epsd, map0)
        }
    }

    /// Draws the picture of the intermission (chapter 10 §5.3 to §5.7).
    pub fn drawer(&self, screen: &mut [u8], wad: &Wad) {
        let bg = if self.commercial || self.epsd >= 3 { "INTERPIC".to_string() } else { format!("WIMAP{}", self.epsd) };
        draw(screen, 0, 0, patch(wad, &bg));
        self.draw_animated_back(screen, wad);
        match self.phase {
            Phase::Stats => {
                self.draw_lf(screen, wad);
                match self.mode {
                    Mode::Single => self.draw_stats(screen, wad),
                    Mode::Coop => self.draw_netgame_stats(screen, wad),
                    Mode::Deathmatch => self.draw_deathmatch_stats(screen, wad),
                }
            }
            Phase::ShowNextLoc | Phase::NoState => self.draw_show_next_loc(screen, wad),
        }
    }

    fn draw_animated_back(&self, screen: &mut [u8], wad: &Wad) {
        let defs = self.anim_defs();
        for (i, a) in defs.iter().enumerate() {
            let s = self.anims[i];
            if s.ctr >= 0 {
                // animation 8 of episode 2 uses the pictures of animation 4
                let n = if self.epsd == 1 && i == 8 { 4 } else { i };
                draw(screen, a.x, a.y, patch(wad, &format!("WIA{}{:02}{:02}", self.epsd, n, s.ctr)));
            }
        }
    }

    /// "Finished" (§5.3).
    fn draw_lf(&self, screen: &mut [u8], wad: &Wad) {
        let mut y = 2;
        let fin = patch(wad, "WIF");
        if !self.commercial || self.last < 32 {
            let ln = patch(wad, &self.lname(self.last));
            let (w, h, _, _) = patch_dims(ln);
            draw(screen, (320 - w) / 2, y, ln);
            y += (5 * h) / 4;
            draw(screen, (320 - patch_dims(fin).0) / 2, y, fin);
        } else if self.last == 32 {
            draw(screen, (320 - patch_dims(fin).0) / 2, y, fin);
        } else {
            crate::fatal(&format!("WI_drawLF: Bad map number {}", self.last + 1));
        }
    }

    /// "Entering" (§5.3).
    fn draw_el(&self, screen: &mut [u8], wad: &Wad) {
        if self.commercial && self.next == 30 {
            return;
        }
        let ent = patch(wad, "WIENTER");
        let y = 2;
        draw(screen, (320 - patch_dims(ent).0) / 2, y, ent);
        let ln = patch(wad, &self.lname(self.next));
        let (w, h, _, _) = patch_dims(ln);
        draw(screen, (320 - w) / 2, y + (5 * h) / 4, ln);
    }

    fn draw_on_lnode(&self, screen: &mut [u8], wad: &Wad, n: i32, names: &[&str]) {
        if !(0..9).contains(&n) {
            return;
        }
        let (x, y) = LNODES[self.epsd as usize][n as usize];
        for name in names {
            let Some(d) = wad.lump_by_name(name) else { break };
            let (w, h, lo, to) = patch_dims(d);
            let left = x - lo;
            let top = y - to;
            if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
                draw(screen, x, y, d);
                return;
            }
        }
    }

    fn draw_show_next_loc(&self, screen: &mut [u8], wad: &Wad) {
        if !self.commercial {
            if self.epsd > 2 {
                self.draw_el(screen, wad);
                return;
            }
            let last = if self.last == 8 { self.next - 1 } else { self.last };
            for i in 0..=last {
                self.draw_on_lnode(screen, wad, i, &["WISPLAT"]);
            }
            if self.wb.didsecret {
                self.draw_on_lnode(screen, wad, 8, &["WISPLAT"]);
            }
            if self.pointeron || self.phase == Phase::NoState {
                self.draw_on_lnode(screen, wad, self.next, &["WIURH0", "WIURH1"]);
            }
        }
        self.draw_el(screen, wad);
    }

    /// Right-aligned number (§5.3). `digits` < 0: as many as needed. Returns the new x.
    fn draw_num(screen: &mut [u8], wad: &Wad, mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fontwidth = patch_dims(patch(wad, "WINUM0")).0;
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
        while digits > 0 {
            digits -= 1;
            x -= fontwidth;
            draw(screen, x, y, patch(wad, &format!("WINUM{}", (n % 10).abs())));
            n /= 10;
        }
        if neg {
            if let Some(m) = wad.lump_by_name("WIMINUS") {
                x -= 8;
                draw(screen, x, y, m);
            }
        }
        x
    }

    fn draw_percent(screen: &mut [u8], wad: &Wad, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        draw(screen, x, y, patch(wad, "WIPCNT"));
        Self::draw_num(screen, wad, x, y, p, -1);
    }

    fn draw_time(screen: &mut [u8], wad: &Wad, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let colon = patch(wad, "WICOLON");
            let cw = patch_dims(colon).0;
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = Self::draw_num(screen, wad, x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    draw(screen, x, y, colon);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let sucks = patch(wad, "WISUCKS");
            draw(screen, x - patch_dims(sucks).0, y, sucks);
        }
    }

    fn draw_stats(&self, screen: &mut [u8], wad: &Wad) {
        let lh = (3 * patch_dims(patch(wad, "WINUM0")).1) / 2;
        draw(screen, 50, 50, patch(wad, "WIOSTK"));
        Self::draw_percent(screen, wad, 270, 50, self.cnt_kills[0]);
        draw(screen, 50, 50 + lh, patch(wad, "WIOSTI"));
        Self::draw_percent(screen, wad, 270, 50 + lh, self.cnt_items[0]);
        draw(screen, 50, 50 + 2 * lh, patch(wad, "WISCRT2"));
        Self::draw_percent(screen, wad, 270, 50 + 2 * lh, self.cnt_secret[0]);
        draw(screen, 16, 168, patch(wad, "WITIME"));
        Self::draw_time(screen, wad, 144, 168, self.cnt_time);
        if self.epsd < 3 {
            draw(screen, 176, 168, patch(wad, "WIPAR"));
            Self::draw_time(screen, wad, 304, 168, self.cnt_par);
        }
    }

    fn draw_netgame_stats(&self, screen: &mut [u8], wad: &Wad) {
        let star = patch(wad, "STFST01");
        let pwidth = patch_dims(patch(wad, "WIPCNT")).0;
        let statsx = 32 + patch_dims(star).0 / 2 + 32 * (self.dofrags == 0) as i32;
        let kills = patch(wad, "WIOSTK");
        let items = wad.lump_by_name("WIOBJ").unwrap_or_else(|| patch(wad, "WIOSTI"));
        let secret = patch(wad, "WIOSTS");
        draw(screen, statsx + 64 - patch_dims(kills).0, 50, kills);
        draw(screen, statsx + 128 - patch_dims(items).0, 50, items);
        draw(screen, statsx + 192 - patch_dims(secret).0, 50, secret);
        if self.dofrags != 0 {
            let frags = patch(wad, "WIFRGS");
            draw(screen, statsx + 256 - patch_dims(frags).0, 50, frags);
        }
        let mut y = 50 + patch_dims(kills).1;
        for i in 0..MAXPLAYERS {
            if !self.wb.plyr[i].in_game {
                continue;
            }
            let mut x = statsx;
            let p = patch(wad, &format!("STPB{}", i));
            let pw = patch_dims(p).0;
            draw(screen, x - pw, y, p);
            if i == self.wb.pnum {
                draw(screen, x - pw, y, star);
            }
            x += 64;
            Self::draw_percent(screen, wad, x - pwidth, y + 10, self.cnt_kills[i]);
            x += 64;
            Self::draw_percent(screen, wad, x - pwidth, y + 10, self.cnt_items[i]);
            x += 64;
            Self::draw_percent(screen, wad, x - pwidth, y + 10, self.cnt_secret[i]);
            x += 64;
            if self.dofrags != 0 {
                Self::draw_num(screen, wad, x, y + 10, self.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn draw_deathmatch_stats(&self, screen: &mut [u8], wad: &Wad) {
        let total = patch(wad, "WIMSTT");
        draw(screen, 269 - patch_dims(total).0 / 2, 45, total);
        draw(screen, 10, 100, patch(wad, "WIKILRS"));
        draw(screen, 5, 50, patch(wad, "WIVCTMS"));
        let star = patch(wad, "STFST01");
        let bstar = patch(wad, "STFDEAD0");
        let mut x = 82;
        let mut y = 68;
        for i in 0..MAXPLAYERS {
            if self.wb.plyr[i].in_game {
                let p = patch(wad, &format!("STPB{}", i));
                let hw = patch_dims(p).0 / 2;
                draw(screen, x - hw, 35, p);
                draw(screen, 42 - hw, y, p);
                if i == self.wb.pnum {
                    draw(screen, x - hw, 35, bstar);
                    draw(screen, 42 - hw, y, star);
                }
            }
            x += 40;
            y += 33;
        }
        let w = patch_dims(patch(wad, "WINUM0")).0;
        let mut y = 78;
        for i in 0..MAXPLAYERS {
            let mut x = 82;
            if self.wb.plyr[i].in_game {
                for j in 0..MAXPLAYERS {
                    if self.wb.plyr[j].in_game {
                        Self::draw_num(screen, wad, x + w, y, self.dm_frags[i][j], 2);
                    }
                    x += 40;
                }
                Self::draw_num(screen, wad, 269 + w, y, self.dm_totals[i], 2);
            }
            y += 33;
        }
    }
}

// ---------------------------------------------------------------- test

fn run_tics(im: &mut Intermission, players: &mut [Player; 4], ingame: &[bool; 4], host: &mut dyn UiHost, n: i32, fire_at: &[i32]) {
    for t in 0..n {
        for p in players.iter_mut() {
            p.cmd.buttons = if fire_at.contains(&t) { BT_ATTACK } else { 0 };
        }
        im.ticker(players, ingame, host);
    }
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    let game = t.game;
    let mut players: [Player; 4] = Default::default();
    let mut ingame = [true, false, false, false];
    let mut wb = WbStart {
        episode: 1,
        last: 3,
        next: 4,
        didsecret: false,
        maxkills: 50,
        maxitems: 20,
        maxsecret: 4,
        partime: 90 * 35,
        pnum: 0,
        ..Default::default()
    };
    wb.plyr[0] = WbPlayer { in_game: true, kills: 42, items: 17, secrets: 3, time: 125 * 35 + 12, frags: [0; 4] };
    if game.commercial() {
        wb.last = 7;
        wb.next = 8;
    }
    let mut im = Intermission::new();
    im.start(&wb, &game, &mut t.host);
    run_tics(&mut im, &mut players, &ingame, &mut t.host, 70, &[]);
    im.drawer(&mut t.video.screens[0], &t.wad);
    t.save("wi_stats_mid", 0);
    run_tics(&mut im, &mut players, &ingame, &mut t.host, 400, &[]);
    im.drawer(&mut t.video.screens[0], &t.wad);
    t.save("wi_stats_done", 0);
    run_tics(&mut im, &mut players, &ingame, &mut t.host, 5, &[1]);
    im.drawer(&mut t.video.screens[0], &t.wad);
    t.save("wi_map", 0);
    if !game.commercial() && game.mode != crate::info::GameMode::Shareware {
        for ep in 2..=3 {
            let mut w = wb;
            w.episode = ep;
            w.last = 9;
            w.next = if ep == 2 { 6 } else { 7 };
            w.didsecret = true;
            im.start(&w, &game, &mut t.host);
            run_tics(&mut im, &mut players, &ingame, &mut t.host, 30, &[2]);
            im.drawer(&mut t.video.screens[0], &t.wad);
            t.save(&format!("wi_e{}_stats", ep), 0);
            run_tics(&mut im, &mut players, &ingame, &mut t.host, 60, &[3]);
            im.drawer(&mut t.video.screens[0], &t.wad);
            t.save(&format!("wi_e{}_map", ep), 0);
        }
        // episode 2 secret map: animations 7 and 8
        let mut w = wb;
        w.episode = 2;
        w.last = 5;
        w.next = 9;
        im.start(&w, &game, &mut t.host);
        run_tics(&mut im, &mut players, &ingame, &mut t.host, 60, &[2, 30]);
        im.drawer(&mut t.video.screens[0], &t.wad);
        t.save("wi_e2_secret", 0);
    }
    // cooperative
    ingame = [true, true, true, false];
    let mut w = wb;
    w.netgame = true;
    w.pnum = 1;
    for i in 0..3 {
        w.plyr[i] = WbPlayer { in_game: true, kills: 10 + 7 * i as i32, items: 5 * i as i32, secrets: i as i32, time: 2000, frags: [0; 4] };
    }
    w.plyr[2].frags[0] = 2;
    im.start(&w, &game, &mut t.host);
    run_tics(&mut im, &mut players, &ingame, &mut t.host, 300, &[]);
    im.drawer(&mut t.video.screens[0], &t.wad);
    t.save("wi_coop", 0);
    // deathmatch
    w.deathmatch = true;
    w.plyr[0].frags = [0, 3, 5, 0];
    w.plyr[1].frags = [7, -1, 0, 0];
    w.plyr[2].frags = [12, 4, 0, 0];
    im.start(&w, &game, &mut t.host);
    run_tics(&mut im, &mut players, &ingame, &mut t.host, 60, &[]);
    im.drawer(&mut t.video.screens[0], &t.wad);
    t.save("wi_dm", 0);
}
