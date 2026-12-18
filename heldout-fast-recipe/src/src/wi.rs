// Intermission (chapter 10 §5). Logic here; drawing in draw_wi (render module).
use crate::data::*;
use crate::defs::*;
use crate::game::*;
use crate::sound::Origin;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WiPhase {
    StatCount,
    ShowNextLoc,
    NoState,
}

#[derive(Clone, Copy, Default)]
pub struct WiAnim {
    pub level: bool, // ANIM_LEVEL else ALWAYS
    pub period: i32,
    pub nanims: i32,
    pub x: i32,
    pub y: i32,
    pub data1: i32,
    pub nexttic: i32,
    pub ctr: i32,
}

pub struct WiState {
    pub phase: WiPhase,
    pub accelerate: bool,
    pub cnt: i32,
    pub bcnt: i32,
    pub sp_state: i32,
    pub ng_state: i32,
    pub dm_state: i32,
    pub cnt_pause: i32,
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
    pub epsd: i32,
}

impl WiState {
    pub fn new() -> Self {
        WiState {
            phase: WiPhase::NoState,
            accelerate: false,
            cnt: 0,
            bcnt: 0,
            sp_state: 0,
            ng_state: 0,
            dm_state: 0,
            cnt_pause: 0,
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
            epsd: 0,
        }
    }
}

const TICRATE: i32 = 35;

pub const WI_ANIM_POS: [&[(i32, i32)]; 3] = [
    &[(224, 104), (184, 160), (112, 136), (72, 112), (88, 96), (64, 48), (192, 40), (136, 16), (80, 16), (64, 24)],
    &[(128, 136), (128, 136), (128, 136), (128, 136), (128, 136), (128, 136), (128, 136), (192, 144), (128, 136)],
    &[(104, 168), (40, 136), (160, 96), (104, 80), (120, 32), (40, 0)],
];

fn make_anims(epsd: i32) -> Vec<WiAnim> {
    let mut v = Vec::new();
    match epsd {
        0 => {
            for &(x, y) in WI_ANIM_POS[0] {
                v.push(WiAnim { level: false, period: TICRATE / 3, nanims: 3, x, y, ..Default::default() });
            }
        }
        1 => {
            for (i, &(x, y)) in WI_ANIM_POS[1].iter().enumerate() {
                let (nanims, data1) = match i {
                    0..=6 => (1, i as i32 + 1),
                    7 => (3, 8),
                    _ => (1, 8),
                };
                v.push(WiAnim { level: true, period: TICRATE / 3, nanims, x, y, data1, ..Default::default() });
            }
        }
        2 => {
            for (i, &(x, y)) in WI_ANIM_POS[2].iter().enumerate() {
                let period = if i == 5 { TICRATE / 4 } else { TICRATE / 3 };
                v.push(WiAnim { level: false, period, nanims: 3, x, y, ..Default::default() });
            }
        }
        _ => {}
    }
    v
}

fn init_animated_back(g: &mut G) {
    if g.commercial || g.ui.wi.epsd > 2 {
        return;
    }
    let bcnt = g.ui.wi.bcnt;
    for i in 0..g.ui.wi.anims.len() {
        let a = g.ui.wi.anims[i];
        let nexttic = if !a.level { bcnt + 1 + (g.rng.m_random() % a.period) } else { bcnt + 1 };
        let a = &mut g.ui.wi.anims[i];
        a.ctr = -1;
        a.nexttic = nexttic;
    }
}

fn update_animated_back(g: &mut G) {
    if g.commercial || g.ui.wi.epsd > 2 {
        return;
    }
    let w = &mut g.ui.wi;
    let next = g.wminfo.next;
    for i in 0..w.anims.len() {
        let a = &mut w.anims[i];
        if w.bcnt == a.nexttic {
            if !a.level {
                a.ctr += 1;
                if a.ctr >= a.nanims {
                    a.ctr = 0;
                }
                a.nexttic = w.bcnt + a.period;
            } else if !(w.phase == WiPhase::StatCount && i == 7) && next == a.data1 {
                a.ctr += 1;
                if a.ctr == a.nanims {
                    a.ctr -= 1;
                }
                a.nexttic = w.bcnt + a.period;
            }
        }
    }
}

