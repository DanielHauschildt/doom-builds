//! The panel, messages, big texts, results page, finale and the whole picture (chapter 10, VARIANT §7, §8).
use crate::doom::{Doom, Event, Finale, GameAction, GameState};
use crate::game::kart::{POWER_ICONS, POWER_NAMES};
use crate::game::{GameMode, MAXPLAYERS};
use crate::info::*;
use crate::render::draw::Screen;
use crate::render::{SCREENH, SCREENW, VIEWH};

pub fn responder(_d: &mut Doom, _ev: Event) -> bool {
    false
}

pub fn fmt_time(tics: i32) -> String {
    let tics = tics.max(0);
    let hs = tics as i64 * 100 / 35;
    format!("{}:{:02}.{:02}", hs / 6000, (hs / 100) % 60, hs % 100)
}

fn suffix(n: usize) -> &'static str {
    match (n % 10, n % 100) {
        (_, 11..=13) => "TH",
        (1, _) => "ST",
        (2, _) => "ND",
        (3, _) => "RD",
        _ => "TH",
    }
}

fn border_flat(d: &Doom) -> &'static str {
    if d.g.gamemode == GameMode::Commercial { "GRNROCK" } else { "FLOOR7_2" }
}

/// The panel in rows 168 to 199 (§7).
pub fn draw_panel(d: &Doom, s: &mut Screen) {
    s.fill_flat(border_flat(d), 0, 168, 320, 32);
    let g = &d.g;
    let Some(ri) = g.kart.racer_of_player(g.displayplayer) else { return };
    let rc = &g.kart.racers[ri];
    let n = g.kart.racers.len();
    let x = s.number_right("STTNUM", rc.position as i32, 8 + s.number_width("STTNUM", rc.position as i32, 1), 171, 1);
    let w = s.number_width("STTNUM", rc.position as i32, 1);
    let _ = x;
    s.text(suffix(rc.position), 8 + w + 1, 171);
    s.text(&format!("/{}", n), 8, 189);
    if rc.finished {
        s.text("FINISHED", 64, 172);
    } else {
        s.text(&format!("LAP {}/{}", (rc.laps + 1).min(g.kart.laps), g.kart.laps), 64, 172);
    }
    let clock = g.race_clock();
    let t = if rc.finished { rc.finish_time } else { clock.max(0) };
    s.text(&format!("TIME {}", fmt_time(t)), 64, 181);
    if let Some(b) = rc.best_lap {
        s.text(&format!("BEST {}", fmt_time(b)), 64, 190);
    }
    // the power
    let icon = if rc.roll != 0 {
        Some(((g.leveltime / 3) % 6) as usize)
    } else {
        rc.held.map(|p| p.index())
    };
    if let Some(i) = icon {
        if let Some(p) = s.pic(POWER_ICONS[i]) {
            let px = 272 + (32 - p.width) / 2 + p.leftoffset;
            let py = 168 + (32 - p.height) / 2 + p.topoffset;
            s.draw_pic_scaled(&p, px, py, 1, None);
        }
    }
    let name = if rc.roll == 0 {
        if let Some(p) = rc.held {
            Some(POWER_NAMES[p.index()])
        } else if rc.shield != 0 {
            Some("SHIELD")
        } else if rc.volley != 0 {
            Some("PLASMA")
        } else if rc.burst != 0 {
            Some("BURST")
        } else {
            None
        }
    } else {
        None
    };
    if let Some(nm) = name {
        let w = s.text_width(nm);
        s.text(nm, 268 - w, 181);
    }
}

/// The big texts in the level (§7).
pub fn draw_big_texts(d: &Doom, s: &mut Screen) {
    let g = &d.g;
    let clock = g.race_clock();
    let lt = g.leveltime;
    let center_digit = |s: &mut Screen, n: i32| {
        let w = s.number_width("STTNUM", n, 4);
        s.number_right("STTNUM", n, 160 + w / 2, 52, 4);
    };
    if (-105..=-71).contains(&clock) {
        center_digit(s, 3);
    } else if (-70..=-36).contains(&clock) {
        center_digit(s, 2);
    } else if (-35..=-1).contains(&clock) {
        center_digit(s, 1);
    } else if (0..=34).contains(&clock) {
        s.text_centered("GO", 70, 4);
    }
    let Some(ri) = g.kart.racer_of_player(g.displayplayer) else { return };
    let rc = &g.kart.racers[ri];
    if let Some(t) = rc.finish_tic {
        if lt - t < 105 {
            s.text_centered("FINISH", 50, 4);
            s.text_centered(&format!("{}{}", rc.position, suffix(rc.position)), 90, 4);
            return;
        }
    }
    if let Some(t) = rc.lap_end_tic {
        if lt - t < 70 && !rc.finished {
            let txt = if rc.laps + 1 >= g.kart.laps { "FINAL LAP".to_string() } else { format!("LAP {}", rc.laps + 1) };
            s.text_centered(&txt, 70, 4);
        }
    }
    if rc.wrongway >= 35 && lt % 16 < 10 {
        s.text_centered("WRONG WAY", 70, 4);
    }
}

