// Intermission (chapter 10 §5): state and the per-tic logic.
use crate::defs::*;
use crate::game::*;
use crate::tables::*;

pub const WI_STATCOUNT: i32 = 0;
pub const WI_SHOWNEXTLOC: i32 = 1;
pub const WI_NOSTATE: i32 = 2;

pub const ANIM_ALWAYS: i32 = 0;
pub const ANIM_LEVEL: i32 = 2;

#[derive(Clone, Copy)]
pub struct WiAnim {
    pub type_: i32,
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    pub data1: i32,
    pub ctr: i32,
    pub nexttic: i32,
}

pub fn wi_anims(epsd: i32) -> Vec<WiAnim> {
    let mk = |t: i32, p: i32, n: i32, x: i32, y: i32, d: i32| WiAnim { type_: t, period: p, nanims: n, x, y, data1: d, ctr: -1, nexttic: 0 };
    let mut v = Vec::new();
    match epsd {
        0 => {
            let pos = [(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)];
            for p in pos.iter() {
                v.push(mk(ANIM_ALWAYS, 11, 3, p.0, p.1, 0));
            }
        }
        1 => {
            for i in 0..7 {
                v.push(mk(ANIM_LEVEL, 11, 1, 128, 136, i + 1));
            }
            v.push(mk(ANIM_LEVEL, 11, 3, 192, 144, 8));
            v.push(mk(ANIM_LEVEL, 11, 1, 128, 136, 8));
        }
        2 => {
            let pos = [(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)];
            for (i, p) in pos.iter().enumerate() {
                v.push(mk(ANIM_ALWAYS, if i == 5 { 8 } else { 11 }, 3, p.0, p.1, 0));
            }
        }
        _ => {}
    }
    v
}

pub struct WiState {
    pub state: i32,
    pub acceleratestage: bool,
    pub bcnt: i32,
    pub cnt: i32,
    pub cnt_pause: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_kills: [i32; 4],
    pub cnt_items: [i32; 4],
    pub cnt_secret: [i32; 4],
    pub cnt_frags: [i32; 4],
    pub cnt_time: i32,
    pub cnt_par: i32,
    pub dm_frags: [[i32; 4]; 4],
    pub dm_totals: [i32; 4],
    pub dofrags: i32,
    pub snl_pointeron: bool,
    pub anims: Vec<WiAnim>,
}

impl WiState {
    pub fn new() -> WiState {
        WiState {
            state: WI_STATCOUNT,
            acceleratestage: false,
            bcnt: 0,
            cnt: 0,
            cnt_pause: 0,
            sp_state: 0,
            ng_state: 0,
            dm_state: 0,
            cnt_kills: [0; 4],
            cnt_items: [0; 4],
            cnt_secret: [0; 4],
            cnt_frags: [0; 4],
            cnt_time: 0,
            cnt_par: 0,
            dm_frags: [[0; 4]; 4],
            dm_totals: [0; 4],
            dofrags: 0,
            snl_pointeron: false,
            anims: Vec::new(),
        }
    }
}

impl Game {
    pub fn wi_start(&mut self) {
        self.wi.acceleratestage = false;
        self.wi.cnt = 0;
        self.wi.bcnt = 0;
        if self.wminfo.maxkills == 0 {
            self.wminfo.maxkills = 1;
        }
        if self.wminfo.maxitems == 0 {
            self.wminfo.maxitems = 1;
        }
        if self.wminfo.maxsecret == 0 {
            self.wminfo.maxsecret = 1;
        }
        if self.gameversion < EXE_ULTIMATE && self.wminfo.epsd > 2 {
            self.wminfo.epsd -= 3;
        }
        self.wi_load_data();
        if self.deathmatch != 0 {
            self.wi_init_dm();
        } else if self.netgame {
            self.wi_init_ng();
        } else {
            self.wi_init_sp();
        }
    }