pub fn frag_sum(g: &G, i: usize) -> i32 {
    let mut frags = 0;
    for j in 0..MAXPLAYERS {
        if g.playeringame[j] && i != j {
            frags += g.wminfo.plyr[i].frags[j];
        }
    }
    frags - g.wminfo.plyr[i].frags[i]
}

pub fn start(g: &mut G) {
    let w = &mut g.ui.wi;
    w.accelerate = false;
    w.cnt = 0;
    w.bcnt = 0;
    if g.wminfo.maxkills == 0 {
        g.wminfo.maxkills = 1;
    }
    if g.wminfo.maxitems == 0 {
        g.wminfo.maxitems = 1;
    }
    if g.wminfo.maxsecret == 0 {
        g.wminfo.maxsecret = 1;
    }
    w.epsd = g.wminfo.epsd;
    if g.gamemode != GameMode::Retail && w.epsd > 2 {
        w.epsd -= 3;
    }
    w.anims = if g.commercial { Vec::new() } else { make_anims(w.epsd) };
    if g.deathmatch != 0 {
        w.phase = WiPhase::StatCount;
        w.accelerate = false;
        w.dm_state = 1;
        w.cnt_pause = TICRATE;
        for i in 0..MAXPLAYERS {
            if g.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if g.playeringame[j] {
                        w.dm_frags[i][j] = 0;
                    }
                }
                w.dm_totals[i] = 0;
            }
        }
    } else if g.netgame {
        w.phase = WiPhase::StatCount;
        w.accelerate = false;
        w.ng_state = 1;
        w.cnt_pause = TICRATE;
        let mut df = w.dofrags;
        for i in 0..MAXPLAYERS {
            if !g.playeringame[i] {
                continue;
            }
            w.cnt_kills[i] = 0;
            w.cnt_items[i] = 0;
            w.cnt_secret[i] = 0;
            w.cnt_frags[i] = 0;
        }
        for i in 0..MAXPLAYERS {
            if g.playeringame[i] {
                df += frag_sum(g, i);
            }
        }
        g.ui.wi.dofrags = (df != 0) as i32;
    } else {
        w.phase = WiPhase::StatCount;
        w.accelerate = false;
        w.sp_state = 1;
        w.cnt_kills[0] = -1;
        w.cnt_items[0] = -1;
        w.cnt_secret[0] = -1;
        w.cnt_time = -1;
        w.cnt_par = -1;
        w.cnt_pause = TICRATE;
    }
    init_animated_back(g);
}

fn init_no_state(g: &mut G) {
    let w = &mut g.ui.wi;
    w.phase = WiPhase::NoState;
    w.accelerate = false;
    w.cnt = 10;
}

fn init_show_next_loc(g: &mut G) {
    let w = &mut g.ui.wi;
    w.phase = WiPhase::ShowNextLoc;
    w.accelerate = false;
    w.cnt = 4 * TICRATE;
    init_animated_back(g);
}

fn snd(g: &mut G, s: i32) {
    g.start_sound(Origin::None, s);
}

fn after_wait(g: &mut G) {
    if g.commercial {
        init_no_state(g);
    } else {
        init_show_next_loc(g);
    }
}

