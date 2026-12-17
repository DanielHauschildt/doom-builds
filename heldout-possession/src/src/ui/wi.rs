//! §5 Intermission.
use super::MenuAction;
use crate::game::*;
use crate::ui::gfx::*;
use crate::video::Video;
use crate::wad::Wad;

/// One player's numbers for the intermission (ch01 §6.2 step 6).
#[derive(Clone, Copy, Debug, Default)]
pub struct WbPlayer {
    pub in_game: bool,
    pub kills: i32,
    pub items: i32,
    pub secrets: i32,
    /// level clock in tics
    pub time: i32,
    pub frags: [i32; MAXPLAYERS],
}

/// What the intermission is given (ch01 §6.2 step 6). Maps and episode count from 1.
#[derive(Clone, Debug, Default)]
pub struct IntermissionStart {
    pub episode: i32,
    pub last_map: i32,
    pub next_map: i32,
    /// the local player has visited the secret level
    pub didsecret: bool,
    pub maxkills: i32,
    pub maxitems: i32,
    pub maxsecret: i32,
    /// par time in tics (×35)
    pub partime: i32,
    /// local player's number
    pub pnum: usize,
    pub players: [WbPlayer; MAXPLAYERS],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum State {
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy)]
struct Anim {
    always: bool,
    period: i32,
    nanims: i32,
    x: i32,
    y: i32,
    data1: i32,
    nexttic: i32,
    ctr: i32,
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

fn anims_for(epsd: i32) -> Vec<Anim> {
    let a = |always, period, nanims, x, y, data1| Anim { always, period, nanims, x, y, data1, nexttic: 0, ctr: -1 };
    match epsd {
        0 => [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)].iter().map(|&(x, y)| a(true, 11, 3, x, y, 0)).collect(),
        1 => {
            let mut v: Vec<Anim> = (1..=7).map(|d| a(false, 11, 1, 128, 136, d)).collect();
            v.push(a(false, 11, 3, 192, 144, 8));
            v.push(a(false, 11, 1, 128, 136, 8));
            v
        }
        2 => [(104, 168, 11), (40, 136, 11), (160, 96, 11), (104, 80, 11), (120, 32, 11), (40, 0, 8)].iter().map(|&(x, y, p)| a(true, p, 3, x, y, 0)).collect(),
        _ => vec![],
    }
}

pub struct Intermission {
    pub wbs: IntermissionStart,
    epsd: i32,
    last: i32,
    next: i32,
    state: State,
    accelerate: bool,
    cnt: i32,
    bcnt: i32,
    me: usize,
    sp_state: i32,
    cnt_kills: [i32; 4],
    cnt_items: [i32; 4],
    cnt_secret: [i32; 4],
    cnt_frags: [i32; 4],
    cnt_time: i32,
    cnt_par: i32,
    cnt_pause: i32,
    /// persists between intermissions (§5.5)
    dofrags: i32,
    dm_frags: [[i32; 4]; 4],
    dm_totals: [i32; 4],
    pointeron: bool,
    anims: Vec<Anim>,
    commercial: bool,
    retail: bool,
    netgame: bool,
    deathmatch: bool,
}

impl Intermission {
    pub fn new() -> Self {
        Intermission {
            wbs: IntermissionStart::default(),
            epsd: 0,
            last: 0,
            next: 0,
            state: State::NoState,
            accelerate: false,
            cnt: 0,
            bcnt: 0,
            me: 0,
            sp_state: 0,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            cnt_frags: [0; 4],
            cnt_time: 0,
            cnt_par: 0,
            cnt_pause: 0,
            dofrags: 0,
            dm_frags: [[0; 4]; 4],
            dm_totals: [0; 4],
            pointeron: false,
            anims: vec![],
            commercial: false,
            retail: false,
            netgame: false,
            deathmatch: false,
        }
    }

