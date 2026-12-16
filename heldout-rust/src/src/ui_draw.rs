// Drawers for intermission, finale and title pages (spec ch10 §10.5–10.7)
use crate::defs::*;
use crate::display::Display;
use crate::game::*;
use crate::info::*;
use crate::v_video::*;
use crate::wi::*;
use std::rc::Rc;

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

impl Display {
    pub fn patch(&mut self, g: &Game, name: &str) -> Rc<Vec<u8>> {
        if let Some(p) = self.patches.get(name) { return p.clone(); }
        let n = g.wad.check_num(name);
        let p = Rc::new(if n < 0 { vec![] } else { g.wad.lump(n as usize).to_vec() });
        self.patches.insert(name.to_string(), p.clone());
        p
    }

    pub fn dp(&mut self, g: &Game, x: i32, y: i32, name: &str) {
        let p = self.patch(g, name);
        draw_patch(&mut self.r.screens[0], x, y, &p);
    }

    // ---------------- title pages ----------------
    pub fn page_drawer(&mut self, g: &Game) {
        let name = g.pagename.clone();
        if !name.is_empty() { self.dp(g, 0, 0, &name); }
    }

    // ---------------- intermission ----------------
    fn wi_num(&mut self, g: &Game, mut x: i32, y: i32, n: i32, digits: i32) -> i32 {
        let fw = patch_w(&self.patch(g, "WINUM0"));
        let mut n = n;
        let mut digits = digits;
        if digits < 0 {
            if n == 0 { digits = 1; } else {
                digits = 0;
                let mut t = n.abs();
                while t != 0 { t /= 10; digits += 1; }
            }
        }
        let neg = n < 0;
        if neg { n = -n; }
        if n == 1994 { return 0; }
        for _ in 0..digits {
            x -= fw;
            self.dp(g, x, y, &format!("WINUM{}", n % 10));
            n /= 10;
        }
        if neg { x -= 8; self.dp(g, x, y, "WIMINUS"); }
        x
    }

    fn wi_percent(&mut self, g: &Game, x: i32, y: i32, p: i32) {
        if p < 0 { return; }
        self.dp(g, x, y, "WIPCNT");
        self.wi_num(g, x, y, p, -1);
    }