/// The results page (§8).
pub fn draw_results(d: &Doom, s: &mut Screen) {
    let Some(inter) = &d.inter else { return };
    let commercial = d.g.gamemode == GameMode::Commercial;
    let bg = if commercial || inter.episode > 3 { "INTERPIC".to_string() } else { format!("WIMAP{}", inter.episode - 1) };
    s.draw(&bg, 0, 0);
    let lvname = if commercial { format!("CWILV{:02}", inter.lastmap - 1) } else { format!("WILV{}{}", inter.episode - 1, inter.lastmap - 1) };
    let mut y = 2;
    if let Some(p) = s.pic(&lvname) {
        s.draw_pic_scaled(&p, (320 - p.width) / 2, y, 1, None);
        y += p.height * 5 / 4;
    }
    if let Some(p) = s.pic("WIF") {
        s.draw_pic_scaled(&p, (320 - p.width) / 2, y, 1, None);
    }
    let w = s.text_width("BEST LAP");
    s.text("BEST LAP", 220 - w, 28);
    let w = s.text_width("TIME");
    s.text("TIME", 300 - w, 28);
    for (i, (pos, name, best, total, local)) in inter.rows.iter().enumerate() {
        let y = 40 + 16 * i as i32;
        s.number_right("WINUM", *pos as i32, 36, y, 1);
        let nm = if *local { format!(">{}", name) } else { name.clone() };
        s.text(&nm, 48, y);
        if let Some(b) = best {
            let t = fmt_time(*b);
            let w = s.text_width(&t);
            s.text(&t, 220 - w, y);
        }
        let t = match total {
            Some(t) => fmt_time(*t),
            None => "DNF".into(),
        };
        let w = s.text_width(&t);
        s.text(&t, 300 - w, y);
    }
    if !d.g.netgame {
        s.text_centered(if inter.qualified { "QUALIFIED" } else { "TRY AGAIN" }, 184, 1);
    }
}

// ---------------- finale ----------------
pub struct Cast {
    pub num: usize,
    pub state: u16,
    pub tics: i32,
    pub death: bool,
    pub frames: i32,
    pub onmelee: bool,
    pub attacking: bool,
}

const CAST: [(&str, usize); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED),
    ("CC_SHOTGUN", MT_SHOTGUY),
    ("CC_HEAVY", MT_CHAINGUY),
    ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT),
    ("CC_LOST", MT_SKULL),
    ("CC_CACO", MT_HEAD),
    ("CC_HELL", MT_KNIGHT),
    ("CC_BARON", MT_BRUISER),
    ("CC_ARACH", MT_BABY),
    ("CC_PAIN", MT_PAIN),
    ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO),
    ("CC_ARCH", MT_VILE),
    ("CC_SPIDER", MT_SPIDER),
    ("CC_CYBER", MT_CYBORG),
    ("CC_HERO", MT_PLAYER),
];

