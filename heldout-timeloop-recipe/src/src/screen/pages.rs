//! Menus (chapter 10 §4), intermission (§5) and finale (§6) drawing.
use super::*;
use crate::game::finale::CAST;
use crate::game::menu::MenuId;
use crate::game::wi::{WiState, LNODES};
use crate::game::*;
use crate::tables::SFX_PISTOL;

impl Screen {
    /// M_WriteText (§4.1 "menu text").
    pub fn write_text(&mut self, wad: &Wad, fb: &mut [u8], x: i32, y: i32, s: &str) {
        let (mut cx, mut cy) = (x, y);
        for b in s.bytes() {
            if b == b'\n' {
                cx = x;
                cy += 12;
                continue;
            }
            let c = b.to_ascii_uppercase() as i32;
            if !(33..=95).contains(&c) {
                cx += 4;
                continue;
            }
            let name = format!("STCFN{:03}", c);
            let w = self.patch_width(wad, &name);
            if cx + w > SW {
                break;
            }
            self.put(wad, fb, cx, cy, &name);
            cx += w;
        }
    }

    fn draw_thermo(&mut self, wad: &Wad, fb: &mut [u8], x: i32, y: i32, width: i32, dot: i32) {
        let mut xx = x;
        self.put(wad, fb, xx, y, "M_THERML");
        xx += 8;
        for _ in 0..width {
            self.put(wad, fb, xx, y, "M_THERMM");
            xx += 8;
        }
        self.put(wad, fb, xx, y, "M_THERMR");
        self.put(wad, fb, x + 8 + dot * 8, y, "M_THERMO");
    }

    fn draw_save_load_border(&mut self, wad: &Wad, fb: &mut [u8], x: i32, y: i32) {
        self.put(wad, fb, x - 8, y + 7, "M_LSLEFT");
        let mut xx = x;
        for _ in 0..24 {
            self.put(wad, fb, xx, y + 7, "M_LSCNTR");
            xx += 8;
        }
        self.put(wad, fb, xx, y + 7, "M_LSRGHT");
    }

