// Drawing of intermission and finale (spec chapter 10 §5, §6).
use crate::data::sfx;
use crate::game::*;
use crate::video::patch_dims;
use crate::wi::WiPhase;

const LNODES: [[(i32, i32); 9]; 3] = [
    [(185, 164), (148, 143), (69, 122), (209, 102), (116, 89), (166, 55), (71, 56), (135, 29), (71, 24)],
    [(254, 25), (97, 50), (188, 64), (128, 78), (214, 92), (133, 130), (208, 136), (148, 140), (235, 158)],
    [(156, 168), (48, 154), (174, 95), (265, 75), (130, 48), (279, 23), (198, 48), (140, 25), (281, 136)],
];

impl Game {
    fn dims(&self, name: &str) -> (i32, i32, i32, i32) {
        let l = self.wad.check_num_for_name(name).unwrap_or_else(|| crate::wad::fatal(&format!("W_GetNumForName: {} not found!", name)));
        patch_dims(self.wad.lump(l))
    }
    fn pdraw(&mut self, x: i32, y: i32, name: &str) {
        self.video.draw_patch(&self.wad, x, y, name);
    }

    fn lname(&self, map: i32) -> String {
        if self.gamemode == GameMode::Commercial {
            format!("CWILV{:02}", map)
        } else {
            format!("WILV{}{}", self.ui.wi.wbs.epsd, map)
        }
    }

    fn wi_slam_background(&mut self) {
        let name = if self.gamemode == GameMode::Commercial || self.ui.wi.wbs.epsd >= 3 {
            "INTERPIC".to_string()
        } else {
            format!("WIMAP{}", self.ui.wi.wbs.epsd)
        };
        self.pdraw(0, 0, &name);
    }

    fn wi_draw_animated_back(&mut self) {
        if self.gamemode == GameMode::Commercial || self.ui.wi.wbs.epsd > 2 {
            return;
        }
        let epsd = self.ui.wi.wbs.epsd;
        let anims = self.ui.wi.anims.clone();
        for (j, a) in anims.iter().enumerate() {
            if a.ctr >= 0 {
                let jj = if epsd == 1 && j == 8 { 4 } else { j };
                self.pdraw(a.x, a.y, &format!("WIA{}{:02}{:02}", epsd, jj, a.ctr));
            }
        }
    }

    fn wi_draw_lf(&mut self) {
        let last = self.ui.wi.wbs.last;
        let y = 2;
        if self.gamemode != GameMode::Commercial || last < 32 {
            let n = self.lname(last);
            let (w, h, _, _) = self.dims(&n);
            self.pdraw((320 - w) / 2, y, &n);
            let y = y + (5 * h) / 4;
            let (fw, _, _, _) = self.dims("WIF");
            self.pdraw((320 - fw) / 2, y, "WIF");
        } else if last == 32 {
            let (fw, _, _, _) = self.dims("WIF");
            self.pdraw((320 - fw) / 2, y, "WIF");
        } else {
            crate::wad::fatal(&format!("WI_drawLF: bad map {}", last));
        }
    }

    fn wi_draw_el(&mut self) {
        let next = self.ui.wi.wbs.next;
        let (w, _, _, _) = self.dims("WIENTER");
        self.pdraw((320 - w) / 2, 2, "WIENTER");
        let n = self.lname(next);
        let (lw, lh, _, _) = self.dims(&n);
        self.pdraw((320 - lw) / 2, 2 + (5 * lh) / 4, &n);
    }