pub fn start_finale(d: &mut Doom) {
    d.gamestate = GameState::Finale;
    d.automap.stop();
    let g = &d.g;
    let (text, flat) = if g.gamemode == GameMode::Commercial {
        match g.gamemap {
            6 => ("C1TEXT", "BGFLAT06"),
            11 => ("C2TEXT", "BGFLAT11"),
            20 => ("C3TEXT", "BGFLAT20"),
            30 => ("C4TEXT", "BGFLAT30"),
            15 => ("C5TEXT", "BGFLAT15"),
            _ => ("C6TEXT", "BGFLAT31"),
        }
    } else {
        match g.gameepisode {
            1 => ("E1TEXT", "BGFLATE1"),
            2 => ("E2TEXT", "BGFLATE2"),
            3 => ("E3TEXT", "BGFLATE3"),
            _ => ("E4TEXT", "BGFLATE4"),
        }
    };
    let defaults = [("BGFLATE1", "FLOOR4_8"), ("BGFLATE2", "SFLR6_1"), ("BGFLATE3", "MFLR8_4"), ("BGFLATE4", "MFLR8_3"), ("BGFLAT06", "SLIME16"), ("BGFLAT11", "RROCK14"), ("BGFLAT20", "RROCK07"), ("BGFLAT30", "RROCK17"), ("BGFLAT15", "RROCK13"), ("BGFLAT31", "RROCK19")];
    let mut flatname = g.strings.get(flat);
    if flatname.is_empty() {
        flatname = defaults.iter().find(|x| x.0 == flat).map(|x| x.1.to_string()).unwrap_or_default();
    }
    d.finale = Some(Finale { stage: 0, count: 0, text: g.strings.get(text), flat: flatname, cast: None });
    d.music = Some(if g.gamemode == GameMode::Commercial { "read_m" } else { "victor" }.into());
}

pub fn finale_ticker(d: &mut Doom) {
    let commercial = d.g.gamemode == GameMode::Commercial;
    let pressed = (0..MAXPLAYERS).any(|p| d.g.playeringame[p] && d.g.players[p].cmd.buttons != 0);
    let Some(f) = &mut d.finale else { return };
    f.count += 1;
    if let Some(c) = &mut f.cast {
        cast_ticker(&d.g, c, &mut d.out_sounds);
        return;
    }
    if commercial && f.count > 50 && pressed && f.stage == 0 {
        if d.g.gamemap == 30 {
            start_cast(d);
        } else {
            d.finale_done();
            d.gameaction = GameAction::WorldDone;
        }
        return;
    }
    let len = f.text.chars().count() as i32;
    if !commercial && f.stage == 0 && f.count > len * 3 + 250 {
        f.stage = 1;
        f.count = 0;
        if d.g.gameepisode == 3 {
            d.music = Some("bunny".into());
        }
        d.fullscreen_wipe_pending = true;
    }
}

fn start_cast(d: &mut Doom) {
    let st = d.g.mobjinfo[CAST[0].1].seestate;
    let tics = d.g.states[st as usize].tics;
    if let Some(f) = &mut d.finale {
        f.stage = 2;
        f.cast = Some(Cast { num: 0, state: st, tics, death: false, frames: 0, onmelee: false, attacking: false });
    }
    d.fullscreen_wipe_pending = true;
    d.music = Some("evil".into());
}

fn cast_ticker(g: &crate::game::Game, c: &mut Cast, snd: &mut Vec<crate::game::SoundEvent>) {
    let mut play = |s: u16| {
        if s != 0 {
            snd.push(crate::game::SoundEvent { sfx: s, origin: crate::game::SoundOrigin::None, x: 0, y: 0, full_volume: true });
        }
    };
    c.tics -= 1;
    if c.tics > 0 {
        return;
    }
    let st = g.states[c.state as usize];
    if st.tics == -1 || st.next == S_NULL {
        c.num = (c.num + 1) % CAST.len();
        c.death = false;
        let info = &g.mobjinfo[CAST[c.num].1];
        play(info.seesound);
        c.state = info.seestate;
        c.frames = 0;
    } else {
        let info = &g.mobjinfo[CAST[c.num].1];
        if c.state == S_PLAY_ATK1 {
            c.attacking = false;
            c.frames = 0;
            c.state = info.seestate;
        } else {
            c.state = st.next;
            c.frames += 1;
        }
    }
    let info = &g.mobjinfo[CAST[c.num].1];
    if c.frames == 12 && !c.death {
        c.attacking = true;
        c.state = if c.onmelee { info.meleestate } else { info.missilestate };
        c.onmelee = !c.onmelee;
        if c.state == S_NULL {
            c.state = if c.onmelee { info.meleestate } else { info.missilestate };
        }
        play(info.attacksound);
    }
    if c.attacking && (c.frames == 24 || c.state == info.seestate) {
        c.attacking = false;
        c.frames = 0;
        c.state = info.seestate;
    }
    c.tics = g.states[c.state as usize].tics;
    if c.tics == -1 {
        c.tics = 15;
    }
}

pub fn finale_responder(d: &mut Doom, ev: Event) -> bool {
    let Event::KeyDown(_) = ev else { return false };
    let Some(f) = &mut d.finale else { return false };
    let Some(c) = &mut f.cast else { return false };
    if c.death {
        return true;
    }
    c.death = true;
    let info = d.g.mobjinfo[CAST[c.num].1];
    c.state = info.deathstate;
    c.tics = d.g.states[c.state as usize].tics;
    c.frames = 0;
    c.attacking = false;
    d.sound(info.deathsound);
    true
}

