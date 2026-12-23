//! Everything drawn on the 320x200 layer (doubled onto the 640x400 picture): the panel band,
//! texts in the level, messages, menus, automap, results page, finale and title pages.
#![allow(dead_code)]
use crate::assets::{Assets, Patch};
use crate::game::kart::{POWER_ICONS, POWER_NAMES, POW_BURST, POW_PLASMA, POW_SHIELD};
use crate::game::{flow::FinaleStage, Game, GameState};
use crate::ui::{MenuId, Ui};
use crate::wad::Wad;

pub const TRANSPARENT: u16 = 0xFFFF;

pub struct Canvas<'a> {
    pub pix: Vec<u16>,
    pub wad: &'a Wad,
    pub assets: &'a Assets,
}

pub fn race_time(tics: i32) -> String {
    let t = tics.max(0);
    let hund = (t as i64 * 100 / 35) as i32;
    let secs = hund / 100;
    format!("{}:{:02}.{:02}", secs / 60, secs % 60, hund % 100)
}

impl<'a> Canvas<'a> {
    pub fn new(wad: &'a Wad, assets: &'a Assets) -> Self {
        Canvas { pix: vec![TRANSPARENT; 320 * 200], wad, assets }
    }

    pub fn patch(&self, name: &str) -> Option<std::rc::Rc<Patch>> {
        self.assets.patch_by_name(self.wad, name)
    }

    /// Draw a patch at (x, y) minus its offsets, scaled by s (1 = normal). Mirrored if flip.
    pub fn draw(&mut self, x: i32, y: i32, p: &Patch, s: i32, flip: bool) {
        let x0 = x - p.leftoffset * s;
        let y0 = y - p.topoffset * s;
        for c in 0..p.width {
            let col = if flip { p.width - 1 - c } else { c };
            for (top, px) in &p.columns[col as usize] {
                for (i, &v) in px.iter().enumerate() {
                    for sy in 0..s {
                        for sx in 0..s {
                            let xx = x0 + c * s + sx;
                            let yy = y0 + (top + i as i32) * s + sy;
                            if (0..320).contains(&xx) && (0..200).contains(&yy) {
                                self.pix[(yy * 320 + xx) as usize] = v as u16;
                            }
                        }
                    }
                }
            }
        }
    }

    pub fn draw_name(&mut self, x: i32, y: i32, name: &str) {
        if let Some(p) = self.patch(name) {
            self.draw(x, y, &p, 1, false);
        }
    }

    pub fn fill_flat(&mut self, name: &str, y0: i32, y1: i32) {
        let Some(l) = self.wad.check_num(name) else { return };
        let d = self.wad.lump(l);
        if d.len() < 4096 {
            return;
        }
        for y in y0..y1 {
            for x in 0..320 {
                self.pix[(y * 320 + x) as usize] = d[((y & 63) * 64 + (x & 63)) as usize] as u16;
            }
        }
    }

    pub fn fill(&mut self, color: u8) {
        for p in self.pix.iter_mut() {
            *p = color as u16;
        }
    }

    fn font_char(&self, ch: char) -> Option<std::rc::Rc<Patch>> {
        let c = ch.to_ascii_uppercase() as u32;
        if !(33..=95).contains(&c) {
            return None;
        }
        self.patch(&format!("STCFN{:03}", c))
    }

    pub fn text_width(&self, s: &str) -> i32 {
        s.chars().map(|c| self.font_char(c).map(|p| p.width).unwrap_or(4)).sum()
    }

    pub fn font_height(&self) -> i32 {
        self.font_char('!').map(|p| p.height).unwrap_or(7)
    }

    /// Text in the font of chapter 10 §0.3; line breaks go back to x and `lh` down.
    pub fn text(&mut self, x: i32, y: i32, s: &str, scale: i32, lh: i32) {
        let mut cx = x;
        let mut cy = y;
        for ch in s.chars() {
            if ch == '\n' {
                cx = x;
                cy += lh * scale;
                continue;
            }
            match self.font_char(ch) {
                Some(p) => {
                    if cx + p.width * scale > 320 {
                        break;
                    }
                    self.draw(cx, cy, &p, scale, false);
                    cx += p.width * scale;
                }
                None => cx += 4 * scale,
            }
        }
    }