    /// WI_Start.
    pub fn start(&mut self, w: &mut World, s: &IntermissionStart) {
        self.wbs = s.clone();
        self.commercial = w.opts.mode == GameMode::Commercial;
        self.retail = w.opts.mode == GameMode::Retail;
        self.netgame = w.opts.netgame;
        self.deathmatch = w.opts.deathmatch != 0;
        self.accelerate = false;
        self.cnt = 0;
        self.bcnt = 0;
        self.me = s.pnum;
        if self.wbs.maxkills == 0 {
            self.wbs.maxkills = 1;
        }
        if self.wbs.maxitems == 0 {
            self.wbs.maxitems = 1;
        }
        if self.wbs.maxsecret == 0 {
            self.wbs.maxsecret = 1;
        }
        self.epsd = if self.commercial { 0 } else { s.episode - 1 };
        if !self.retail && self.epsd > 2 {
            self.epsd -= 3;
        }
        self.last = s.last_map - 1;
        self.next = s.next_map - 1;
        self.anims = anims_for(self.epsd);
        self.state = State::StatCount;
        self.cnt_pause = 35;
        if self.deathmatch {
            self.sp_state = 1;
            for i in 0..4 {
                if self.wbs.players[i].in_game {
                    for j in 0..4 {
                        if self.wbs.players[j].in_game {
                            self.dm_frags[i][j] = 0;
                        }
                    }
                    self.dm_totals[i] = 0;
                }
            }
        } else if self.netgame {
            self.sp_state = 1;
            for i in 0..4 {
                if !self.wbs.players[i].in_game {
                    continue;
                }
                self.cnt_kills[i] = 0;
                self.cnt_items[i] = 0;
                self.cnt_secret[i] = 0;
                self.cnt_frags[i] = 0;
                self.dofrags += self.frag_sum(i);
            }
            self.dofrags = (self.dofrags != 0) as i32;
        } else {
            self.sp_state = 1;
            self.cnt_kills[0] = -1;
            self.cnt_items[0] = -1;
            self.cnt_secret[0] = -1;
            self.cnt_time = -1;
            self.cnt_par = -1;
        }
        self.init_anims(w);
    }

    fn frag_sum(&self, p: usize) -> i32 {
        let mut f = 0;
        for i in 0..4 {
            if self.wbs.players[i].in_game && i != p {
                f += self.wbs.players[p].frags[i];
            }
        }
        f - self.wbs.players[p].frags[p]
    }

    fn init_anims(&mut self, w: &mut World) {
        if self.commercial || self.epsd > 2 {
            return;
        }
        for a in self.anims.iter_mut() {
            a.ctr = -1;
            if a.always {
                a.nexttic = self.bcnt + 1 + w.rng.m_random() % a.period;
            } else {
                a.nexttic = self.bcnt + 1;
            }
        }
    }