pub fn draw_finale(d: &Doom, s: &mut Screen) {
    let Some(f) = &d.finale else { return };
    if let Some(c) = &f.cast {
        s.draw("BOSSBACK", 0, 0);
        let name = d.g.strings.get(CAST[c.num].0).to_ascii_uppercase();
        s.text_centered(&name, 180, 1);
        let st = d.g.states[c.state as usize];
        if let Some(def) = d.g.assets.sprites.get(st.sprite as usize) {
            if let Some(fr) = def.frames.get((st.frame & 0x7fff) as usize) {
                if fr.lump[0] >= 0 {
                    let p = &d.g.assets.sprite_pics[fr.lump[0] as usize];
                    let mut q = p.clone();
                    if fr.flip[0] {
                        let mut pix = q.pixels.clone();
                        let mut op = q.opaque.clone();
                        let h = q.height as usize;
                        for x in 0..q.width as usize {
                            let sx = q.width as usize - 1 - x;
                            pix[x * h..(x + 1) * h].copy_from_slice(&p.pixels[sx * h..(sx + 1) * h]);
                            op[x * h..(x + 1) * h].copy_from_slice(&p.opaque[sx * h..(sx + 1) * h]);
                        }
                        q.pixels = pix;
                        q.opaque = op;
                        q.leftoffset = q.width - p.leftoffset;
                    }
                    s.draw_pic_scaled(&q, 160, 170, 1, None);
                }
            }
        }
        return;
    }
    if f.stage == 0 {
        s.fill_flat(&f.flat, 0, 0, 320, 200);
        let count = ((f.count - 10) / 3).max(0) as usize;
        let mut x = 10;
        let mut y = 10;
        for ch in f.text.chars().take(count) {
            if ch == '\n' {
                x = 10;
                y += 11;
                continue;
            }
            let w = s.text_width(&ch.to_string());
            if ch == ' ' || x + w > 320 {
                x += 4;
                continue;
            }
            s.text(&ch.to_string(), x, y);
            x += w;
        }
        return;
    }
    match d.g.gameepisode {
        1 => s.draw("CREDIT", 0, 0),
        2 => s.draw("VICTORY2", 0, 0),
        3 => {
            // the bunny scroll
            let scrolled = (320 - (f.count - 230) / 2).clamp(0, 320);
            if let (Some(p1), Some(p2)) = (s.pic("PFUB1"), s.pic("PFUB2")) {
                for x in 0..320 {
                    let (pic, col) = if x + scrolled < 320 { (&p2, x + scrolled) } else { (&p1, x + scrolled - 320) };
                    if col >= pic.width {
                        continue;
                    }
                    for y in 0..pic.height.min(200) {
                        let i = (col * pic.height + y) as usize;
                        if pic.opaque[i] {
                            let c = pic.pixels[i];
                            for dy in 0..2 {
                                for dx in 0..2 {
                                    s.put(x * 2 + dx, y * 2 + dy, c);
                                }
                            }
                        }
                    }
                }
            }
            if f.count >= 1130 {
                let stage = if f.count < 1180 { 0 } else { ((f.count - 1180) / 5).min(6) };
                s.draw(&format!("END{}", stage), (320 - 13 * 8) / 2, (200 - 8 * 8) / 2);
            }
        }
        _ => s.draw("ENDPIC", 0, 0),
    }
}

// ---------------- the whole picture ----------------
pub struct Display {
    melt: Option<(Vec<u8>, Vec<i32>)>,
    last_state: Option<GameState>,
    prev: Vec<u8>,
}

impl Default for Display {
    fn default() -> Self {
        Display { melt: None, last_state: None, prev: vec![0; SCREENW * SCREENH] }
    }
}

impl Display {
    pub fn melting(&self) -> bool {
        self.melt.is_some()
    }