    fn wi_init_animated_back(&mut self) {
        if self.gamemode == COMMERCIAL || self.wminfo.epsd > 2 {
            self.wi.anims = Vec::new();
            return;
        }
        let mut a = wi_anims(self.wminfo.epsd);
        for an in a.iter_mut() {
            an.ctr = -1;
            if an.type_ == ANIM_ALWAYS {
                an.nexttic = self.wi.bcnt + 1 + (self.rng.m() % an.period);
            } else {
                an.nexttic = self.wi.bcnt + 1;
            }
        }
        self.wi.anims = a;
    }

    fn wi_update_animated_back(&mut self) {
        if self.gamemode == COMMERCIAL || self.wminfo.epsd > 2 {
            return;
        }
        let bcnt = self.wi.bcnt;
        let statcount = self.wi.state == WI_STATCOUNT;
        let next = self.wminfo.next;
        for (i, a) in self.wi.anims.iter_mut().enumerate() {
            if bcnt == a.nexttic {
                if a.type_ == ANIM_ALWAYS {
                    a.ctr += 1;
                    if a.ctr >= a.nanims {
                        a.ctr = 0;
                    }
                    a.nexttic = bcnt + a.period;
                } else if !(statcount && i == 7) && next == a.data1 {
                    a.ctr += 1;
                    if a.ctr == a.nanims {
                        a.ctr -= 1;
                    }
                    a.nexttic = bcnt + a.period;
                }
            }
        }
    }

    fn wi_init_sp(&mut self) {
        self.wi.state = WI_STATCOUNT;
        self.wi.acceleratestage = false;
        self.wi.sp_state = 1;
        self.wi.cnt_kills[0] = -1;
        self.wi.cnt_items[0] = -1;
        self.wi.cnt_secret[0] = -1;
        self.wi.cnt_time = -1;
        self.wi.cnt_par = -1;
        self.wi.cnt_pause = TICRATE;
        self.wi_init_animated_back();
    }