fn update_stats(g: &mut G) {
    update_animated_back(g);
    let me = g.wminfo.pnum as usize;
    let pl = g.wminfo.plyr[me];
    let kgoal = (pl.skills * 100) / g.wminfo.maxkills;
    let igoal = (pl.sitems * 100) / g.wminfo.maxitems;
    let sgoal = (pl.ssecret * 100) / g.wminfo.maxsecret;
    let tgoal = pl.stime / TICRATE;
    let pgoal = g.wminfo.partime / TICRATE;
    if g.ui.wi.accelerate && g.ui.wi.sp_state != 10 {
        let w = &mut g.ui.wi;
        w.accelerate = false;
        w.cnt_kills[0] = kgoal;
        w.cnt_items[0] = igoal;
        w.cnt_secret[0] = sgoal;
        w.cnt_time = tgoal;
        w.cnt_par = pgoal;
        w.sp_state = 10;
        snd(g, SFX_BAREXP);
    }
    let bcnt = g.ui.wi.bcnt;
    match g.ui.wi.sp_state {
        2 | 4 | 6 => {
            let st = g.ui.wi.sp_state;
            let (v, goal) = match st {
                2 => (&mut g.ui.wi.cnt_kills[0], kgoal),
                4 => (&mut g.ui.wi.cnt_items[0], igoal),
                _ => (&mut g.ui.wi.cnt_secret[0], sgoal),
            };
            *v += 2;
            let done = *v >= goal;
            if done {
                *v = goal;
            }
            if bcnt & 3 == 0 {
                snd(g, SFX_PISTOL);
            }
            if done {
                snd(g, SFX_BAREXP);
                g.ui.wi.sp_state += 1;
            }
        }
        8 => {
            if bcnt & 3 == 0 {
                snd(g, SFX_PISTOL);
            }
            let w = &mut g.ui.wi;
            w.cnt_time += 3;
            if w.cnt_time >= tgoal {
                w.cnt_time = tgoal;
            }
            w.cnt_par += 3;
            if w.cnt_par >= pgoal {
                w.cnt_par = pgoal;
                if w.cnt_time >= tgoal {
                    w.sp_state += 1;
                    snd(g, SFX_BAREXP);
                }
            }
        }
        10 => {
            if g.ui.wi.accelerate {
                snd(g, SFX_SGCOCK);
                after_wait(g);
            }
        }
        s if s & 1 != 0 => {
            let w = &mut g.ui.wi;
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.sp_state += 1;
                w.cnt_pause = TICRATE;
            }
        }
        _ => {}
    }
}