    pub fn text_centered(&mut self, y: i32, s: &str, scale: i32) {
        let w = self.text_width(s) * scale;
        self.text(160 - w / 2, y, s, scale, 12);
    }

    /// Number with the digits `prefix0..9`, right edge at x.
    pub fn number_right(&mut self, x: i32, y: i32, n: i32, prefix: &str, scale: i32) {
        let s = n.max(0).to_string();
        let w = self.patch(&format!("{}0", prefix)).map(|p| p.width).unwrap_or(14) * scale;
        let mut cx = x - w * s.len() as i32;
        for d in s.chars() {
            if let Some(p) = self.patch(&format!("{}{}", prefix, d)) {
                self.draw(cx, y, &p, scale, false);
            }
            cx += w;
        }
    }

    pub fn number_left(&mut self, x: i32, y: i32, n: i32, prefix: &str, scale: i32) -> i32 {
        let s = n.max(0).to_string();
        let w = self.patch(&format!("{}0", prefix)).map(|p| p.width).unwrap_or(14) * scale;
        self.number_right(x + w * s.len() as i32, y, n, prefix, scale);
        x + w * s.len() as i32
    }

    /// Composite onto the 640x400 picture, each pixel 2x2.
    pub fn composite(&self, fb: &mut [u8]) {
        for y in 0..200 {
            for x in 0..320 {
                let v = self.pix[y * 320 + x];
                if v != TRANSPARENT {
                    let v = v as u8;
                    let o = (y * 2) * 640 + x * 2;
                    fb[o] = v;
                    fb[o + 1] = v;
                    fb[o + 640] = v;
                    fb[o + 641] = v;
                }
            }
        }
    }
}

fn suffix(n: i32) -> &'static str {
    if (11..=13).contains(&(n % 100)) {
        return "TH";
    }
    match n % 10 {
        1 => "ST",
        2 => "ND",
        3 => "RD",
        _ => "TH",
    }
}

/// The panel band of the variant §7.
pub fn draw_panel(c: &mut Canvas, game: &Game) {
    let border = if game.doom2 { "GRNROCK" } else { "FLOOR7_2" };
    c.fill_flat(border, 168, 200);
    let cp = game.consoleplayer;
    let Some(r) = game.race.racers.iter().position(|rc| rc.player == Some(cp)) else { return };
    let rc = &game.race.racers[r];
    // position
    let end = c.number_left(8, 171, rc.position, "STTNUM", 1);
    let h = c.patch("STTNUM0").map(|p| p.height).unwrap_or(16);
    let fh = c.font_height();
    c.text(end + 1, 171 + h - fh, suffix(rc.position), 1, 12);
    c.text(8, 171 + h + 1, &format!("/{}", game.race.racers.len()), 1, 12);
    // lap, time, best
    let lap = if rc.finished { "FINISHED".to_string() } else { format!("LAP {}/{}", (rc.laps + 1).min(game.race.laps), game.race.laps) };
    c.text(64, 172, &lap, 1, 12);
    let clock = game.leveltime - 105;
    let t = if rc.finished { rc.finish_time } else { clock.max(0) };
    c.text(64, 181, &format!("TIME {}", race_time(t)), 1, 12);
    if let Some(b) = rc.best_lap {
        c.text(64, 190, &format!("BEST {}", race_time(b)), 1, 12);
    }
    // power icon box 272..303 x 168..199
    let icon = if rc.roll > 0 {
        Some(POWER_ICONS[1 + ((game.leveltime / 3) % 6) as usize])
    } else if rc.power != 0 {
        Some(POWER_ICONS[rc.power as usize])
    } else {
        None
    };
    if let Some(name) = icon {
        if let Some(p) = c.patch(name) {
            // centered in the box, ignoring offsets
            let x = 272 + (32 - p.width) / 2 + p.leftoffset;
            let y = 168 + (32 - p.height) / 2 + p.topoffset;
            c.draw(x, y, &p, 1, false);
        }
    }
    let name = if rc.roll == 0 && rc.power != 0 {
        Some(POWER_NAMES[rc.power as usize])
    } else if rc.shield > 0 {
        Some(POWER_NAMES[POW_SHIELD as usize])
    } else if rc.burst > 0 {
        Some(POWER_NAMES[POW_BURST as usize])
    } else if rc.volley > 0 {
        Some(POWER_NAMES[POW_PLASMA as usize])
    } else {
        None
    };
    if let Some(n) = name {
        let w = c.text_width(n);
        c.text(268 - w, 181, n, 1, 12);
    }
}