    fn frag_sum(&self, p: usize) -> i32 {
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if self.wminfo.plyr[i].in_ && i != p {
                f += self.wminfo.plyr[p].frags[i];
            }
        }
        f - self.wminfo.plyr[p].frags[p]
    }

    fn wi_init_ng(&mut self) {
        self.wi.state = WI_STATCOUNT;
        self.wi.acceleratestage = false;
        self.wi.ng_state = 1;
        self.wi.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if !self.wminfo.plyr[i].in_ {
                continue;
            }
            self.wi.cnt_kills[i] = 0;
            self.wi.cnt_items[i] = 0;
            self.wi.cnt_secret[i] = 0;
            self.wi.cnt_frags[i] = 0;
            self.wi.dofrags += self.frag_sum(i);
        }
        self.wi.dofrags = if self.wi.dofrags != 0 { 1 } else { 0 };
        self.wi_init_animated_back();
    }

    fn wi_init_dm(&mut self) {
        self.wi.state = WI_STATCOUNT;
        self.wi.acceleratestage = false;
        self.wi.dm_state = 1;
        self.wi.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if self.wminfo.plyr[i].in_ {
                for j in 0..MAXPLAYERS {
                    if self.wminfo.plyr[j].in_ {
                        self.wi.dm_frags[i][j] = 0;
                    }
                }
                self.wi.dm_totals[i] = 0;
            }
        }
        self.wi_init_animated_back();
    }

    fn wi_init_show_next_loc(&mut self) {
        self.wi.state = WI_SHOWNEXTLOC;
        self.wi.acceleratestage = false;
        self.wi.cnt = 4 * TICRATE;
        self.wi_init_animated_back();
    }

    fn wi_init_no_state(&mut self) {
        self.wi.state = WI_NOSTATE;
        self.wi.acceleratestage = false;
        self.wi.cnt = 10;
    }

    fn wi_after_stats(&mut self) {
        if self.gamemode == COMMERCIAL {
            self.wi_init_no_state();
        } else {
            self.wi_init_show_next_loc();
        }
    }

    pub fn wi_ticker(&mut self) {
        self.wi.bcnt += 1;
        if self.wi.bcnt == 1 {
            if self.gamemode == COMMERCIAL {
                self.start_music(MUS_DM2INT, true);
            } else {
                self.start_music(MUS_INTER, true);
            }
        }
        // check for acceleration
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let b = self.players[i].cmd.buttons;
                if b & BT_ATTACK != 0 {
                    if !self.players[i].attackdown {
                        self.wi.acceleratestage = true;
                    }
                    self.players[i].attackdown = true;
                } else {
                    self.players[i].attackdown = false;
                }
                if b & BT_USE != 0 {
                    if !self.players[i].usedown {
                        self.wi.acceleratestage = true;
                    }
                    self.players[i].usedown = true;
                } else {
                    self.players[i].usedown = false;
                }
            }
        }
        match self.wi.state {
            WI_STATCOUNT => {
                if self.deathmatch != 0 {
                    self.wi_update_dm();
                } else if self.netgame {
                    self.wi_update_ng();
                } else {
                    self.wi_update_sp();
                }
            }
            WI_SHOWNEXTLOC => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 || self.wi.acceleratestage {
                    self.wi_init_no_state();
                } else {
                    self.wi.snl_pointeron = (self.wi.cnt & 31) < 20;
                }
            }
            _ => {
                self.wi_update_animated_back();
                self.wi.cnt -= 1;
                if self.wi.cnt == 0 {
                    self.world_done();
                }
            }
        }
    }

    fn wi_snd(&mut self, s: i32) {
        self.start_sound_mobj(-1, s);
    }

    fn wi_update_sp(&mut self) {
        self.wi_update_animated_back();
        let me = self.wminfo.pnum;
        let pl = self.wminfo.plyr[me];
        let kills = pl.skills * 100 / self.wminfo.maxkills;
        let items = pl.sitems * 100 / self.wminfo.maxitems;
        let secret = pl.ssecret * 100 / self.wminfo.maxsecret;
        let time = pl.stime / TICRATE;
        let par = self.wminfo.partime / TICRATE;
        if self.wi.acceleratestage && self.wi.sp_state != 10 {
            self.wi.acceleratestage = false;
            self.wi.cnt_kills[0] = kills;
            self.wi.cnt_items[0] = items;
            self.wi.cnt_secret[0] = secret;
            self.wi.cnt_time = time;
            self.wi.cnt_par = par;
            self.wi_snd(SFX_BAREXP);
            self.wi.sp_state = 10;
        }
        let bcnt = self.wi.bcnt;
        match self.wi.sp_state {
            2 | 4 | 6 => {
                let (cnt, goal) = match self.wi.sp_state {
                    2 => (&mut self.wi.cnt_kills[0], kills),
                    4 => (&mut self.wi.cnt_items[0], items),
                    _ => (&mut self.wi.cnt_secret[0], secret),
                };
                *cnt += 2;
                let done = *cnt >= goal;
                if done {
                    *cnt = goal;
                }
                if bcnt & 3 == 0 {
                    self.wi_snd(SFX_PISTOL);
                }
                if done {
                    self.wi_snd(SFX_BAREXP);
                    self.wi.sp_state += 1;
                }
            }
            8 => {
                if bcnt & 3 == 0 {
                    self.wi_snd(SFX_PISTOL);
                }
                self.wi.cnt_time += 3;
                if self.wi.cnt_time >= time {
                    self.wi.cnt_time = time;
                }
                self.wi.cnt_par += 3;
                if self.wi.cnt_par >= par {
                    self.wi.cnt_par = par;
                    if self.wi.cnt_time >= time {
                        self.wi_snd(SFX_BAREXP);
                        self.wi.sp_state += 1;
                    }
                }
            }
            10 => {
                if self.wi.acceleratestage {
                    self.wi_snd(SFX_SGCOCK);
                    self.wi_after_stats();
                }
            }
            _ => {
                if self.wi.sp_state & 1 != 0 {
                    self.wi.cnt_pause -= 1;
                    if self.wi.cnt_pause == 0 {
                        self.wi.sp_state += 1;
                        self.wi.cnt_pause = TICRATE;
                    }
                }
            }
        }
    }

    fn wi_update_ng(&mut self) {
        self.wi_update_animated_back();
        let mut goals = [[0i32; 4]; 4];
        for i in 0..MAXPLAYERS {
            let pl = self.wminfo.plyr[i];
            goals[0][i] = pl.skills * 100 / self.wminfo.maxkills;
            goals[1][i] = pl.sitems * 100 / self.wminfo.maxitems;
            goals[2][i] = pl.ssecret * 100 / self.wminfo.maxsecret;
            goals[3][i] = self.frag_sum(i);
        }
        if self.wi.acceleratestage && self.wi.ng_state != 10 {
            self.wi.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if !self.wminfo.plyr[i].in_ {
                    continue;
                }
                self.wi.cnt_kills[i] = goals[0][i];
                self.wi.cnt_items[i] = goals[1][i];
                self.wi.cnt_secret[i] = goals[2][i];
                if self.wi.dofrags != 0 {
                    self.wi.cnt_frags[i] = goals[3][i];
                }
            }
            self.wi_snd(SFX_BAREXP);
            self.wi.ng_state = 10;
        }
        let bcnt = self.wi.bcnt;
        let st = self.wi.ng_state;
        if st == 2 || st == 4 || st == 6 || st == 8 {
            if bcnt & 3 == 0 {
                self.wi_snd(SFX_PISTOL);
            }
            let mut stillticking = false;
            for i in 0..MAXPLAYERS {
                if !self.wminfo.plyr[i].in_ {
                    continue;
                }
                let (cnt, goal, step) = match st {
                    2 => (&mut self.wi.cnt_kills[i], goals[0][i], 2),
                    4 => (&mut self.wi.cnt_items[i], goals[1][i], 2),
                    6 => (&mut self.wi.cnt_secret[i], goals[2][i], 2),
                    _ => (&mut self.wi.cnt_frags[i], goals[3][i], 1),
                };
                *cnt += step;
                if *cnt >= goal {
                    *cnt = goal;
                } else {
                    stillticking = true;
                }
            }
            if !stillticking {
                if st == 8 {
                    self.wi_snd(SFX_PLDETH);
                    self.wi.ng_state += 1;
                } else {
                    self.wi_snd(SFX_BAREXP);
                    if st == 6 {
                        self.wi.ng_state += 1 + 2 * (if self.wi.dofrags == 0 { 1 } else { 0 });
                    } else {
                        self.wi.ng_state += 1;
                    }
                }
            }
        } else if st == 10 {
            if self.wi.acceleratestage {
                self.wi_snd(SFX_SGCOCK);
                self.wi_after_stats();
            }
        } else if st & 1 != 0 {
            self.wi.cnt_pause -= 1;
            if self.wi.cnt_pause == 0 {
                self.wi.ng_state += 1;
                self.wi.cnt_pause = TICRATE;
            }
        }
    }

    fn wi_update_dm(&mut self) {
        self.wi_update_animated_back();
        if self.wi.acceleratestage && self.wi.dm_state != 4 {
            self.wi.acceleratestage = false;
            for i in 0..MAXPLAYERS {
                if self.wminfo.plyr[i].in_ {
                    for j in 0..MAXPLAYERS {
                        if self.wminfo.plyr[j].in_ {
                            self.wi.dm_frags[i][j] = self.wminfo.plyr[i].frags[j];
                        }
                    }
                    self.wi.dm_totals[i] = self.frag_sum(i);
                }
            }
            self.wi_snd(SFX_BAREXP);
            self.wi.dm_state = 4;
        }
        let st = self.wi.dm_state;
        if st == 2 {
            if self.wi.bcnt & 3 == 0 {
                self.wi_snd(SFX_PISTOL);
            }
            let mut stillticking = false;
            for i in 0..MAXPLAYERS {
                if !self.wminfo.plyr[i].in_ {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if self.wminfo.plyr[j].in_ && self.wi.dm_frags[i][j] != self.wminfo.plyr[i].frags[j] {
                        if self.wminfo.plyr[i].frags[j] < 0 {
                            self.wi.dm_frags[i][j] -= 1;
                        } else {
                            self.wi.dm_frags[i][j] += 1;
                        }
                        if self.wi.dm_frags[i][j] > 99 {
                            self.wi.dm_frags[i][j] = 99;
                        }
                        if self.wi.dm_frags[i][j] < -99 {
                            self.wi.dm_frags[i][j] = -99;
                        }
                        stillticking = true;
                    }
                }
                let mut t = self.frag_sum(i);
                if t > 99 {
                    t = 99;
                }
                if t < -99 {
                    t = -99;
                }
                self.wi.dm_totals[i] = t;
            }
            if !stillticking {
                self.wi_snd(SFX_BAREXP);
                self.wi.dm_state += 1;
            }
        } else if st == 4 {
            if self.wi.acceleratestage {
                self.wi_snd(SFX_SLOP);
                self.wi_after_stats();
            }
        } else if st & 1 != 0 {
            self.wi.cnt_pause -= 1;
            if self.wi.cnt_pause == 0 {
                self.wi.dm_state += 1;
                self.wi.cnt_pause = TICRATE;
            }
        }
    }
}

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