fn update_netgame_stats(g: &mut G) {
    update_animated_back(g);
    let goals = |g: &G, i: usize, k: usize| -> i32 {
        let p = g.wminfo.plyr[i];
        match k {
            0 => (p.skills * 100) / g.wminfo.maxkills,
            1 => (p.sitems * 100) / g.wminfo.maxitems,
            _ => (p.ssecret * 100) / g.wminfo.maxsecret,
        }
    };
    if g.ui.wi.accelerate && g.ui.wi.ng_state != 10 {
        g.ui.wi.accelerate = false;
        for i in 0..MAXPLAYERS {
            if !g.playeringame[i] {
                continue;
            }
            let (a, b, c) = (goals(g, i, 0), goals(g, i, 1), goals(g, i, 2));
            let fs = frag_sum(g, i);
            let w = &mut g.ui.wi;
            w.cnt_kills[i] = a;
            w.cnt_items[i] = b;
            w.cnt_secret[i] = c;
            if w.dofrags != 0 {
                w.cnt_frags[i] = fs;
            }
        }
        snd(g, SFX_BAREXP);
        g.ui.wi.ng_state = 10;
    }
    let bcnt = g.ui.wi.bcnt;
    match g.ui.wi.ng_state {
        2 | 4 | 6 => {
            let st = g.ui.wi.ng_state;
            let k = ((st - 2) / 2) as usize;
            if bcnt & 3 == 0 {
                snd(g, SFX_PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !g.playeringame[i] {
                    continue;
                }
                let goal = goals(g, i, k);
                let w = &mut g.ui.wi;
                let v = match k {
                    0 => &mut w.cnt_kills[i],
                    1 => &mut w.cnt_items[i],
                    _ => &mut w.cnt_secret[i],
                };
                *v += 2;
                if *v >= goal {
                    *v = goal;
                } else {
                    still = true;
                }
            }
            if !still {
                snd(g, SFX_BAREXP);
                if st == 6 {
                    g.ui.wi.ng_state += 1 + 2 * (g.ui.wi.dofrags == 0) as i32;
                } else {
                    g.ui.wi.ng_state += 1;
                }
            }
        }
        8 => {
            if bcnt & 3 == 0 {
                snd(g, SFX_PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !g.playeringame[i] {
                    continue;
                }
                let fs = frag_sum(g, i);
                let w = &mut g.ui.wi;
                w.cnt_frags[i] += 1;
                if w.cnt_frags[i] >= fs {
                    w.cnt_frags[i] = fs;
                } else {
                    still = true;
                }
            }
            if !still {
                snd(g, SFX_PLDETH);
                g.ui.wi.ng_state += 1;
            }
        }
        10 => {
            if g.ui.wi.accelerate {
                snd(g, SFX_SGCOCK);
                after_wait(g);
            }
        }
        s if s & 1 != 0 => {
            let w = &mut g.ui.wi;
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.ng_state += 1;
                w.cnt_pause = TICRATE;
            }
        }
        _ => {}
    }
}

fn update_deathmatch_stats(g: &mut G) {
    update_animated_back(g);
    if g.ui.wi.accelerate && g.ui.wi.dm_state != 4 {
        g.ui.wi.accelerate = false;
        for i in 0..MAXPLAYERS {
            if g.playeringame[i] {
                for j in 0..MAXPLAYERS {
                    if g.playeringame[j] {
                        g.ui.wi.dm_frags[i][j] = g.wminfo.plyr[i].frags[j];
                    }
                }
                g.ui.wi.dm_totals[i] = frag_sum(g, i);
            }
        }
        snd(g, SFX_BAREXP);
        g.ui.wi.dm_state = 4;
    }
    let bcnt = g.ui.wi.bcnt;
    match g.ui.wi.dm_state {
        2 => {
            if bcnt & 3 == 0 {
                snd(g, SFX_PISTOL);
            }
            let mut still = false;
            for i in 0..MAXPLAYERS {
                if !g.playeringame[i] {
                    continue;
                }
                for j in 0..MAXPLAYERS {
                    if g.playeringame[j] && g.ui.wi.dm_frags[i][j] != g.wminfo.plyr[i].frags[j] {
                        let f = &mut g.ui.wi.dm_frags[i][j];
                        if g.wminfo.plyr[i].frags[j] < 0 {
                            *f -= 1;
                        } else {
                            *f += 1;
                        }
                        *f = (*f).clamp(-99, 99);
                        still = true;
                    }
                }
                g.ui.wi.dm_totals[i] = frag_sum(g, i).clamp(-99, 99);
            }
            if !still {
                snd(g, SFX_BAREXP);
                g.ui.wi.dm_state += 1;
            }
        }
        4 => {
            if g.ui.wi.accelerate {
                snd(g, SFX_SLOP);
                after_wait(g);
            }
        }
        s if s & 1 != 0 => {
            let w = &mut g.ui.wi;
            w.cnt_pause -= 1;
            if w.cnt_pause == 0 {
                w.dm_state += 1;
                w.cnt_pause = TICRATE;
            }
        }
        _ => {}
    }
}

pub fn ticker(g: &mut G) {
    g.ui.wi.bcnt += 1;
    if g.ui.wi.bcnt == 1 {
        let m = if g.commercial { crate::data::MUS_DM2INT } else { crate::data::MUS_INTER };
        g.start_music(m, true);
    }
    for i in 0..MAXPLAYERS {
        if g.playeringame[i] {
            let b = g.players[i].cmd.buttons;
            let p = &mut g.players[i];
            if b & BT_ATTACK != 0 {
                if !p.attackdown {
                    g.ui.wi.accelerate = true;
                }
                p.attackdown = true;
            } else {
                p.attackdown = false;
            }
            if b & BT_USE != 0 {
                if !p.usedown {
                    g.ui.wi.accelerate = true;
                }
                p.usedown = true;
            } else {
                p.usedown = false;
            }
        }
    }
    match g.ui.wi.phase {
        WiPhase::StatCount => {
            if g.deathmatch != 0 {
                update_deathmatch_stats(g);
            } else if g.netgame {
                update_netgame_stats(g);
            } else {
                update_stats(g);
            }
        }
        WiPhase::ShowNextLoc => {
            update_animated_back(g);
            let w = &mut g.ui.wi;
            w.cnt -= 1;
            if w.cnt == 0 || w.accelerate {
                init_no_state(g);
            } else {
                w.snl_pointeron = (w.cnt & 31) < 20;
            }
        }
        WiPhase::NoState => {
            update_animated_back(g);
            g.ui.wi.cnt -= 1;
            if g.ui.wi.cnt == 0 {
                g.world_done();
            }
        }
    }
}