/// Texts in the middle of the level (variant §7).
pub fn draw_level_texts(c: &mut Canvas, game: &Game) {
    let clock = game.leveltime - 105;
    let cp = game.consoleplayer;
    let big = |c: &mut Canvas, s: &str, y: i32| {
        let w = c.text_width(s) * 4;
        c.text(160 - w / 2, y, s, 4, 12);
    };
    if (-105..0).contains(&clock) {
        let n = if clock < -70 { 3 } else if clock < -35 { 2 } else { 1 };
        if let Some(p) = c.patch(&format!("STTNUM{}", n)) {
            let x = 160 - p.width * 2 + p.leftoffset * 4;
            let y = 70 - p.height * 2 + p.topoffset * 4;
            c.draw(x, y, &p, 4, false);
        }
        return;
    }
    if (0..35).contains(&clock) {
        big(c, "GO", 56);
        return;
    }
    let Some(r) = game.race.racers.iter().position(|rc| rc.player == Some(cp)) else { return };
    let rc = &game.race.racers[r];
    if rc.finished && game.leveltime - rc.finish_msg < 105 {
        big(c, "FINISH", 40);
        let s = format!("{}{}", rc.position, suffix(rc.position));
        big(c, &s, 76);
        return;
    }
    if rc.laps > 0 && !rc.finished && game.leveltime - rc.lap_msg < 70 {
        let s = if rc.laps + 1 >= game.race.laps { "FINAL LAP".to_string() } else { format!("LAP {}", rc.laps + 1) };
        big(c, &s, 56);
        return;
    }
    if rc.wrong >= 35 && game.leveltime % 16 < 10 {
        big(c, "WRONG WAY", 56);
    }
}

pub fn draw_messages(c: &mut Canvas, game: &Game, ui: &Ui) {
    if let Some(m) = &ui.msg_text {
        let s: String = m.chars().take(80).collect();
        c.text(0, 0, &s, 1, 12);
    }
    if game.automapactive {
        let key = if game.doom2 { format!("title MAP{:02}", game.gamemap) } else { format!("title E{}M{}", game.gameepisode, game.gamemap) };
        let t = game.info.text(&key);
        let fh = c.font_height();
        c.text(0, 167 - fh, &t, 1, 12);
    }
}

pub fn draw_automap(c: &mut Canvas, game: &Game, ui: &Ui) {
    ui.am.draw(game, &mut c.pix);
    for (i, x, y) in ui.am.mark_points() {
        c.draw_name(x, y, &format!("AMMNUM{}", i));
    }
}