impl Game {
    pub fn wi_load_data(&mut self) {}

    fn wi_lname(&self, map: i32) -> String {
        if self.gamemode == COMMERCIAL {
            format!("CWILV{:02}", map)
        } else {
            format!("WILV{}{}", self.wminfo.epsd, map)
        }
    }

    fn wi_patch_wh(&self, name: &str) -> (i32, i32) {
        let (w, h, _, _) = self.patch_size(name);
        (w, h)
    }

    fn wi_slam_background(&mut self) {
        let bg = if self.gamemode == COMMERCIAL || self.wminfo.epsd > 2 {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", self.wminfo.epsd)
        };
        self.draw_patch_name(0, 0, &bg);
    }

    fn wi_draw_animated_back(&mut self) {
        if self.gamemode == COMMERCIAL || self.wminfo.epsd > 2 {
            return;
        }
        let anims = self.wi.anims.clone();
        for (j, a) in anims.iter().enumerate() {
            if a.ctr >= 0 {
                let (jj, ctr) = if self.wminfo.epsd == 1 && j == 8 { (4, a.ctr) } else { (j, a.ctr) };
                let name = format!("WIA{}{:02}{:02}", self.wminfo.epsd, jj, ctr);
                self.draw_patch_name(a.x, a.y, &name);
            }
        }
    }