    /// M_Drawer: the note or question, or the menu (§4).
    pub(super) fn m_draw(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        self.inhelpscreens = false;
        let m = &game.menu;
        if m.message_to_print {
            let fh = self.font_height(&wad);
            let s = m.message_string.clone();
            let lines = s.bytes().filter(|&b| b == b'\n').count() as i32 + 1;
            let mut y = 100 - lines * fh / 2;
            let mut rest: &str = &s;
            while !rest.is_empty() {
                let (line, next) = match rest.find('\n') {
                    Some(i) => (&rest[..i], &rest[i + 1..]),
                    None => (rest, ""),
                };
                let x = 160 - font_string_width(&wad, line) / 2;
                self.write_text(&wad, fb, x, y, line);
                y += fh;
                rest = next;
            }
            return;
        }
        if !game.menuactive {
            return;
        }
        let cur = m.current;
        let def = game.m_menu_def(cur);
        match cur {
            MenuId::Main => self.put(&wad, fb, 94, 2, "M_DOOM"),
            MenuId::Episode => self.put(&wad, fb, 54, 38, "M_EPISOD"),
            MenuId::Skill => {
                self.put(&wad, fb, 96, 14, "M_NEWG");
                self.put(&wad, fb, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                self.put(&wad, fb, 108, 15, "M_OPTTTL");
                let d = if game.settings.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" };
                self.put(&wad, fb, def.x + 175, def.y + 16 * 2, d);
                let ms = if game.settings.show_messages { "M_MSGON" } else { "M_MSGOFF" };
                self.put(&wad, fb, def.x + 120, def.y + 16, ms);
                self.draw_thermo(&wad, fb, def.x, def.y + 16 * 6, 10, game.settings.mouse_sensitivity);
                self.draw_thermo(&wad, fb, def.x, def.y + 16 * 4, 9, game.settings.screenblocks - 3);
            }
            MenuId::Sound => {
                self.put(&wad, fb, 60, 38, "M_SVOL");
                self.draw_thermo(&wad, fb, def.x, def.y + 16, 16, game.snd.sfx_volume);
                self.draw_thermo(&wad, fb, def.x, def.y + 16 * 3, 16, game.snd.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                self.put(&wad, fb, 72, 28, if cur == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = def.y + 16 * i;
                    self.draw_save_load_border(&wad, fb, def.x, y);
                    let s = m.savegamestrings[i as usize].clone();
                    self.write_text(&wad, fb, def.x, y, &s);
                }
                if cur == MenuId::Save && m.save_string_enter {
                    let s = &m.savegamestrings[m.save_slot as usize];
                    let w = font_string_width(&wad, s);
                    self.write_text(&wad, fb, def.x + w, def.y + 16 * m.save_slot, "_");
                }
            }
            MenuId::Read1 | MenuId::Read2 => {
                self.inhelpscreens = true;
                let page = game.m_help_page(cur);
                self.put(&wad, fb, 0, 0, page);
            }
        }
        let mut y = def.y;
        for item in &def.items {
            if !item.name.is_empty() {
                self.put(&wad, fb, def.x, y, item.name);
            }
            y += 16;
        }
        let skull = if m.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.put(&wad, fb, def.x - 32, def.y - 5 + m.item_on * 16, skull);
    }

    // ---------------- intermission ----------------

    /// WI_drawNum: right-aligned at x; returns the new left edge.
    fn wi_draw_num(&mut self, wad: &Wad, fb: &mut [u8], mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = self.patch_width(wad, "WINUM0");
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
            x -= fw;
            self.put(wad, fb, x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg {
            x -= 8;
            self.put(wad, fb, x, y, "WIMINUS");
        }
        x
    }

    fn wi_draw_percent(&mut self, wad: &Wad, fb: &mut [u8], x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        self.put(wad, fb, x, y, "WIPCNT");
        self.wi_draw_num(wad, fb, x, y, p, -1);
    }

    fn wi_draw_time(&mut self, wad: &Wad, fb: &mut [u8], mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let cw = self.patch_width(wad, "WICOLON");
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(wad, fb, x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.put(wad, fb, x, y, "WICOLON");
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let w = self.patch_width(wad, "WISUCKS");
            self.put(wad, fb, x - w, y, "WISUCKS");
        }
    }

    fn wi_lname(&self, game: &Game, map: i32) -> String {
        if game.mode == Mode::Commercial {
            format!("CWILV{:02}", map)
        } else {
            format!("WILV{}{}", game.wminfo.epsd, map)
        }
    }

    fn wi_draw_centered(&mut self, wad: &Wad, fb: &mut [u8], y: i32, name: &str) {
        let w = self.patch_width(wad, name);
        self.put(wad, fb, (SW - w) / 2, y, name);
    }

    /// "Finished" (§5.3).
    fn wi_draw_lf(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let last = game.wminfo.last;
        if game.mode != Mode::Commercial || last < 32 {
            let name = self.wi_lname(game, last);
            self.wi_draw_centered(&wad, fb, 2, &name);
            let y = 2 + 5 * self.patch_height(&wad, &name) / 4;
            self.wi_draw_centered(&wad, fb, y, "WIF");
        } else if last == 32 {
            self.wi_draw_centered(&wad, fb, 2, "WIF");
        } else {
            crate::fatal(&format!("WI_drawLF: bad map {}", last + 1));
        }
    }

    /// "Entering" (§5.3).
    fn wi_draw_el(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        self.wi_draw_centered(&wad, fb, 2, "WIENTER");
        let name = self.wi_lname(game, game.wminfo.next);
        let y = 2 + 5 * self.patch_height(&wad, &name) / 4;
        self.wi_draw_centered(&wad, fb, y, &name);
    }

    fn wi_draw_on_lnode(&mut self, game: &Game, fb: &mut [u8], n: i32, names: &[&str]) {
        let wad = game.wad.clone();
        let e = game.wminfo.epsd as usize;
        if e > 2 || !(0..9).contains(&n) {
            return;
        }
        let (lx, ly) = LNODES[e][n as usize];
        for name in names {
            if let Some(p) = self.patch(&wad, name) {
                let left = lx - p.left;
                let top = ly - p.top;
                if left >= 0 && left + p.width < SW && top >= 0 && top + p.height < SH {
                    draw_patch_buf(fb, SH, lx, ly, &p, false);
                    return;
                }
            }
        }
    }

    fn wi_background(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let e = game.wminfo.epsd;
        let name = if game.mode == Mode::Commercial || !(0..=2).contains(&e) {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", e)
        };
        self.put(&wad, fb, 0, 0, &name);
        // animations
        for (i, a) in game.wi.anims.iter().enumerate() {
            if a.ctr >= 0 {
                let (j, k) = if e == 1 && i == 8 { (4, a.ctr) } else { (i as i32, a.ctr) };
                let n = format!("WIA{}{:02}{:02}", e, j, k);
                self.put(&wad, fb, a.x, a.y, &n);
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self, game: &Game, fb: &mut [u8]) {
        self.wi_background(game, fb);
        let w = &game.wminfo;
        if game.mode != Mode::Commercial {
            if w.epsd > 2 {
                self.wi_draw_el(game, fb);
                return;
            }
            let last = if w.last == 8 { w.next - 1 } else { w.last };
            for i in 0..=last {
                self.wi_draw_on_lnode(game, fb, i, &["WISPLAT"]);
            }
            if w.didsecret {
                self.wi_draw_on_lnode(game, fb, 8, &["WISPLAT"]);
            }
            if game.wi.snl_pointeron {
                self.wi_draw_on_lnode(game, fb, w.next, &["WIURH0", "WIURH1"]);
            }
        }
        if game.mode != Mode::Commercial || w.next != 30 {
            self.wi_draw_el(game, fb);
        }
    }

    pub(super) fn wi_draw(&mut self, game: &mut Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        match game.wi.state {
            WiState::StatCount => {
                if game.deathmatch != 0 {
                    self.wi_draw_dm(game, fb);
                } else if game.netgame {
                    self.wi_draw_ng(game, fb);
                } else {
                    let lh = 3 * self.patch_height(&wad, "WINUM0") / 2;
                    self.wi_background(game, fb);
                    self.wi_draw_lf(game, fb);
                    let w = &game.wi;
                    let (k, it, s, t, p) = (w.cnt_kills[0], w.cnt_items[0], w.cnt_secret[0], w.cnt_time, w.cnt_par);
                    self.put(&wad, fb, 50, 50, "WIOSTK");
                    self.wi_draw_percent(&wad, fb, 270, 50, k);
                    self.put(&wad, fb, 50, 50 + lh, "WIOSTI");
                    self.wi_draw_percent(&wad, fb, 270, 50 + lh, it);
                    self.put(&wad, fb, 50, 50 + 2 * lh, "WISCRT2");
                    self.wi_draw_percent(&wad, fb, 270, 50 + 2 * lh, s);
                    self.put(&wad, fb, 16, 168, "WITIME");
                    self.wi_draw_time(&wad, fb, 144, 168, t);
                    if game.wminfo.epsd < 3 {
                        self.put(&wad, fb, 176, 168, "WIPAR");
                        self.wi_draw_time(&wad, fb, 304, 168, p);
                    }
                }
            }
            WiState::ShowNextLoc => self.wi_draw_show_next_loc(game, fb),
            WiState::NoState => {
                game.wi.snl_pointeron = true;
                self.wi_draw_show_next_loc(game, fb);
            }
        }
    }

    fn wi_draw_ng(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let w = &game.wi;
        let pwidth = self.patch_width(&wad, "WIPCNT");
        self.wi_background(game, fb);
        self.wi_draw_lf(game, fb);
        let star_w = self.patch_width(&wad, "STFST01");
        let statsx = 32 + star_w / 2 + if w.dofrags { 0 } else { 32 };
        let items = if wad.check_num("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        for (k, name) in [(1, "WIOSTK"), (2, items), (3, "WIOSTS")] {
            let pw = self.patch_width(&wad, name);
            self.put(&wad, fb, statsx + k * 64 - pw, 50, name);
        }
        if w.dofrags {
            let pw = self.patch_width(&wad, "WIFRGS");
            self.put(&wad, fb, statsx + 4 * 64 - pw, 50, "WIFRGS");
        }
        let mut y = 50 + self.patch_height(&wad, "WIOSTK");
        for i in 0..4 {
            if !game.playeringame[i] {
                continue;
            }
            let mut x = statsx;
            let pn = format!("STPB{}", i);
            let pw = self.patch_width(&wad, &pn);
            self.put(&wad, fb, x - pw, y, &pn);
            if i == w.me {
                self.put(&wad, fb, x - pw, y, "STFST01");
            }
            x += 64;
            self.wi_draw_percent(&wad, fb, x - pwidth, y + 10, w.cnt_kills[i]);
            x += 64;
            self.wi_draw_percent(&wad, fb, x - pwidth, y + 10, w.cnt_items[i]);
            x += 64;
            self.wi_draw_percent(&wad, fb, x - pwidth, y + 10, w.cnt_secret[i]);
            x += 64;
            if w.dofrags {
                self.wi_draw_num(&wad, fb, x, y + 10, w.cnt_frags[i], -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let w = &game.wi;
        self.wi_background(game, fb);
        self.wi_draw_lf(game, fb);
        let tw = self.patch_width(&wad, "WIMSTT");
        self.put(&wad, fb, 269 - tw / 2, 45, "WIMSTT");
        self.put(&wad, fb, 10, 100, "WIKILRS");
        self.put(&wad, fb, 5, 50, "WIVCTMS");
        let mut x = 82;
        let mut y = 68;
        for i in 0..4 {
            if game.playeringame[i] {
                let pn = format!("STPB{}", i);
                let pw = self.patch_width(&wad, &pn);
                self.put(&wad, fb, x - pw / 2, 35, &pn);
                self.put(&wad, fb, 42 - pw / 2, y, &pn);
                if i == w.me {
                    self.put(&wad, fb, x - pw / 2, 35, "STFDEAD0");
                    self.put(&wad, fb, 42 - pw / 2, y, "STFST01");
                }
            }
            x += 40;
            y += 33;
        }
        let nw = self.patch_width(&wad, "WINUM0");
        let mut y = 78;
        for i in 0..4 {
            let mut x = 82;
            if game.playeringame[i] {
                for j in 0..4 {
                    if game.playeringame[j] {
                        self.wi_draw_num(&wad, fb, x + nw, y, w.dm_frags[i][j], 2);
                    }
                    x += 40;
                }
                self.wi_draw_num(&wad, fb, 269 + nw, y, w.dm_totals[i], 2);
            }
            y += 33;
        }
    }

    // ---------------- finale ----------------

    fn f_text_write(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        if let Some(l) = wad.check_num(&game.fi.flat) {
            let src = wad.lump(l);
            if src.len() >= 4096 {
                for y in 0..SH {
                    for x in 0..SW {
                        fb[(y * SW + x) as usize] = src[(((y & 63) << 6) + (x & 63)) as usize];
                    }
                }
            }
        }
        let (mut cx, mut cy) = (10, 10);
        let mut count = (game.fi.count - 10) / 3;
        if count < 0 {
            count = 0;
        }
        for b in game.fi.text.bytes() {
            if count == 0 {
                break;
            }
            count -= 1;
            if b == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let c = b.to_ascii_uppercase() as i32;
            if !(33..=95).contains(&c) {
                cx += 4;
                continue;
            }
            let name = format!("STCFN{:03}", c);
            let w = self.patch_width(&wad, &name);
            if cx + w > SW {
                break;
            }
            self.put(&wad, fb, cx, cy, &name);
            cx += w;
        }
    }

    /// Draw column `col` of a patch at screen column x, ignoring offsets.
    fn f_patch_col(&mut self, wad: &Wad, fb: &mut [u8], x: i32, name: &str, col: i32) {
        if let Some(p) = self.patch(wad, name) {
            if (0..p.width).contains(&col) {
                p.column(col, |r, c| {
                    if (0..SH).contains(&r) {
                        fb[(r * SW + x) as usize] = c;
                    }
                });
            }
        }
    }

    fn f_bunny_scroll(&mut self, game: &mut Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let scrolled = (320 - (game.fi.count - 230) / 2).clamp(0, 320);
        for x in 0..SW {
            if x + scrolled < 320 {
                self.f_patch_col(&wad, fb, x, "PFUB2", x + scrolled);
            } else {
                self.f_patch_col(&wad, fb, x, "PFUB1", x + scrolled - 320);
            }
        }
        if game.fi.count < 1130 {
            return;
        }
        if game.fi.count < 1180 {
            self.put(&wad, fb, (SW - 13 * 8) / 2, (SH - 8 * 8) / 2, "END0");
            game.fi.laststage = 0;
            return;
        }
        let stage = ((game.fi.count - 1180) / 5).min(6);
        if stage > game.fi.laststage {
            game.start_sound(crate::game::sound::Origin::None, SFX_PISTOL);
            game.fi.laststage = stage;
        }
        self.put(&wad, fb, (SW - 13 * 8) / 2, (SH - 8 * 8) / 2, &format!("END{}", stage));
    }

    fn f_cast_draw(&mut self, game: &Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        let back = game.info.bg.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
        self.put(&wad, fb, 0, 0, &back);
        let name = game.info.text(CAST[game.fi.castnum].1).to_string();
        let w = font_string_width(&wad, &name);
        let mut cx = 160 - w / 2;
        for b in name.bytes() {
            let c = b.to_ascii_uppercase() as i32;
            if !(33..=95).contains(&c) {
                cx += 4;
                continue;
            }
            let n = format!("STCFN{:03}", c);
            let pw = self.patch_width(&wad, &n);
            self.put(&wad, fb, cx, 180, &n);
            cx += pw;
        }
        let st = game.info.states[game.fi.caststate.max(0) as usize];
        if let Some(sd) = game.res.sprites.get(st.sprite as usize) {
            if let Some(fr) = sd.frames.get((st.frame & 0x7fff) as usize) {
                let lump = fr.lump[0];
                if let Some(p) = Patch::parse(wad.lump(lump)) {
                    draw_patch_buf(fb, SH, 160, 170, &p, fr.flip[0]);
                }
            }
        }
    }

    pub(super) fn f_draw(&mut self, game: &mut Game, fb: &mut [u8]) {
        let wad = game.wad.clone();
        match game.fi.stage {
            2 => self.f_cast_draw(game, fb),
            0 => self.f_text_write(game, fb),
            _ => match game.gameepisode {
                1 => {
                    let n = if game.m_ultimate() { "CREDIT" } else { "HELP2" };
                    self.put(&wad, fb, 0, 0, n);
                }
                2 => self.put(&wad, fb, 0, 0, "VICTORY2"),
                3 => self.f_bunny_scroll(game, fb),
                4 => self.put(&wad, fb, 0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }
}