    /// Right-aligned number; returns the new left x (spec 10 §5.3).
    fn wi_draw_num(&mut self, mut x: i32, y: i32, mut n: i32, mut digits: i32) -> i32 {
        let (fw, _, _, _) = self.dims("WINUM0");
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
            n = n.wrapping_neg();
        }
        if n == 1994 {
            return 0;
        }
        while digits > 0 {
            digits -= 1;
            x -= fw;
            self.pdraw(x, y, &format!("WINUM{}", (n % 10).abs()));
            n /= 10;
        }
        if neg && self.wad.check_num_for_name("WIMINUS").is_some() {
            x -= 8;
            self.pdraw(x, y, "WIMINUS");
        }
        x
    }

    fn wi_draw_percent(&mut self, x: i32, y: i32, p: i32) {
        if p < 0 {
            return;
        }
        self.pdraw(x, y, "WIPCNT");
        self.wi_draw_num(x, y, p, -1);
    }

    fn wi_draw_time(&mut self, mut x: i32, y: i32, t: i32) {
        if t < 0 {
            return;
        }
        if t <= 61 * 59 {
            let (cw, _, _, _) = self.dims("WICOLON");
            let mut div = 1;
            loop {
                let n = (t / div) % 60;
                x = self.wi_draw_num(x, y, n, 2) - cw;
                div *= 60;
                if div == 60 || t / div != 0 {
                    self.pdraw(x, y, "WICOLON");
                }
                if t / div == 0 {
                    break;
                }
            }
        } else {
            let (sw, _, _, _) = self.dims("WISUCKS");
            self.pdraw(x - sw, y, "WISUCKS");
        }
    }

    fn wi_draw_on_lnode(&mut self, n: i32, names: &[&str]) {
        let epsd = self.ui.wi.wbs.epsd as usize;
        if epsd > 2 || !(0..9).contains(&n) {
            return;
        }
        let (x, y) = LNODES[epsd][n as usize];
        for name in names {
            let (w, h, lo, to) = self.dims(name);
            let left = x - lo;
            let top = y - to;
            if left >= 0 && left + w < 320 && top >= 0 && top + h < 200 {
                self.pdraw(x, y, name);
                return;
            }
        }
    }

    fn wi_draw_show_next_loc(&mut self) {
        self.wi_slam_background();
        self.wi_draw_animated_back();
        let wbs = self.ui.wi.wbs;
        if self.gamemode != GameMode::Commercial {
            if wbs.epsd > 2 {
                self.wi_draw_el();
                return;
            }
            let last = if wbs.last == 8 { wbs.next - 1 } else { wbs.last };
            for i in 0..=last {
                self.wi_draw_on_lnode(i, &["WISPLAT"]);
            }
            if wbs.didsecret {
                self.wi_draw_on_lnode(8, &["WISPLAT"]);
            }
            if self.ui.wi.pointeron {
                self.wi_draw_on_lnode(wbs.next, &["WIURH0", "WIURH1"]);
            }
        }
        if self.gamemode != GameMode::Commercial || wbs.next != 30 {
            self.wi_draw_el();
        }
    }

    fn wi_draw_stats(&mut self) {
        let (_, nh, _, _) = self.dims("WINUM0");
        let lh = (3 * nh) / 2;
        self.wi_slam_background();
        self.wi_draw_animated_back();
        self.wi_draw_lf();
        let w = &self.ui.wi;
        let (k, i, s, t, p) = (w.cnt_kills[0], w.cnt_items[0], w.cnt_secret[0], w.cnt_time, w.cnt_par);
        self.pdraw(50, 50, "WIOSTK");
        self.wi_draw_percent(270, 50, k);
        self.pdraw(50, 50 + lh, "WIOSTI");
        self.wi_draw_percent(270, 50 + lh, i);
        self.pdraw(50, 50 + 2 * lh, "WISCRT2");
        self.wi_draw_percent(270, 50 + 2 * lh, s);
        self.pdraw(16, 168, "WITIME");
        self.wi_draw_time(144, 168, t);
        if self.ui.wi.wbs.epsd < 3 {
            self.pdraw(176, 168, "WIPAR");
            self.wi_draw_time(304, 168, p);
        }
    }

    fn wi_draw_netgame_stats(&mut self) {
        let (pw, _, _, _) = self.dims("WIPCNT");
        let (starw, _, _, _) = self.dims("STFST01");
        self.wi_slam_background();
        self.wi_draw_animated_back();
        self.wi_draw_lf();
        let dofrags = self.ui.wi.dofrags != 0;
        let sx = 32 + starw / 2 + if dofrags { 0 } else { 32 };
        let items = if self.wad.check_num_for_name("WIOBJ").is_some() { "WIOBJ" } else { "WIOSTI" };
        let (kw, kh, _, _) = self.dims("WIOSTK");
        self.pdraw(sx + 64 - kw, 50, "WIOSTK");
        let (iw, _, _, _) = self.dims(items);
        self.pdraw(sx + 128 - iw, 50, items);
        let (scw, _, _, _) = self.dims("WIOSTS");
        self.pdraw(sx + 192 - scw, 50, "WIOSTS");
        if dofrags {
            let (fw, _, _, _) = self.dims("WIFRGS");
            self.pdraw(sx + 256 - fw, 50, "WIFRGS");
        }
        let mut y = 50 + kh;
        for i in 0..4 {
            if !self.playeringame[i] {
                continue;
            }
            let pn = format!("STPB{}", i);
            let (pbw, _, _, _) = self.dims(&pn);
            self.pdraw(sx - pbw, y, &pn);
            if i == self.ui.wi.me {
                self.pdraw(sx - pbw, y, "STFST01");
            }
            let w = &self.ui.wi;
            let (k, it, s, f) = (w.cnt_kills[i], w.cnt_items[i], w.cnt_secret[i], w.cnt_frags[i]);
            self.wi_draw_percent(sx + 64 - pw, y + 10, k);
            self.wi_draw_percent(sx + 128 - pw, y + 10, it);
            self.wi_draw_percent(sx + 192 - pw, y + 10, s);
            if dofrags {
                self.wi_draw_num(sx + 256, y + 10, f, -1);
            }
            y += 33;
        }
    }

    fn wi_draw_dm_stats(&mut self) {
        self.wi_slam_background();
        self.wi_draw_animated_back();
        self.wi_draw_lf();
        let (tw, _, _, _) = self.dims("WIMSTT");
        self.pdraw(269 - tw / 2, 45, "WIMSTT");
        self.pdraw(10, 100, "WIKILRS");
        self.pdraw(5, 50, "WIVCTMS");
        let mut x = 82;
        let mut y = 68;
        for i in 0..4 {
            if self.playeringame[i] {
                let pn = format!("STPB{}", i);
                let (pbw, _, _, _) = self.dims(&pn);
                self.pdraw(x - pbw / 2, 35, &pn);
                self.pdraw(42 - pbw / 2, y, &pn);
                if i == self.ui.wi.me {
                    self.pdraw(x - pbw / 2, 35, "STFDEAD0");
                    self.pdraw(42 - pbw / 2, y, "STFST01");
                }
            }
            x += 40;
            y += 33;
        }
        let (w, _, _, _) = self.dims("WINUM0");
        let mut y = 78;
        for i in 0..4 {
            let mut x = 82;
            if self.playeringame[i] {
                for j in 0..4 {
                    if self.playeringame[j] {
                        let v = self.ui.wi.dm_frags[i][j];
                        self.wi_draw_num(x + w, y, v, 2);
                    }
                    x += 40;
                }
                let v = self.ui.wi.dm_totals[i];
                self.wi_draw_num(269 + w, y, v, 2);
            }
            y += 33;
        }
    }

    pub fn wi_drawer(&mut self) {
        match self.ui.wi.phase {
            WiPhase::StatCount => {
                if self.deathmatch != 0 {
                    self.wi_draw_dm_stats();
                } else if self.netgame {
                    self.wi_draw_netgame_stats();
                } else {
                    self.wi_draw_stats();
                }
            }
            WiPhase::ShowNextLoc => self.wi_draw_show_next_loc(),
            WiPhase::NoState => {
                self.ui.wi.pointeron = true;
                self.wi_draw_show_next_loc();
            }
        }
    }

    // ---------------------------------------------------------------------------------------------
    // Finale

    fn f_text_write(&mut self) {
        let flatname = self.ui.fin.flat.clone();
        let flat = match self.wad.check_num_for_name(&flatname) {
            Some(l) => self.wad.lump(l).to_vec(),
            None => crate::wad::fatal(&format!("W_GetNumForName: {} not found!", flatname)),
        };
        self.video.fill_flat(&flat, 0, 0, 320, 200);
        let mut cx = 10;
        let mut cy = 10;
        let text: Vec<u8> = self.ui.fin.text.bytes().collect();
        let mut count = (self.ui.fin.count - 10) / 3;
        if count < 0 {
            count = 0;
        }
        let mut idx = 0;
        while count > 0 {
            count -= 1;
            let Some(&c) = text.get(idx) else { break };
            idx += 1;
            if c == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let c = c.to_ascii_uppercase() as i32 - 33;
            if !(0..63).contains(&c) {
                cx += 4;
                continue;
            }
            let name = format!("STCFN{:03}", c + 33);
            let (w, _, _, _) = self.dims(&name);
            if cx + w > 320 {
                break;
            }
            self.pdraw(cx, cy, &name);
            cx += w;
        }
    }

    fn f_draw_patch_col(&mut self, x: usize, name: &str, col: i32) {
        let l = self.wad.get_num_for_name(name);
        let p = self.wad.lump(l);
        let mut ofs = crate::wad::rd_i32(p, 8 + 4 * col as usize) as usize;
        loop {
            let Some(&top) = p.get(ofs) else { break };
            if top == 0xff {
                break;
            }
            let len = p.get(ofs + 1).copied().unwrap_or(0) as usize;
            for k in 0..len {
                let y = top as usize + k;
                if y < 200 {
                    self.video.screen[y * 320 + x] = p.get(ofs + 3 + k).copied().unwrap_or(0);
                }
            }
            ofs += len + 4;
        }
    }

    fn f_bunny_scroll(&mut self) {
        let count = self.ui.fin.count;
        let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            if x + scrolled < 320 {
                self.f_draw_patch_col(x as usize, "PFUB2", x + scrolled);
            } else {
                self.f_draw_patch_col(x as usize, "PFUB1", x + scrolled - 320);
            }
        }
        if count < 1130 {
            return;
        }
        if count < 1180 {
            self.pdraw(108, 68, "END0");
            self.ui.fin.laststage = 0;
            return;
        }
        let stage = ((count - 1180) / 5).min(6);
        if stage > self.ui.fin.laststage {
            self.start_sound(crate::sound::SoundOrigin::None, sfx::PISTOL);
            self.ui.fin.laststage = stage;
        }
        self.pdraw(108, 68, &format!("END{}", stage));
    }

    fn f_cast_drawer(&mut self) {
        let back = self.ui.fin_flat_override("BGCASTCALL").unwrap_or_else(|| "BOSSBACK".to_string());
        self.pdraw(0, 0, &back);
        let name = self.text_by_key(crate::finale::CAST_ORDER[self.ui.fin.cast_num].0);
        // width
        let mut width = 0;
        for ch in name.bytes() {
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if !(0..63).contains(&c) {
                width += 4;
                continue;
            }
            width += self.dims(&format!("STCFN{:03}", c + 33)).0;
        }
        let mut cx = 160 - width / 2;
        for ch in name.bytes() {
            let c = ch.to_ascii_uppercase() as i32 - 33;
            if !(0..63).contains(&c) {
                cx += 4;
                continue;
            }
            let n = format!("STCFN{:03}", c + 33);
            let w = self.dims(&n).0;
            self.pdraw(cx, 180, &n);
            cx += w;
        }
        let st = &self.states[self.ui.fin.cast_state as usize];
        let sd = &self.gfx.sprites[st.sprite as usize];
        let fr = &sd.frames[(st.frame & crate::info::FF_FRAMEMASK) as usize];
        let lump = self.gfx.firstspritelump + fr.lump[0] as usize;
        let flip = fr.flip[0];
        self.video.draw_patch_lump(&self.wad, 160, 170, lump, flip);
    }

    pub fn f_drawer(&mut self) {
        match self.ui.fin.stage {
            2 => self.f_cast_drawer(),
            0 => self.f_text_write(),
            _ => match self.gameepisode {
                1 => {
                    let n = if self.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" };
                    self.pdraw(0, 0, n);
                }
                2 => self.pdraw(0, 0, "VICTORY2"),
                3 => self.f_bunny_scroll(),
                4 => self.pdraw(0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }
}