    fn wi_draw_num(&mut self, x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let (fontwidth, _) = self.wi_patch_wh("WINUM0");
        let mut digits = digits;
        let mut n = n;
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
        if neg {
            n = -n;
        }
        if n == 1994 {
            return 0;
        }
        let mut x = x;
        while digits > 0 {
            digits -= 1;
            x -= fontwidth;
            let name = format!("WINUM{}", n % 10);
            self.draw_patch_name(x, y, &name);
            n /= 10;
        }
        if neg && self.wad.check_num_for_name("WIMINUS") >= 0 {
            x -= 8;
            self.draw_patch_name(x, y, "WIMINUS");
        }
        x
    }

    fn wi_draw_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        self.draw_patch_name(x, y, "WIPCNT");
        self.wi_draw_num(x, y, p, -1);
    }

    fn wi_draw_time(&mut self, x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        let mut x = x;
        if t <= 61 * 59 {
            let (cw, _) = self.wi_patch_wh("WICOLON");
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.draw_patch_name(x, y, "WICOLON");
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let (sw, _) = self.wi_patch_wh("WISUCKS");
            self.draw_patch_name(x - sw, y, "WISUCKS");
        }
    }

    fn wi_draw_lf(&mut self) {
        let mut y = 2;
        let last = self.wminfo.last;
        if self.gamemode != COMMERCIAL || last < 32 {
            let ln = self.wi_lname(last);
            let (w, h) = self.wi_patch_wh(&ln);
            self.draw_patch_name((320 - w) / 2, y, &ln);
            y += (5 * h) / 4;
            let (fw, _) = self.wi_patch_wh("WIF");
            self.draw_patch_name((320 - fw) / 2, y, "WIF");
        } else if last == 32 {
            let (fw, _) = self.wi_patch_wh("WIF");
            self.draw_patch_name((320 - fw) / 2, y, "WIF");
        } else {
            crate::fatal(&format!("WI_drawLF: Bad map number {}", last + 1));
        }
    }

    fn wi_draw_el(&mut self) {
        let mut y = 2;
        let (ew, _) = self.wi_patch_wh("WIENTER");
        self.draw_patch_name((320 - ew) / 2, y, "WIENTER");
        let ln = self.wi_lname(self.wminfo.next);
        let (w, h) = self.wi_patch_wh(&ln);
        y += (5 * h) / 4;
        self.draw_patch_name((320 - w) / 2, y, &ln);
    }

    fn wi_draw_on_lnode(&mut self, n: i32, names: &[&str]) {
        let (nx, ny) = LNODES[self.wminfo.epsd as usize][n.max(0).min(8) as usize];
        for name in names.iter() {
            let (w, h, lo, to) = self.patch_size(name);
            let left = nx - lo;
            let top = ny - to;
            let right = left + w;
            let bottom = top + h;
            if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
                self.draw_patch_name(nx, ny, name);
                return;
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self) {
        self.wi_slam_background();
        self.wi_draw_animated_back();
        if self.gamemode != COMMERCIAL {
            if self.wminfo.epsd > 2 {
                self.wi_draw_el();
                return;
            }
            let last = if self.wminfo.last == 8 { self.wminfo.next - 1 } else { self.wminfo.last };
            for i in 0..=last {
                self.wi_draw_on_lnode(i, &["WISPLAT"]);
            }
            if self.wminfo.didsecret {
                self.wi_draw_on_lnode(8, &["WISPLAT"]);
            }
            if self.wi.snl_pointeron {
                let n = self.wminfo.next;
                self.wi_draw_on_lnode(n, &["WIURH0", "WIURH1"]);
            }
        }
        if self.gamemode != COMMERCIAL || self.wminfo.next != 30 {
            self.wi_draw_el();
        }
    }

    fn wi_draw_stats(&mut self) {
        let (_, nh) = self.wi_patch_wh("WINUM0");
        let lh = (3 * nh) / 2;
        self.wi_slam_background();
        self.wi_draw_animated_back();
        self.wi_draw_lf();
        self.draw_patch_name(50, 50, "WIOSTK");
        let k = self.wi.cnt_kills[0];
        self.wi_draw_percent(270, 50, k);
        self.draw_patch_name(50, 50 + lh, "WIOSTI");
        let it = self.wi.cnt_items[0];
        self.wi_draw_percent(270, 50 + lh, it);
        self.draw_patch_name(50, 50 + 2 * lh, "WISCRT2");
        let s = self.wi.cnt_secret[0];
        self.wi_draw_percent(270, 50 + 2 * lh, s);
        self.draw_patch_name(16, 168, "WITIME");
        let t = self.wi.cnt_time;
        self.wi_draw_time(144, 168, t);
        if self.wminfo.epsd < 3 {
            self.draw_patch_name(176, 168, "WIPAR");
            let p = self.wi.cnt_par;
            self.wi_draw_time(304, 168, p);
        }
    }

    fn wi_draw_netgame_stats(&mut self) {
        let (pwidth, _) = self.wi_patch_wh("WIPCNT");
        let (starw, _) = self.wi_patch_wh("STFST01");
        let dofrags = self.wi.dofrags != 0;
        let statsx = 32 + starw / 2 + if dofrags { 0 } else { 32 };
        self.wi_slam_background();
        self.wi_draw_animated_back();
        self.wi_draw_lf();
        let (kw, kh) = self.wi_patch_wh("WIOSTK");
        self.draw_patch_name(statsx + 64 - kw, 50, "WIOSTK");
        let items = if self.wad.check_num_for_name("WIOBJ") >= 0 { "WIOBJ" } else { "WIOSTI" };
        let (iw, _) = self.wi_patch_wh(items);
        self.draw_patch_name(statsx + 128 - iw, 50, items);
        let (sw, _) = self.wi_patch_wh("WIOSTS");
        self.draw_patch_name(statsx + 192 - sw, 50, "WIOSTS");
        if dofrags {
            let (fw, _) = self.wi_patch_wh("WIFRGS");
            self.draw_patch_name(statsx + 256 - fw, 50, "WIFRGS");
        }
        let mut y = 50 + kh;
        for i in 0..MAXPLAYERS {
            if !self.playeringame[i] {
                continue;
            }
            let mut x = statsx;
            let pn = format!("STPB{}", i);
            let (pw, _) = self.wi_patch_wh(&pn);
            self.draw_patch_name(x - pw, y, &pn);
            if i == self.wminfo.pnum {
                self.draw_patch_name(x - pw, y, "STFST01");
            }
            x += 64;
            let v = self.wi.cnt_kills[i];
            self.wi_draw_percent(x - pwidth, y + 10, v);
            x += 64;
            let v = self.wi.cnt_items[i];
            self.wi_draw_percent(x - pwidth, y + 10, v);
            x += 64;
            let v = self.wi.cnt_secret[i];
            self.wi_draw_percent(x - pwidth, y + 10, v);
            x += 64;
            if dofrags {
                let v = self.wi.cnt_frags[i];
                self.wi_draw_num(x, y + 10, v, -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm_stats(&mut self) {
        self.wi_slam_background();
        self.wi_draw_animated_back();
        self.wi_draw_lf();
        let (tw, _) = self.wi_patch_wh("WIMSTT");
        self.draw_patch_name(269 - tw / 2, 45, "WIMSTT");
        self.draw_patch_name(10, 100, "WIKILRS");
        self.draw_patch_name(5, 50, "WIVCTMS");
        let mut x = 82;
        let mut y = 68;
        for i in 0..MAXPLAYERS {
            if self.playeringame[i] {
                let pn = format!("STPB{}", i);
                let (pw, _) = self.wi_patch_wh(&pn);
                self.draw_patch_name(x - pw / 2, 35, &pn);
                self.draw_patch_name(42 - pw / 2, y, &pn);
                if i == self.wminfo.pnum {
                    self.draw_patch_name(x - pw / 2, 35, "STFDEAD0");
                    self.draw_patch_name(42 - pw / 2, y, "STFST01");
                }
            }
            x += 40;
            y += 33;
        }
        let mut y = 78;
        let (w, _) = self.wi_patch_wh("WINUM0");
        for i in 0..MAXPLAYERS {
            let mut x = 82;
            if self.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if self.playeringame[j] {
                        let v = self.wi.dm_frags[i][j];
                        self.wi_draw_num(x + w, y, v, 2);
                    }
                    x += 40;
                }
                let v = self.wi.dm_totals[i];
                self.wi_draw_num(269 + w, y, v, 2);
            }
            y += 33;
        }
    }

    pub fn wi_drawer(&mut self) {
        match self.wi.state {
            WI_STATCOUNT => {
                if self.deathmatch != 0 {
                    self.wi_draw_dm_stats();
                } else if self.netgame {
                    self.wi_draw_netgame_stats();
                } else {
                    self.wi_draw_stats();
                }
            }
            WI_SHOWNEXTLOC => self.wi_draw_show_next_loc(),
            _ => {
                self.wi.snl_pointeron = true;
                self.wi_draw_show_next_loc();
            }
        }
    }
}