    /// D_Display: draws a picture. Returns the palette number.
    pub fn draw(&mut self, d: &mut Doom, fb: &mut [u8]) -> usize {
        if let Some((start, ys)) = &mut self.melt {
            // a tic of the melt
            let done = melt_tic(ys);
            let end = &self.prev;
            fb.copy_from_slice(end);
            for c in 0..160usize {
                let y = (ys[c].max(0) * 2) as usize;
                for x in c * 4..c * 4 + 4 {
                    for yy in y..SCREENH {
                        fb[yy * SCREENW + x] = start[(yy - y) * SCREENW + x];
                    }
                }
            }
            if done {
                self.melt = None;
            }
            return 0;
        }
        for v in fb.iter_mut() {
            *v = 0;
        }
        let state = d.gamestate;
        let wipe = self.last_state != Some(state) || d.fullscreen_wipe_pending;
        d.fullscreen_wipe_pending = false;
        let mut pal = 0;
        match state {
            GameState::Level => {
                if d.automap.active {
                    d.automap.draw(&d.g, fb);
                } else if let Some(b) = d.g.players[d.g.displayplayer].mo {
                    if !d.cam.valid || d.cam.body != b {
                        d.cam.update(&d.g, b, true);
                    }
                    let fixed = d.g.players[d.g.displayplayer].fixedcolormap;
                    d.scene.render(&d.g, &d.cam, fb, fixed);
                }
                let g = d.g.wad.clone();
                let a = d.g.assets.clone();
                let mut s = Screen { fb, wad: &g, assets: &a };
                draw_panel(d, &mut s);
                if !d.automap.active {
                    draw_big_texts(d, &mut s);
                } else {
                    let name = level_name(d);
                    s.text(&name, 0, 167 - 8);
                }
                if let Some((m, _)) = &d.message {
                    if d.cfg.show_messages || m.starts_with("Messages") {
                        s.text(m, 0, 0);
                    }
                }
                let p = &d.g.players[d.g.displayplayer];
                if p.damagecount != 0 {
                    pal = (((p.damagecount + 7) >> 3).min(7) + 1) as usize;
                } else if p.bonuscount != 0 {
                    pal = (((p.bonuscount + 7) >> 3).min(3) + 9) as usize;
                }
            }
            GameState::Intermission => {
                let g = d.g.wad.clone();
                let a = d.g.assets.clone();
                let mut s = Screen { fb, wad: &g, assets: &a };
                draw_results(d, &mut s);
            }
            GameState::Finale => {
                let g = d.g.wad.clone();
                let a = d.g.assets.clone();
                let mut s = Screen { fb, wad: &g, assets: &a };
                draw_finale(d, &mut s);
            }
            GameState::DemoScreen => {
                let g = d.g.wad.clone();
                let a = d.g.assets.clone();
                let mut s = Screen { fb, wad: &g, assets: &a };
                let name = d.pagename.clone();
                s.draw(&name, 0, 0);
            }
        }
        let g = d.g.wad.clone();
        let a = d.g.assets.clone();
        let mut s = Screen { fb, wad: &g, assets: &a };
        if d.paused {
            s.draw("M_PAUSE", 126, 4);
        }
        let menu = std::mem::take(&mut d.menu);
        menu.draw(d, &mut s);
        d.menu = menu;
        if wipe && self.last_state.is_some() && !d.timingdemo {
            // melt from the previous picture to this one
            let mut ys = vec![0i32; 160];
            ys[0] = -(d.g.rng.m_random() % 16);
            for i in 1..160 {
                let r = (d.g.rng.m_random() % 3) - 1;
                ys[i] = (ys[i - 1] + r).min(0);
                if ys[i] == -16 {
                    ys[i] = -15;
                }
            }
            let start = self.prev.clone();
            self.prev.copy_from_slice(fb);
            fb.copy_from_slice(&start);
            self.melt = Some((start, ys));
            self.last_state = Some(state);
            return 0;
        }
        self.last_state = Some(state);
        self.prev.copy_from_slice(fb);
        pal
    }
}

fn melt_tic(ys: &mut [i32]) -> bool {
    let mut done = true;
    for y in ys.iter_mut() {
        if *y < 0 {
            *y += 1;
            done = false;
        } else if *y < 200 {
            let mut dy = if *y < 16 { *y + 1 } else { 8 };
            if *y + dy >= 200 {
                dy = 200 - *y;
            }
            *y += dy;
            done = false;
        }
    }
    done
}

pub fn level_name(d: &Doom) -> String {
    let g = &d.g;
    let key = if g.gamemode == GameMode::Commercial { format!("HUSTR_{}", g.gamemap) } else { format!("HUSTR_E{}M{}", g.gameepisode, g.gamemap) };
    g.strings.get(&key)
}

#[allow(dead_code)]
pub const LEVEL_ROWS: usize = VIEWH;