pub fn draw_menu(c: &mut Canvas, game: &Game, ui: &Ui) {
    if let Some((text, _)) = &ui.note {
        let lines: Vec<&str> = text.split('\n').collect();
        let fh = c.font_height();
        let mut y = 100 - (lines.len() as i32 * fh) / 2;
        for l in lines {
            let w = c.text_width(l);
            c.text(160 - w / 2, y, l, 1, 12);
            y += fh;
        }
        return;
    }
    if !ui.menu_on {
        return;
    }
    let m = ui.menu;
    match m {
        MenuId::Help1 => {
            let name = if game.doom2 { "HELP" } else { "HELP1" };
            c.draw_name(0, 0, name);
        }
        MenuId::Help2 => c.draw_name(0, 0, "HELP2"),
        MenuId::Main => c.draw_name(94, 2, "M_DOOM"),
        MenuId::Episode => c.draw_name(54, 38, "M_EPISOD"),
        MenuId::Skill => {
            c.draw_name(96, 14, "M_NEWG");
            c.draw_name(54, 38, "M_SKILL");
        }
        MenuId::Options => {
            c.draw_name(108, 15, "M_OPTTTL");
            c.draw_name(180, 53, if ui.settings.show_messages { "M_MSGON" } else { "M_MSGOFF" });
            c.draw_name(235, 69, if ui.settings.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
            slider(c, 60, 101, 9, ui.settings.screenblocks - 3);
            slider(c, 60, 133, 10, ui.settings.mouse_sensitivity);
        }
        MenuId::Sound => {
            c.draw_name(60, 38, "M_SVOL");
            slider(c, 80, 80, 16, game.sound.sfx_volume);
            slider(c, 80, 112, 16, game.sound.music_volume);
        }
        MenuId::Load => {
            c.draw_name(72, 28, "M_LOADG");
            for i in 0..6 {
                let y = 54 + 16 * i;
                c.draw_name(72, y + 7, "M_LSLEFT");
                for k in 0..24 {
                    c.draw_name(80 + 8 * k, y + 7, "M_LSCNTR");
                }
                c.draw_name(272, y + 7, "M_LSRGHT");
                let t = game.info.text("empty slot");
                c.text(80, y, &t, 1, 12);
            }
        }
    }
    let (x, y) = ui.menu_pos(game, m);
    let items = ui.items(game, m);
    if !matches!(m, MenuId::Help1 | MenuId::Help2) {
        for (i, (g, _)) in items.iter().enumerate() {
            if !g.is_empty() {
                c.draw_name(x, y + 16 * i as i32, g);
            }
        }
    }
    let item = ui.item_on[m as usize].min(items.len() - 1);
    let skull = if ui.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    if matches!(m, MenuId::Help1 | MenuId::Help2) {
        c.draw_name(x, y, skull);
    } else {
        c.draw_name(x - 32, y - 5 + 16 * item as i32, skull);
    }
}

fn slider(c: &mut Canvas, x: i32, y: i32, n: i32, v: i32) {
    c.draw_name(x, y, "M_THERML");
    for k in 0..n {
        c.draw_name(x + 8 + 8 * k, y, "M_THERMM");
    }
    c.draw_name(x + 8 + 8 * n, y, "M_THERMR");
    c.draw_name(x + 8 + 8 * v.clamp(0, n - 1), y, "M_THERMO");
}

/// The results page (variant §8).
pub fn draw_results(c: &mut Canvas, game: &Game) {
    let r = &game.flow.results;
    let bg = if !game.doom2 && (1..=3).contains(&r.epsd) { format!("WIMAP{}", r.epsd - 1) } else { "INTERPIC".to_string() };
    c.draw_name(0, 0, &bg);
    // "finished" titles
    let name = if game.doom2 { format!("CWILV{:02}", r.last - 1) } else { format!("WILV{}{}", r.epsd - 1, r.last - 1) };
    let mut y = 2;
    if let Some(p) = c.patch(&name) {
        let x = (320 - p.width) / 2;
        c.draw(x + p.leftoffset, y + p.topoffset, &p, 1, false);
        y = 2 + 5 * p.height / 4;
    }
    if let Some(p) = c.patch("WIF") {
        let x = (320 - p.width) / 2;
        c.draw(x + p.leftoffset, y + p.topoffset, &p, 1, false);
    }
    let w = c.text_width("BEST LAP");
    c.text(220 - w, 28, "BEST LAP", 1, 12);
    let w = c.text_width("TIME");
    c.text(300 - w, 28, "TIME", 1, 12);
    for (i, (nm, best, total, local)) in r.rows.iter().enumerate() {
        let y = 40 + 16 * i as i32;
        c.number_right(36, y, i as i32 + 1, "WINUM", 1);
        let label = if *local { format!(">{}", nm) } else { nm.clone() };
        c.text(48, y, &label, 1, 12);
        if let Some(b) = best {
            let s = race_time(*b);
            let w = c.text_width(&s);
            c.text(220 - w, y, &s, 1, 12);
        }
        let s = match total {
            Some(t) => race_time(*t),
            None => "DNF".to_string(),
        };
        let w = c.text_width(&s);
        c.text(300 - w, y, &s, 1, 12);
    }
    if !game.netgame {
        let s = if r.qualified { "QUALIFIED" } else { "TRY AGAIN" };
        let w = c.text_width(s);
        c.text(160 - w / 2, 184, s, 1, 12);
    }
}

pub fn draw_finale(c: &mut Canvas, game: &Game) {
    let Some(f) = &game.flow.finale else { return };
    match f.stage {
        FinaleStage::Text => {
            if let Some(l) = c.wad.check_num(&f.flat) {
                let d = c.wad.lump(l).to_vec();
                if d.len() >= 4096 {
                    for y in 0..200 {
                        for x in 0..320 {
                            c.pix[y * 320 + x] = d[(y & 63) * 64 + (x & 63)] as u16;
                        }
                    }
                }
            }
            let n = ((f.count - 10) / 3).max(0) as usize;
            let s: String = f.text.chars().take(n).collect();
            let mut cx = 10;
            let mut cy = 10;
            for ch in s.chars() {
                if ch == '\n' {
                    cx = 10;
                    cy += 11;
                    continue;
                }
                let c2 = ch.to_ascii_uppercase() as u32;
                if !(33..=95).contains(&c2) {
                    cx += 4;
                    continue;
                }
                if let Some(p) = c.patch(&format!("STCFN{:03}", c2)) {
                    if cx + p.width > 320 {
                        break;
                    }
                    c.draw(cx, cy, &p, 1, false);
                    cx += p.width;
                }
            }
        }
        FinaleStage::EndPic => match game.gameepisode {
            1 => c.draw_name(0, 0, if game.version >= crate::game::defs::GameVersion::Ultimate { "CREDIT" } else { "HELP2" }),
            2 => c.draw_name(0, 0, "VICTORY2"),
            3 => {
                let scrolled = (320 - (f.count - 230) / 2).clamp(0, 320);
                let p1 = c.patch("PFUB1");
                let p2 = c.patch("PFUB2");
                if let (Some(p1), Some(p2)) = (p1, p2) {
                    for x in 0..320 {
                        let col = x + scrolled;
                        let (p, cc) = if col < 320 { (&p2, col) } else { (&p1, col - 320) };
                        if cc < p.width {
                            for (top, px) in &p.columns[cc as usize] {
                                for (i, &v) in px.iter().enumerate() {
                                    let y = top + i as i32;
                                    if (0..200).contains(&y) {
                                        c.pix[(y * 320 + x) as usize] = v as u16;
                                    }
                                }
                            }
                        }
                    }
                }
                if f.count >= 1130 {
                    let n = if f.count < 1180 { 0 } else { ((f.count - 1180) / 5).min(6) };
                    c.draw_name(108, 68, &format!("END{}", n));
                }
            }
            4 => c.draw_name(0, 0, "ENDPIC"),
            _ => {}
        },
        FinaleStage::Cast => {
            let bg = game.info.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
            c.draw_name(0, 0, &bg);
            let (key, _) = crate::game::flow::CAST_ORDER[f.cast_num];
            let t = game.info.text(key);
            let w = c.text_width(&t);
            c.text(160 - w / 2, 180, &t, 1, 12);
            let st = game.info.states[f.cast_state];
            let spr = st.sprite as usize;
            let frame = (st.frame & 0x7fff) as usize;
            if let Some(sd) = c.assets.sprites.get(spr) {
                if let Some(fr) = sd.frames.get(frame) {
                    let lump = fr.lump[0];
                    let flip = fr.flip[0];
                    if lump >= 0 {
                        let p = c.assets.patch(c.wad, lump as usize);
                        c.draw(160, 170, &p, 1, flip);
                    }
                }
            }
        }
    }
}

pub fn draw_page(c: &mut Canvas, game: &Game) {
    c.draw_name(0, 0, &game.flow.pagename);
}

pub fn draw_pause(c: &mut Canvas, game: &Game) {
    if game.paused {
        if let Some(p) = c.patch("M_PAUSE") {
            let y = if game.automapactive { 4 } else { 4 };
            c.draw((320 - 68) / 2, y, &p, 1, false);
        }
    }
}

pub fn is_level(game: &Game) -> bool {
    game.gamestate == GameState::Level
}