    fn wi_time(&mut self, g: &Game, mut x: i32, y: i32, t: i32) {
        if t < 0 { return; }
        if t <= 61 * 59 {
            let colw = patch_w(&self.patch(g, "WICOLON"));
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_num(g, x, y, n, 2) - colw;
                div *= 60;
                if div == 60 || t / div != 0 { self.dp(g, x, y, "WICOLON"); }
                if t / div == 0 { break; }
            }
        } else {
            let w = patch_w(&self.patch(g, "WISUCKS"));
            self.dp(g, x - w, y, "WISUCKS");
        }
    }

    fn lname(&self, g: &Game, map: i32) -> String {
        if g.gamemode == GameMode::Commercial { format!("CWILV{:02}", map) } else { format!("WILV{}{}", g.wi.wbs.epsd, map) }
    }

    fn wi_draw_lf(&mut self, g: &Game) {
        let n = self.lname(g, g.wi.wbs.last);
        let p = self.patch(g, &n);
        self.dp(g, (320 - patch_w(&p)) / 2, 2, &n);
        let f = self.patch(g, "WIF");
        self.dp(g, (320 - patch_w(&f)) / 2, 2 + (5 * patch_h(&p)) / 4, "WIF");
    }

    fn wi_draw_el(&mut self, g: &Game) {
        let e = self.patch(g, "WIENTER");
        self.dp(g, (320 - patch_w(&e)) / 2, 2, "WIENTER");
        let n = self.lname(g, g.wi.wbs.next);
        let p = self.patch(g, &n);
        self.dp(g, (320 - patch_w(&p)) / 2, 2 + (5 * patch_h(&p)) / 4, &n);
    }

    fn wi_load_bg(&mut self, g: &Game) {
        let name = if g.gamemode == GameMode::Commercial || (g.gamemode == GameMode::Retail && g.wi.wbs.epsd == 3) {
            "INTERPIC".to_string()
        } else { format!("WIMAP{}", g.wi.wbs.epsd) };
        let p = self.patch(g, &name);
        draw_patch(&mut self.r.screens[1], 0, 0, &p);
    }

    fn wi_slam_and_anims(&mut self, g: &Game) {
        let (a, b) = self.r.screens.split_at_mut(1);
        a[0].copy_from_slice(&b[0]);
        if g.gamemode != GameMode::Commercial && g.wi.wbs.epsd <= 2 {
            let e = g.wi.wbs.epsd;
            for (i, an) in g.wi.anims.iter().enumerate() {
                if an.ctr >= 0 {
                    // episode 1 anim 8 reuses anim 4's frames
                    let (ai, fr) = if e == 1 && i == 8 { (4, an.ctr) } else { (i, an.ctr) };
                    let name = format!("WIA{}{:02}{:02}", e, ai, fr);
                    self.dp(g, an.loc.0, an.loc.1, &name);
                }
            }
        }
    }

    fn wi_on_lnode(&mut self, g: &Game, n: i32, names: &[&str]) {
        let (x, y) = LNODES[g.wi.wbs.epsd.clamp(0, 2) as usize][n.clamp(0, 8) as usize];
        for nm in names {
            let p = self.patch(g, nm);
            let left = x - patch_left(&p);
            let top = y - patch_top(&p);
            let right = left + patch_w(&p);
            let bottom = top + patch_h(&p);
            if left >= 0 && right < 320 && top >= 0 && bottom < 200 {
                self.dp(g, x, y, nm);
                return;
            }
        }
    }

    pub fn wi_drawer(&mut self, g: &Game) {
        if self.wi_serial != g.wi.start_serial {
            self.wi_serial = g.wi.start_serial;
            self.wi_load_bg(g);
        }
        match g.wi.state {
            WI_STATCOUNT => {
                if g.deathmatch != 0 { self.wi_draw_dm(g); }
                else if g.netgame { self.wi_draw_ng(g); }
                else { self.wi_draw_sp(g); }
            }
            WI_SHOWNEXTLOC => self.wi_draw_snl(g, g.wi.snl_pointeron),
            _ => self.wi_draw_snl(g, true),
        }
    }

    fn wi_draw_snl(&mut self, g: &Game, pointeron: bool) {
        self.wi_slam_and_anims(g);
        let w = &g.wi.wbs;
        if g.gamemode != GameMode::Commercial {
            if w.epsd > 2 { self.wi_draw_el(g); return; }
            let last = if w.last == 8 { w.next - 1 } else { w.last };
            for i in 0..=last { self.wi_on_lnode(g, i, &["WISPLAT"]); }
            if w.didsecret { self.wi_on_lnode(g, 8, &["WISPLAT"]); }
            if pointeron { self.wi_on_lnode(g, w.next, &["WIURH0", "WIURH1"]); }
        }
        if g.gamemode != GameMode::Commercial || w.next != 30 { self.wi_draw_el(g); }
    }

    fn wi_draw_sp(&mut self, g: &Game) {
        self.wi_slam_and_anims(g);
        self.wi_draw_lf(g);
        let lh = (3 * patch_h(&self.patch(g, "WINUM0"))) / 2;
        let wi = &g.wi;
        self.dp(g, 50, 50, "WIOSTK");
        self.wi_percent(g, 270, 50, wi.cnt_kills[0]);
        self.dp(g, 50, 50 + lh, "WIOSTI");
        self.wi_percent(g, 270, 50 + lh, wi.cnt_items[0]);
        self.dp(g, 50, 50 + 2 * lh, "WISCRT2");
        self.wi_percent(g, 270, 50 + 2 * lh, wi.cnt_secret[0]);
        self.dp(g, 16, 168, "WITIME");
        self.wi_time(g, 144, 168, wi.cnt_time);
        if wi.wbs.epsd < 3 {
            self.dp(g, 176, 168, "WIPAR");
            self.wi_time(g, 304, 168, wi.cnt_par);
        }
    }

    fn wi_draw_ng(&mut self, g: &Game) {
        self.wi_slam_and_anims(g);
        self.wi_draw_lf(g);
        let wi = &g.wi;
        let star_w = patch_w(&self.patch(g, "STFST01"));
        let statsx = 32 + star_w / 2 + if wi.dofrags == 0 { 32 } else { 0 };
        let hdr = [("WIOSTK", 64), ("WIOSTI", 128), ("WIOSTS", 192)];
        for (n, off) in hdr {
            let w = patch_w(&self.patch(g, n));
            self.dp(g, statsx + off - w, 50, n);
        }
        if wi.dofrags != 0 {
            let w = patch_w(&self.patch(g, "WIFRGS"));
            self.dp(g, statsx + 256 - w, 50, "WIFRGS");
        }
        let mut y = 50 + patch_h(&self.patch(g, "WIOSTK"));
        let pw = patch_w(&self.patch(g, "WIPCNT"));
        for i in 0..MAXPLAYERS {
            if !g.playeringame[i] { continue; }
            let pb = format!("STPB{}", i);
            let w = patch_w(&self.patch(g, &pb));
            self.dp(g, statsx - w, y, &pb);
            if i == wi.me { self.dp(g, statsx - w, y, "STFST01"); }
            self.wi_percent(g, statsx + 64 - pw, y + 10, wi.cnt_kills[i]);
            self.wi_percent(g, statsx + 128 - pw, y + 10, wi.cnt_items[i]);
            self.wi_percent(g, statsx + 192 - pw, y + 10, wi.cnt_secret[i]);
            if wi.dofrags != 0 { self.wi_num(g, statsx + 256, y + 10, wi.cnt_frags[i], -1); }
            y += 33;
        }
    }

    fn wi_draw_dm(&mut self, g: &Game) {
        self.wi_slam_and_anims(g);
        self.wi_draw_lf(g);
        let wi = &g.wi;
        let w = patch_w(&self.patch(g, "WIMSTT"));
        self.dp(g, 269 - w / 2, 45, "WIMSTT");
        self.dp(g, 10, 100, "WIKILRS");
        self.dp(g, 5, 50, "WIVCTMS");
        for i in 0..MAXPLAYERS {
            let x = 82 + 40 * i as i32;
            let y = 68 + 33 * i as i32;
            if g.playeringame[i] {
                let pb = format!("STPB{}", i);
                let pw = patch_w(&self.patch(g, &pb));
                self.dp(g, x - pw / 2, 35, &pb);
                self.dp(g, 42 - pw / 2, y, &pb);
                if i == wi.me {
                    self.dp(g, x - pw / 2, 35, "STFDEAD0");
                    self.dp(g, 42 - pw / 2, y, "STFST01");
                }
            }
        }
        let nw = patch_w(&self.patch(g, "WINUM0"));
        let mut y = 78;
        for i in 0..MAXPLAYERS {
            if g.playeringame[i] {
                let mut x = 82;
                for j in 0..MAXPLAYERS {
                    if g.playeringame[j] { self.wi_num(g, x + nw, y, wi.dm_frags[i][j], 2); }
                    x += 40;
                }
                self.wi_num(g, 269 + nw, y, wi.dm_totals[i], 2);
            }
            y += 33;
        }
    }

    // ---------------- finale ----------------
    pub fn f_drawer(&mut self, g: &Game) {
        match g.fin.stage {
            2 => self.f_cast_drawer(g),
            0 => self.f_text_write(g),
            _ => match g.gameepisode {
                1 => { let n = if g.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" }; self.dp(g, 0, 0, n); }
                2 => self.dp(g, 0, 0, "VICTORY2"),
                3 => self.f_bunny_scroll(g),
                _ => self.dp(g, 0, 0, "ENDPIC"),
            },
        }
    }

    fn font_glyph(&mut self, g: &Game, c: u8) -> Rc<Vec<u8>> {
        self.patch(g, &format!("STCFN{:03}", c))
    }

    fn f_text_write(&mut self, g: &Game) {
        let n = g.wad.check_num(&g.fin.flat);
        if n >= 0 {
            let flat = g.wad.lump(n as usize);
            let scr = &mut self.r.screens[0];
            for y in 0..200 {
                for x in 0..320 { scr[y * 320 + x] = flat.get((y & 63) * 64 + (x & 63)).copied().unwrap_or(0); }
            }
        }
        let mut cx = 10;
        let mut cy = 10;
        let mut count = (g.fin.count - 10) / 3;
        if count < 0 { count = 0; }
        for &ch in g.fin.text.as_bytes() {
            if count <= 0 { break; }
            count -= 1;
            if ch == 0 { break; }
            if ch == b'\n' { cx = 10; cy += 11; continue; }
            let c = ch.to_ascii_uppercase() as i32 - b'!' as i32;
            if c < 0 || c > 63 { cx += 4; continue; }
            if c >= 63 { cx += 4; continue; }
            let gl = self.font_glyph(g, (c + 33) as u8);
            let w = patch_w(&gl);
            if cx + w > 320 { break; }
            draw_patch(&mut self.r.screens[0], cx, cy, &gl);
            cx += w;
        }
    }

    fn f_bunny_scroll(&mut self, g: &Game) {
        let p1 = self.patch(g, "PFUB2");
        let p2 = self.patch(g, "PFUB1");
        let fc = g.fin.count;
        let scrolled = (320 - (fc - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (p, col) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
            draw_raw_column(&mut self.r.screens[0], x, p, col);
        }
        if fc < 1130 { return; }
        if fc < 1180 {
            self.dp(g, (320 - 13 * 8) / 2, (200 - 8 * 8) / 2, "END0");
            self.bunny_laststage = 0;
            return;
        }
        let mut stage = (fc - 1180) / 5;
        if stage > 6 { stage = 6; }
        if stage > self.bunny_laststage { self.pending_pistol = true; self.bunny_laststage = stage; }
        self.dp(g, (320 - 13 * 8) / 2, (200 - 8 * 8) / 2, &format!("END{}", stage));
    }

    fn f_cast_drawer(&mut self, g: &Game) {
        self.dp(g, 0, 0, "BOSSBACK");
        let name = g.text(crate::finale::CASTORDER[g.fin.castnum.min(16)].0);
        // F_CastPrint
        let mut width = 0;
        for ch in name.bytes() {
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if c < 0 || c > 63 || c >= 63 { width += 4; continue; }
            width += patch_w(&self.font_glyph(g, (c + 33) as u8));
        }
        let mut cx = 160 - width / 2;
        for ch in name.bytes() {
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if c < 0 || c > 63 || c >= 63 { cx += 4; continue; }
            let gl = self.font_glyph(g, (c + 33) as u8);
            draw_patch(&mut self.r.screens[0], cx, 180, &gl);
            cx += patch_w(&gl);
        }
        let st = &g.states[g.fin.caststate as usize];
        if let Some(sd) = g.gfx.sprites.get(st.sprite as usize) {
            if let Some(fr) = sd.frames.get((st.frame & 0x7fff) as usize) {
                let lump = (fr.lump[0] + g.gfx.firstspritelump) as usize;
                let p = g.wad.lump(lump).to_vec();
                if fr.flip[0] { draw_patch_flipped(&mut self.r.screens[0], 160, 170, &p); }
                else { draw_patch(&mut self.r.screens[0], 160, 170, &p); }
            }
        }
    }
}

impl Display {
    pub fn m_string_width(&mut self, g: &Game, s: &str) -> i32 {
        let mut w = 0;
        for ch in s.bytes() {
            let c = ch.to_ascii_uppercase();
            if (b'!'..=b'_').contains(&c) { w += patch_w(&self.font_glyph(g, c)); } else { w += 4; }
        }
        w
    }

    pub fn m_write_text(&mut self, g: &Game, x: i32, y: i32, s: &str) {
        let (mut cx, mut cy) = (x, y);
        for ch in s.bytes() {
            if ch == b'\n' { cx = x; cy += 12; continue; }
            let c = ch.to_ascii_uppercase();
            if !(b'!'..=b'_').contains(&c) { cx += 4; continue; }
            let gl = self.font_glyph(g, c);
            let w = patch_w(&gl);
            if cx + w > 320 { break; }
            draw_patch(&mut self.r.screens[0], cx, cy, &gl);
            cx += w;
        }
    }

    fn m_thermo(&mut self, g: &Game, x: i32, y: i32, width: i32, dot: i32) {
        self.dp(g, x, y, "M_THERML");
        for k in 0..width { self.dp(g, x + 8 + 8 * k, y, "M_THERMM"); }
        self.dp(g, x + 8 + 8 * width, y, "M_THERMR");
        self.dp(g, x + 8 + 8 * dot, y, "M_THERMO");
    }

    pub fn m_drawer(&mut self, g: &mut Game) {
        g.mn.inhelpscreens = false;
        if g.mn.message_to_print {
            let s = g.mn.message_string.clone();
            let h = patch_h(&self.font_glyph(g, b'!'));
            let lines: Vec<&str> = s.split('\n').collect();
            let mut y = 100 - (h * lines.len() as i32) / 2;
            for l in lines {
                let w = self.m_string_width(g, l);
                self.m_write_text(g, 160 - w / 2, y, l);
                y += h;
            }
            return;
        }
        if !g.menuactive { return; }
        let cur = g.mn.current;
        use crate::menu::MenuId;
        match cur {
            MenuId::Main => self.dp(g, 94, 2, "M_DOOM"),
            MenuId::Episode => self.dp(g, 54, 38, "M_EPISOD"),
            MenuId::NewGame => { self.dp(g, 96, 14, "M_NEWG"); self.dp(g, 54, 38, "M_SKILL"); }
            MenuId::Options => {
                self.dp(g, 108, 15, "M_OPTTTL");
                self.dp(g, 235, 69, if g.mn.detail_level == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                self.dp(g, 180, 53, if g.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                self.m_thermo(g, 60, 133, 10, g.mn.mouse_sensitivity);
                self.m_thermo(g, 60, 101, 9, g.mn.screen_size);
            }
            MenuId::Sound => {
                self.dp(g, 60, 38, "M_SVOL");
                self.m_thermo(g, 80, 80, 16, g.mn.sfx_volume);
                self.m_thermo(g, 80, 112, 16, g.mn.music_volume);
            }
            MenuId::Read1 => {
                g.mn.inhelpscreens = true;
                self.dp(g, 0, 0, if g.gamemode == GameMode::Commercial { "HELP" } else { "HELP1" });
            }
            MenuId::Read2 => {
                g.mn.inhelpscreens = true;
                let n = if g.gamemode == GameMode::Retail || g.gamemode == GameMode::Commercial { "CREDIT" } else { "HELP2" };
                self.dp(g, 0, 0, n);
            }
            MenuId::Load | MenuId::Save => {
                self.dp(g, 72, 28, if cur == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i;
                    self.dp(g, 80 - 8, y + 7, "M_LSLEFT");
                    for k in 0..24 { self.dp(g, 80 + 8 * k, y + 7, "M_LSCNTR"); }
                    self.dp(g, 80 + 192, y + 7, "M_LSRGHT");
                    let t = g.mn.save_strings[i as usize].clone();
                    self.m_write_text(g, 80, y, &t);
                }
            }
        }
        let m = g.mn.menu(cur).clone();
        for (i, item) in m.items.iter().enumerate() {
            if !item.name.is_empty() { self.dp(g, m.x, m.y + 16 * i as i32, item.name); }
        }
        let skull = if g.mn.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.dp(g, m.x - 32, m.y - 5 + 16 * g.mn.item_on as i32, skull);
    }
}

fn draw_raw_column(scr: &mut [u8], x: i32, p: &[u8], col: i32) {
    if p.len() < 8 || col < 0 || col >= patch_w(p) { return; }
    let o = 8 + 4 * col as usize;
    let mut ofs = u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]]) as usize;
    while ofs < p.len() && p[ofs] != 0xFF {
        let td = p[ofs] as i32;
        let len = p[ofs + 1] as i32;
        for k in 0..len {
            let y = td + k;
            if y < 200 { scr[(y * 320 + x) as usize] = p.get(ofs + 3 + k as usize).copied().unwrap_or(0); }
        }
        ofs += len as usize + 4;
    }
}

#[allow(dead_code)]
fn _unused(_: &[i32]) { let _ = (sfx_pistol, ANG90); }