    fn update_anims(&mut self) {
        if self.commercial || self.epsd > 2 {
            return;
        }
        for (i, a) in self.anims.iter_mut().enumerate() {
            if self.bcnt == a.nexttic {
                if a.always {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = self.bcnt + a.period;
                } else if !(self.state == State::StatCount && i == 7) && self.next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = self.bcnt + a.period;
                }
            }
        }
    }

    fn init_show_next_loc(&mut self, w: &mut World) {
        self.state = State::ShowNextLoc;
        self.accelerate = false;
        self.cnt = 140;
        self.init_anims(w);
    }
    fn init_no_state(&mut self) {
        self.state = State::NoState;
        self.accelerate = false;
        self.cnt = 10;
    }
    fn after_stats(&mut self, w: &mut World) {
        if self.commercial {
            self.init_no_state();
        } else {
            self.init_show_next_loc(w);
        }
    }

    /// WI_Ticker. Returns true when the intermission is over (G_WorldDone).
    pub fn ticker(&mut self, w: &mut World, out: &mut Vec<MenuAction>) -> bool {
        self.bcnt += 1;
        if self.bcnt == 1 {
            out.push(MenuAction::ChangeMusic { name: if self.commercial { "dm2int" } else { "inter" }.into(), looping: true });
        }
        for i in 0..MAXPLAYERS {
            if !w.playeringame[i] {
                continue;
            }
            let p = &mut w.players[i];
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
        let snd = |w: &mut World, n: &str| {
            let s = w.info.sfx_num(n);
            w.start_sound(None, s)
        };
        match self.state {
            State::StatCount => {
                self.update_anims();
                if self.deathmatch {
                    self.update_dm(w, &snd);
                } else if self.netgame {
                    self.update_net(w, &snd);
                } else {
                    self.update_sp(w, &snd);
                }
            }
            State::ShowNextLoc => {
                self.update_anims();
                self.cnt -= 1;
                if self.cnt == 0 || self.accelerate {
                    self.init_no_state();
                } else {
                    self.pointeron = (self.cnt & 31) < 20;
                }
            }
            State::NoState => {
                self.update_anims();
                self.cnt -= 1;
                if self.cnt == 0 {
                    return true;
                }
            }
        }
        false
    }

    fn pct(&self, v: i32, max: i32) -> i32 {
        (v * 100) / max
    }

    fn update_sp(&mut self, w: &mut World, snd: &dyn Fn(&mut World, &str)) {
        let p = self.wbs.players[self.me];
        let gk = self.pct(p.kills, self.wbs.maxkills);
        let gi = self.pct(p.items, self.wbs.maxitems);
        let gs = self.pct(p.secrets, self.wbs.maxsecret);
        let gt = p.time / 35;
        let gp = self.wbs.partime / 35;
        if self.accelerate && self.sp_state != 10 {
            self.accelerate = false;
            self.cnt_kills[0] = gk;
            self.cnt_items[0] = gi;
            self.cnt_secret[0] = gs;
            self.cnt_time = gt;
            if self.epsd < 3 {
                self.cnt_par = gp;
            }
            snd(w, "barexp");
            self.sp_state = 10;
        }
        let tick = self.bcnt & 3 == 0;
        match self.sp_state {
            2 | 4 | 6 => {
                let (c, g) = match self.sp_state {
                    2 => (&mut self.cnt_kills[0], gk),
                    4 => (&mut self.cnt_items[0], gi),
                    _ => (&mut self.cnt_secret[0], gs),
                };
                *c += 2;
                if tick {
                    snd(w, "pistol");
                }
                if *c >= g {
                    *c = g;
                    snd(w, "barexp");
                    self.sp_state += 1;
                }
            }
            8 => {
                if tick {
                    snd(w, "pistol");
                }
                self.cnt_time += 3;
                if self.cnt_time >= gt {
                    self.cnt_time = gt;
                }
                self.cnt_par += 3;
                if self.cnt_par >= gp {
                    self.cnt_par = gp;
                    if self.cnt_time >= gt {
                        snd(w, "barexp");
                        self.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.accelerate {
                    snd(w, "sgcock");
                    self.after_stats(w);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.sp_state += 1;
                    self.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn update_net(&mut self, w: &mut World, snd: &dyn Fn(&mut World, &str)) {
        let ing: Vec<usize> = (0..4).filter(|&i| self.wbs.players[i].in_game).collect();
        if self.accelerate && self.sp_state != 10 {
            self.accelerate = false;
            for &i in &ing {
                let p = self.wbs.players[i];
                self.cnt_kills[i] = self.pct(p.kills, self.wbs.maxkills);
                self.cnt_items[i] = self.pct(p.items, self.wbs.maxitems);
                self.cnt_secret[i] = self.pct(p.secrets, self.wbs.maxsecret);
                if self.dofrags != 0 {
                    self.cnt_frags[i] = self.frag_sum(i);
                }
            }
            snd(w, "barexp");
            self.sp_state = 10;
        }
        let tick = self.bcnt & 3 == 0;
        match self.sp_state {
            2 | 4 | 6 => {
                if tick {
                    snd(w, "pistol");
                }
                let mut still = false;
                for &i in &ing {
                    let p = self.wbs.players[i];
                    let (c, g) = match self.sp_state {
                        2 => (&mut self.cnt_kills[i], (p.kills * 100) / self.wbs.maxkills),
                        4 => (&mut self.cnt_items[i], (p.items * 100) / self.wbs.maxitems),
                        _ => (&mut self.cnt_secret[i], (p.secrets * 100) / self.wbs.maxsecret),
                    };
                    *c += 2;
                    if *c >= g {
                        *c = g;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    snd(w, "barexp");
                    self.sp_state += if self.sp_state == 6 { 1 + 2 * (self.dofrags == 0) as i32 } else { 1 };
                }
            }
            8 => {
                if tick {
                    snd(w, "pistol");
                }
                let mut still = false;
                for &i in &ing {
                    self.cnt_frags[i] += 1;
                    let f = self.frag_sum(i);
                    if self.cnt_frags[i] >= f {
                        self.cnt_frags[i] = f;
                    } else {
                        still = true;
                    }
                }
                if !still {
                    snd(w, "pldeth");
                    self.sp_state += 1;
                }
            }
            10 => {
                if self.accelerate {
                    snd(w, "sgcock");
                    self.after_stats(w);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.sp_state += 1;
                    self.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    fn update_dm(&mut self, w: &mut World, snd: &dyn Fn(&mut World, &str)) {
        let ing: Vec<usize> = (0..4).filter(|&i| self.wbs.players[i].in_game).collect();
        if self.accelerate && self.sp_state != 4 {
            self.accelerate = false;
            for &i in &ing {
                for &j in &ing {
                    self.dm_frags[i][j] = self.wbs.players[i].frags[j];
                }
                self.dm_totals[i] = self.frag_sum(i);
            }
            snd(w, "barexp");
            self.sp_state = 4;
        }
        match self.sp_state {
            2 => {
                if self.bcnt & 3 == 0 {
                    snd(w, "pistol");
                }
                let mut still = false;
                for &i in &ing {
                    for &j in &ing {
                        let g = self.wbs.players[i].frags[j];
                        let f = &mut self.dm_frags[i][j];
                        if *f != g {
                            if g < 0 {
                                *f -= 1;
                            } else {
                                *f += 1;
                            }
                            *f = (*f).clamp(-99, 99);
                            still = true;
                        }
                    }
                    self.dm_totals[i] = self.frag_sum(i).clamp(-99, 99);
                }
                if !still {
                    snd(w, "barexp");
                    self.sp_state += 1;
                }
            }
            4 => {
                if self.accelerate {
                    snd(w, "slop");
                    self.after_stats(w);
                }
            }
            s if s & 1 != 0 => {
                self.cnt_pause -= 1;
                if self.cnt_pause == 0 {
                    self.sp_state += 1;
                    self.cnt_pause = 35;
                }
            }
            _ => {}
        }
    }

    // ---------------- drawing ----------------

    fn lname(&self, m: i32) -> String {
        if self.commercial {
            format!("CWILV{:02}", m)
        } else {
            format!("WILV{}{}", self.epsd, m)
        }
    }

    fn draw_num(v: &mut Video, wad: &Wad, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = width(pic(wad, "WINUM0"));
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
        let mut n = n.wrapping_abs();
        if n == 1994 {
            return 0;
        }
        let mut x = x;
        while digits > 0 {
            digits -= 1;
            x -= fw;
            draw_name(v, wad, x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg {
            if let Some(p) = pic_opt(wad, "WIMINUS") {
                x -= 8;
                draw(v, x, y, p);
            }
        }
        x
    }
    fn draw_percent(v: &mut Video, wad: &Wad, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        draw_name(v, wad, x, y, "WIPCNT");
        Self::draw_num(v, wad, x, y, p, -1);
    }
    fn draw_time(v: &mut Video, wad: &Wad, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let colon = pic(wad, "WICOLON");
            let mut div = 1;
            let mut x = x;
            loop {
                let n = (t / div) % 60;
                x = Self::draw_num(v, wad, x, y, n, 2) - width(colon);
                div *= 60;
                if div == 60 || t / div != 0 {
                    draw(v, x, y, colon);
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let s = pic(wad, "WISUCKS");
            draw(v, x - width(s), y, s);
        }
    }

    fn centered(v: &mut Video, wad: &Wad, y: i32, name: &str) -> i32 {
        let p = pic(wad, name);
        draw(v, (320 - width(p)) / 2, y, p);
        height(p)
    }

    fn draw_lf(&self, v: &mut Video, wad: &Wad) {
        let y = 2;
        if !self.commercial || self.last < 32 {
            let h = Self::centered(v, wad, y, &self.lname(self.last));
            Self::centered(v, wad, y + (5 * h) / 4, "WIF");
        } else if self.last == 32 {
            Self::centered(v, wad, y, "WIF");
        } else {
            crate::wad::fatal("WI_drawLF: map too high");
        }
    }
    fn draw_el(&self, v: &mut Video, wad: &Wad) {
        let y = 2;
        Self::centered(v, wad, y, "WIENTER");
        let p = pic(wad, &self.lname(self.next));
        draw(v, (320 - width(p)) / 2, y + (5 * height(p)) / 4, p);
    }

    fn background(&self, v: &mut Video, wad: &Wad) {
        let name = if self.commercial || self.epsd > 2 { "INTERPIC".to_string() } else { format!("WIMAP{}", self.epsd) };
        draw_name(v, wad, 0, 0, &name);
        if self.commercial || self.epsd > 2 {
            return;
        }
        for (j, a) in self.anims.iter().enumerate() {
            if a.ctr >= 0 {
                let (jj, c) = if self.epsd == 1 && j == 8 { (4, a.ctr) } else { (j, a.ctr) };
                draw_name(v, wad, a.x, a.y, &format!("WIA{}{:02}{:02}", self.epsd, jj, c));
            }
        }
    }

    fn on_lnode(&self, v: &mut Video, wad: &Wad, n: i32, names: &[&str]) {
        let (x, y) = LNODES[self.epsd as usize][n as usize];
        for nm in names {
            let p = pic(wad, nm);
            let h = crate::video::patch_header(p);
            let (l, t) = (x - h.leftoffset, y - h.topoffset);
            if l >= 0 && l + h.width < 320 && t >= 0 && t + h.height < 200 {
                draw(v, x, y, p);
                return;
            }
        }
    }

    fn draw_show_next_loc(&self, v: &mut Video, wad: &Wad) {
        self.background(v, wad);
        if !self.commercial {
            if self.epsd > 2 {
                self.draw_el(v, wad);
                return;
            }
            let last = if self.last == 8 { self.next - 1 } else { self.last };
            for i in 0..=last {
                self.on_lnode(v, wad, i, &["WISPLAT"]);
            }
            if self.wbs.didsecret {
                self.on_lnode(v, wad, 8, &["WISPLAT"]);
            }
            if self.pointeron {
                self.on_lnode(v, wad, self.next, &["WIURH0", "WIURH1"]);
            }
        }
        if !self.commercial || self.next != 30 {
            self.draw_el(v, wad);
        }
    }

    /// WI_Drawer.
    pub fn drawer(&mut self, v: &mut Video, wad: &Wad) {
        match self.state {
            State::StatCount => {
                if self.deathmatch {
                    self.draw_dm(v, wad)
                } else if self.netgame {
                    self.draw_net(v, wad)
                } else {
                    self.draw_sp(v, wad)
                }
            }
            State::ShowNextLoc => self.draw_show_next_loc(v, wad),
            State::NoState => {
                self.pointeron = true;
                self.draw_show_next_loc(v, wad)
            }
        }
    }

    fn draw_sp(&self, v: &mut Video, wad: &Wad) {
        let lh = (3 * height(pic(wad, "WINUM0"))) / 2;
        self.background(v, wad);
        self.draw_lf(v, wad);
        draw_name(v, wad, 50, 50, "WIOSTK");
        Self::draw_percent(v, wad, 270, 50, self.cnt_kills[0]);
        draw_name(v, wad, 50, 50 + lh, "WIOSTI");
        Self::draw_percent(v, wad, 270, 50 + lh, self.cnt_items[0]);
        draw_name(v, wad, 50, 50 + 2 * lh, "WISCRT2");
        Self::draw_percent(v, wad, 270, 50 + 2 * lh, self.cnt_secret[0]);
        draw_name(v, wad, 16, 168, "WITIME");
        Self::draw_time(v, wad, 144, 168, self.cnt_time);
        if self.epsd < 3 {
            draw_name(v, wad, 176, 168, "WIPAR");
            Self::draw_time(v, wad, 304, 168, self.cnt_par);
        }
    }

    fn draw_net(&self, v: &mut Video, wad: &Wad) {
        let star = pic(wad, "STFST01");
        let statsx = 32 + width(star) / 2 + if self.dofrags == 0 { 32 } else { 0 };
        let pw = width(pic(wad, "WIPCNT"));
        self.background(v, wad);
        self.draw_lf(v, wad);
        let kills = pic(wad, "WIOSTK");
        let items = pic_opt(wad, "WIOBJ").unwrap_or_else(|| pic(wad, "WIOSTI"));
        let secret = pic(wad, "WIOSTS");
        draw(v, statsx + 64 - width(kills), 50, kills);
        draw(v, statsx + 128 - width(items), 50, items);
        draw(v, statsx + 192 - width(secret), 50, secret);
        if self.dofrags != 0 {
            let f = pic(wad, "WIFRGS");
            draw(v, statsx + 256 - width(f), 50, f);
        }
        let mut y = 50 + height(kills);
        for i in 0..4 {
            if !self.wbs.players[i].in_game {
                continue;
            }
            let p = pic(wad, &format!("STPB{i}"));
            let x = statsx;
            draw(v, x - width(p), y, p);
            if i == self.me {
                draw(v, x - width(p), y, star);
            }
            Self::draw_percent(v, wad, x + 64 - pw, y + 10, self.cnt_kills[i]);
            Self::draw_percent(v, wad, x + 128 - pw, y + 10, self.cnt_items[i]);
            Self::draw_percent(v, wad, x + 192 - pw, y + 10, self.cnt_secret[i]);
            if self.dofrags != 0 {
                Self::draw_num(v, wad, x + 256, y + 10, self.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn draw_dm(&self, v: &mut Video, wad: &Wad) {
        self.background(v, wad);
        self.draw_lf(v, wad);
        let total = pic(wad, "WIMSTT");
        draw(v, 269 - width(total) / 2, 45, total);
        draw_name(v, wad, 10, 100, "WIKILRS");
        draw_name(v, wad, 5, 50, "WIVCTMS");
        let mut x = 82;
        let mut y = 68;
        for i in 0..4 {
            if self.wbs.players[i].in_game {
                let bp = pic(wad, &format!("STPB{i}"));
                draw(v, x - width(bp) / 2, 35, bp);
                draw(v, 42 - width(bp) / 2, y, bp);
                if i == self.me {
                    draw_name(v, wad, x - width(bp) / 2, 35, "STFDEAD0");
                    draw_name(v, wad, 42 - width(bp) / 2, y, "STFST01");
                }
            }
            x += 40;
            y += 33;
        }
        let w0 = width(pic(wad, "WINUM0"));
        let mut y = 78;
        for i in 0..4 {
            let mut x = 82;
            if self.wbs.players[i].in_game {
                for j in 0..4 {
                    if self.wbs.players[j].in_game {
                        Self::draw_num(v, wad, x + w0, y, self.dm_frags[i][j], 2);
                    }
                    x += 40;
                }
                Self::draw_num(v, wad, 269 + w0, y, self.dm_totals[i], 2);
            }
            y += 33;
        }
    }
}
