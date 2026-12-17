// Screen composition (spec 09 §1, §13, §14; spec 10 §0, §1, §2)
use crate::defs::*;
use crate::game::Game;
use crate::render::Renderer;
use crate::wad::{rd16, rd32};

pub struct Patch { pub data: Vec<u8> }

impl Patch {
    fn w(&self) -> i32 { rd16(&self.data, 0) }
    fn h(&self) -> i32 { rd16(&self.data, 2) }
    fn lo(&self) -> i32 { rd16(&self.data, 4) }
    fn to(&self) -> i32 { rd16(&self.data, 6) }
}

/// V_DrawPatch into a 320-wide buffer
pub fn draw_patch(buf: &mut [u8], x: i32, y: i32, p: &Patch) {
    let d = &p.data;
    let y = y - p.to();
    let x = x - p.lo();
    let w = p.w();
    let h = p.h();
    let rows = (buf.len() / 320) as i32;
    if x < 0 || x + w > 320 || y < 0 || y + h > rows.max(200) {
        crate::fatal(&format!("Bad V_DrawPatch x={} y={}", x, y));
    }
    for col in 0..w {
        let mut c = rd32(d, 8 + 4 * col as usize) as usize;
        loop {
            if c >= d.len() { break; }
            let top = d[c];
            if top == 0xff { break; }
            let len = d.get(c + 1).copied().unwrap_or(0) as usize;
            let mut dest = ((y + top as i32) as usize) * 320 + (x + col) as usize;
            for k in 0..len {
                let s = c + 3 + k;
                if dest < buf.len() { buf[dest] = if s < d.len() { d[s] } else { 0 }; }
                dest += 320;
            }
            c += len + 4;
        }
    }
}

pub struct Video {
    pub screen: Vec<u8>,
    pub r: Renderer,
    playpal: Vec<u8>,
    pub palette: usize,
    st_bg: Vec<u8>, // 320 x 200 buffer, bar in rows 0..32
    back: Vec<u8>,  // border background, 320 x 200
    // patches
    font: Vec<Option<Patch>>,
    font_height: i32,
    sbar: Option<Patch>, sbarl: Option<Patch>, sbarr: Option<Patch>,
    tallnum: Vec<Patch>, shortnum: Vec<Patch>, tallpercent: Patch, minus: Option<Patch>,
    armsbg: Patch, arms: Vec<[Patch; 2]>, faces: Vec<Patch>, keys: Vec<Patch>, faceback: Option<Patch>,
    brdr: Vec<Patch>,
    border_flat: Vec<u8>,
    // display state
    pub setblocks: i32, pub detail: i32,
    oldgamestate: i32,
    st_firsttime: bool, arms_old: [i32; 6], face_old: i32, keys_old: [i32; 3],
    borderdrawcount: i32,
    viewactivestate: bool,
    menuactivestate: bool,
    fullscreen: bool,
    back_filled: bool,
}

/// what the 2D parts of a picture depend on (captured by the game thread)
#[derive(Clone, Default)]
pub struct UiSnap {
    pub gs: i32, pub gametic_nonzero: bool, pub wipe: bool,
    pub automapactive: bool, pub menuactive: bool, pub automap_hides_view: bool, pub netgame: bool, pub deathmatch: bool,
    pub st_reset: bool,
    pub readyammo: i32, pub ammo: [i32; 4], pub maxammo: [i32; 4], pub health: i32, pub armorpoints: i32, pub weaponowned: [bool; 9],
    pub damagecount: i32, pub bonuscount: i32, pub strength: i32, pub ironfeet: i32,
    pub faceindex: i32, pub keyboxes: [i32; 3], pub fragscount: i32,
    pub message: Option<String>,
}

impl UiSnap {
    /// D_Display's melt decision and draws happen here, in game order
    pub fn capture(&mut self, g: &mut Game, wipegamestate: &mut i32) {
        let gs = gs_num(g.gamestate);
        self.wipe = gs != *wipegamestate || g.wipe_pending;
        g.wipe_pending = false;
        *wipegamestate = gs;
        self.gs = gs;
        self.gametic_nonzero = g.gametic != 0;
        self.automapactive = g.automapactive;
        self.menuactive = g.menuactive;
        self.automap_hides_view = g.automap_hides_view;
        self.netgame = g.netgame;
        self.deathmatch = g.deathmatch != 0;
        self.st_reset = std::mem::replace(&mut g.st.firsttime, false);
        let p = &g.players[g.consoleplayer];
        let am = g.weaponinfo[p.readyweapon as usize].ammo;
        self.readyammo = if am == AM_NOAMMO { 1994 } else { p.ammo[am as usize] };
        self.ammo = p.ammo; self.maxammo = p.maxammo; self.health = p.health; self.armorpoints = p.armorpoints;
        self.weaponowned = p.weaponowned;
        self.damagecount = p.damagecount; self.bonuscount = p.bonuscount;
        self.strength = p.powers[PW_STRENGTH]; self.ironfeet = p.powers[PW_IRONFEET];
        self.faceindex = g.st.faceindex; self.keyboxes = g.st.keyboxes; self.fragscount = g.st.fragscount;
        self.message = if g.hud.message_on { g.hud.message.clone() } else { None };
        if self.wipe {
            for _ in 0..320 { g.m_random(); }
        }
    }
}

pub fn gs_num(g: GameState) -> i32 {
    match g { GameState::Level => 0, GameState::Intermission => 1, GameState::Finale => 2, GameState::DemoScreen => 3 }
}

impl Video {
    pub fn new(g: &Game, res: std::sync::Arc<crate::render::Res>, setblocks: i32, detail: i32) -> Video {
        let lp = |name: &str| -> Patch { Patch { data: g.wad.lump_by_name(name).to_vec() } };
        let lpo = |name: &str| -> Option<Patch> { let i = g.wad.check_num(name); if i < 0 { None } else { Some(Patch { data: g.wad.lump(i as usize).to_vec() }) } };
        let mut font = Vec::new();
        for c in 33..=95 { font.push(lpo(&format!("STCFN{:03}", c))); }
        let font_height = font[0].as_ref().map(|p| p.h()).unwrap_or(7);
        let tallnum = (0..10).map(|i| lp(&format!("STTNUM{}", i))).collect();
        let shortnum = (0..10).map(|i| lp(&format!("STYSNUM{}", i))).collect();
        let arms = (0..6).map(|i| [lp(&format!("STGNUM{}", i + 2)), lp(&format!("STYSNUM{}", i + 2))]).collect();
        let mut faces = Vec::new();
        for i in 0..5 {
            for j in 0..3 { faces.push(lp(&format!("STFST{}{}", i, j))); }
            faces.push(lp(&format!("STFTR{}0", i)));
            faces.push(lp(&format!("STFTL{}0", i)));
            faces.push(lp(&format!("STFOUCH{}", i)));
            faces.push(lp(&format!("STFEVL{}", i)));
            faces.push(lp(&format!("STFKILL{}", i)));
        }
        faces.push(lp("STFGOD0"));
        faces.push(lp("STFDEAD0"));
        let keys = (0..6).map(|i| lp(&format!("STKEYS{}", i))).collect();
        let brdr = ["BRDR_T", "BRDR_B", "BRDR_L", "BRDR_R", "BRDR_TL", "BRDR_TR", "BRDR_BL", "BRDR_BR"].iter().map(|n| lp(n)).collect();
        let flatname = if g.commercial { "GRNROCK" } else { "FLOOR7_2" };
        let mut border_flat = g.wad.lump_by_name(flatname).to_vec();
        border_flat.resize(4096, 0);
        let mut v = Video {
            screen: vec![0; 64000],
            r: Renderer::new(res),
            playpal: g.wad.lump_by_name("PLAYPAL").to_vec(),
            palette: 0,
            st_bg: vec![0; 64000],
            back: vec![0; 64000],
            font, font_height,
            sbar: lpo("STBAR"), sbarl: lpo("STMBARL"), sbarr: lpo("STMBARR"),
            tallnum, shortnum, tallpercent: lp("STTPRCNT"), minus: lpo("STTMINUS"),
            armsbg: lp("STARMS"), arms, faces, keys, faceback: lpo(&format!("STFB{}", g.consoleplayer)),
            brdr, border_flat,
            setblocks, detail,
            oldgamestate: -1, st_firsttime: false, arms_old: [-1; 6], face_old: -1, keys_old: [-1; 3], borderdrawcount: 3, viewactivestate: false, menuactivestate: false,
            fullscreen: false, back_filled: false,
        };
        if v.playpal.len() < 14 * 768 { v.playpal.resize(14 * 768, 0); }
        v.r.set_view_size(setblocks, detail);
        if std::env::var("DOOMDBG_VIEW").is_ok() { v.r.debug_checks(); }
        v
    }

    /// R_FillBackScreen
    fn fill_back_screen(&mut self) {
        let r = &self.r;
        if r.scaledviewwidth == 320 { return; }
        for y in 0..168usize {
            for x in 0..320usize {
                self.back[y * 320 + x] = self.border_flat[((y & 63) << 6) + (x & 63)];
            }
        }
        let (vx, vy, sw, vh) = (r.viewwindowx, r.viewwindowy, r.scaledviewwidth, r.viewheight);
        let mut x = 0;
        while x < sw { draw_patch(&mut self.back, vx + x, vy - 8, &self.brdr[0]); x += 8; }
        x = 0;
        while x < sw { draw_patch(&mut self.back, vx + x, vy + vh, &self.brdr[1]); x += 8; }
        let mut y = 0;
        while y < vh { draw_patch(&mut self.back, vx - 8, vy + y, &self.brdr[2]); y += 8; }
        y = 0;
        while y < vh { draw_patch(&mut self.back, vx + sw, vy + y, &self.brdr[3]); y += 8; }
        draw_patch(&mut self.back, vx - 8, vy - 8, &self.brdr[4]);
        draw_patch(&mut self.back, vx + sw, vy - 8, &self.brdr[5]);
        draw_patch(&mut self.back, vx - 8, vy + vh, &self.brdr[6]);
        draw_patch(&mut self.back, vx + sw, vy + vh, &self.brdr[7]);
        self.back_filled = true;
    }

    fn video_erase(&mut self, ofs: usize, count: usize) {
        let end = (ofs + count).min(64000);
        if ofs < end { self.screen[ofs..end].copy_from_slice(&self.back[ofs..end]); }
    }

    /// R_DrawViewBorder
    fn draw_view_border(&mut self) {
        let r = &self.r;
        if r.scaledviewwidth == 320 { return; }
        let top = ((200 - 32) - r.viewheight) / 2;
        let side = (320 - r.scaledviewwidth) / 2;
        let vh = r.viewheight;
        self.video_erase(0, (top * 320 + side) as usize);
        let ofs = ((vh + top) * 320 - side) as usize;
        self.video_erase(ofs, (top * 320 + side) as usize);
        let mut ofs = (top * 320 + 320 - side) as usize;
        let side2 = (side << 1) as usize;
        for _ in 1..vh {
            self.video_erase(ofs, side2);
            ofs += 320;
        }
    }

    /// erase the rows behind the message and chat lines (HU_Erase)
    fn hu_erase(&mut self) {
        let (vx, vy, vw, vh) = (self.r.viewwindowx, self.r.viewwindowy, self.r.viewwidth, self.r.viewheight);
        if vx == 0 { return; }
        let lh = self.font_height + 1;
        for line_y in [0, self.font_height + 1] {
            for y in line_y..line_y + lh {
                let yoff = (y * 320) as usize;
                if y < vy || y >= vy + vh {
                    self.video_erase(yoff, 320);
                } else {
                    self.video_erase(yoff, vx as usize);
                    self.video_erase(yoff + (vx + vw) as usize, vx as usize);
                }
            }
        }
    }

    fn draw_text_line(&mut self, x0: i32, y: i32, text: &str) {
        let mut x = x0;
        for (n, ch) in text.bytes().enumerate() {
            if n >= 80 { break; }
            let c = ch.to_ascii_uppercase();
            if c != b' ' && (b'!'..=b'_').contains(&c) {
                if let Some(p) = &self.font[(c - b'!') as usize] {
                    let w = p.w();
                    if x + w > 320 { break; }
                    draw_patch(&mut self.screen, x, y, p);
                    x += w;
                } else {
                    crate::fatal("missing font graphic");
                }
            } else {
                x += 4;
                if x >= 320 { break; }
            }
        }
    }

    // ---------------- status bar ----------------
    fn copy_rect_bg(&mut self, x: i32, y: i32, w: i32, h: i32) {
        // from the bar background (rows 0..32) to the screen at y
        for row in 0..h {
            let sy = y - 168 + row;
            let dy = y + row;
            if sy < 0 || dy >= 200 || x < 0 || x + w > 320 { continue; }
            let s = (sy * 320 + x) as usize;
            let d = (dy * 320 + x) as usize;
            self.screen[d..d + w as usize].copy_from_slice(&self.st_bg[s..s + w as usize]);
        }
    }

    fn draw_num(&mut self, x0: i32, y: i32, numdigits: i32, num: i32, tall: bool) {
        let (w, h) = { let p = if tall { &self.tallnum[0] } else { &self.shortnum[0] }; (p.w(), p.h()) };
        let mut num = num;
        let neg = num < 0;
        if neg {
            if numdigits == 2 && num < -9 { num = -9; } else if numdigits == 3 && num < -99 { num = -99; }
            num = -num;
        }
        let x = x0 - numdigits * w;
        self.copy_rect_bg(x, y, w * numdigits, h);
        if num == 1994 { return; }
        let mut x = x0;
        let digits = if tall { &self.tallnum } else { &self.shortnum };
        if num == 0 { draw_patch(&mut self.screen, x - w, y, &digits[0]); }
        let mut nd = numdigits;
        while num != 0 && nd > 0 {
            nd -= 1;
            x -= w;
            draw_patch(&mut self.screen, x, y, &digits[(num % 10) as usize]);
            num /= 10;
        }
        if neg {
            if let Some(m) = &self.minus { draw_patch(&mut self.screen, x - 8, y, m); }
        }
    }

    fn update_multicon(&mut self, on: bool, refresh: bool, x: i32, y: i32, old: &mut i32, new: i32, which: u8) {
        if on && (*old != new || refresh) && new != -1 {
            if *old != -1 {
                let p = self.icon(which, *old);
                let (px, py, pw, ph) = (x - p.lo(), y - p.to(), p.w(), p.h());
                self.copy_rect_bg(px, py, pw, ph);
            }
            let p = self.icon(which, new) as *const Patch;
            // SAFETY: patch storage isn't modified while drawing
            draw_patch(&mut self.screen, x, y, unsafe { &*p });
            *old = new;
        }
    }

    fn icon(&self, which: u8, i: i32) -> &Patch {
        match which {
            0..=5 => &self.arms[which as usize][i as usize],
            6 => &self.faces[i as usize],
            _ => &self.keys[i as usize],
        }
    }

    fn st_drawer(&mut self, ui: &UiSnap, fullscreen: bool, refresh: bool) {
        let statusbaron = !fullscreen || ui.automapactive;
        if ui.st_reset {
            self.st_firsttime = true;
            self.arms_old = [-1; 6];
            self.face_old = -1;
            self.keys_old = [-1; 3];
        }
        if refresh { self.st_firsttime = true; }
        // palette
        let mut cnt = ui.damagecount;
        if ui.strength != 0 {
            let bzc = 12 - (ui.strength >> 6);
            if bzc > cnt { cnt = bzc; }
        }
        let palette = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if ui.bonuscount != 0 {
            ((ui.bonuscount + 7) >> 3).min(3) + 9
        } else if ui.ironfeet > 4 * 32 || ui.ironfeet & 8 != 0 { 13 } else { 0 };
        self.palette = palette as usize;

        let refresh = self.st_firsttime;
        if refresh {
            self.st_firsttime = false;
            if statusbaron {
                if let Some(sb) = &self.sbar { draw_patch(&mut self.st_bg, 0, 0, sb); } else {
                    if let Some(l) = &self.sbarl { draw_patch(&mut self.st_bg, 0, 0, l); }
                    if let Some(r) = &self.sbarr { draw_patch(&mut self.st_bg, 104, 0, r); }
                }
                if ui.netgame { if let Some(fb) = &self.faceback { draw_patch(&mut self.st_bg, 143, 0, fb); } }
                self.screen[168 * 320..].copy_from_slice(&self.st_bg[0..32 * 320]);
            }
        }
        let armson = statusbaron && !ui.deathmatch;
        let fragson = ui.deathmatch && statusbaron;
        if statusbaron {
            self.draw_num(44, 171, 3, ui.readyammo, true);
            const AY: [i32; 4] = [173, 179, 191, 185];
            for i in 0..4 {
                self.draw_num(288, AY[i], 3, ui.ammo[i], false);
                self.draw_num(314, AY[i], 3, ui.maxammo[i], false);
            }
            if refresh { let pc = &self.tallpercent as *const Patch; draw_patch(&mut self.screen, 90, 171, unsafe { &*pc }); }
            self.draw_num(90, 171, 3, ui.health, true);
            if refresh { let pc = &self.tallpercent as *const Patch; draw_patch(&mut self.screen, 221, 171, unsafe { &*pc }); }
            self.draw_num(221, 171, 3, ui.armorpoints, true);
            if refresh && !ui.deathmatch {
                let pc = &self.armsbg as *const Patch;
                draw_patch(&mut self.screen, 104, 168, unsafe { &*pc });
            }
        }
        for i in 0..6 {
            let mut old = self.arms_old[i];
            self.update_multicon(armson, refresh, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, &mut old, ui.weaponowned[i + 1] as i32, i as u8);
            self.arms_old[i] = old;
        }
        let mut old = self.face_old;
        self.update_multicon(statusbaron, refresh, 143, 168, &mut old, ui.faceindex, 6);
        self.face_old = old;
        for i in 0..3 {
            let mut old = self.keys_old[i];
            self.update_multicon(statusbaron, refresh, 239, 171 + 10 * i as i32, &mut old, ui.keyboxes[i], 7);
            self.keys_old[i] = old;
        }
        if fragson { self.draw_num(138, 171, 2, ui.fragscount, true); }
    }

    /// D_Display without the melt draws (made by the game thread). `view` draws the 3D view onto the screen.
    #[inline(never)]
    pub fn compose(&mut self, ui: &UiSnap, view: impl FnOnce(&mut Renderer, &mut [u8])) {
        let gs = ui.gs;
        let level = gs == 0 && ui.gametic_nonzero;
        let small = self.r.scaledviewwidth != 320;
        if level && !ui.automapactive && small && self.back_filled { self.hu_erase(); }
        if level {
            let mut redrawsbar = ui.wipe;
            if self.r.viewheight != 200 && self.fullscreen { redrawsbar = true; }
            let fs = self.r.viewheight == 200;
            self.st_drawer(ui, fs, redrawsbar);
            self.fullscreen = fs;
        }
        if level && !ui.automapactive {
            view(&mut self.r, &mut self.screen);
        }
        if level {
            if let Some(m) = &ui.message { self.draw_text_line(0, 0, m); }
        }
        if gs != self.oldgamestate && gs != 0 { self.palette = 0; }
        if gs == 0 && self.oldgamestate != 0 {
            self.viewactivestate = false;
            self.fill_back_screen();
        }
        if gs == 0 && !ui.automapactive && small {
            if ui.menuactive || self.menuactivestate || !self.viewactivestate { self.borderdrawcount = 3; }
            if self.borderdrawcount > 0 {
                self.draw_view_border();
                self.borderdrawcount -= 1;
            }
        }
        self.menuactivestate = ui.menuactive;
        self.viewactivestate = !ui.automap_hides_view;
        self.oldgamestate = gs;
    }

    pub fn palette_rgb(&self) -> [u8; 768] {
        let mut out = [0u8; 768];
        let pal = &self.playpal[self.palette * 768..self.palette * 768 + 768];
        for i in 0..768 { out[i] = crate::tables::GAMMA0[pal[i] as usize] & 0xfc; }
        out
    }

    pub fn rgb_frame(&self, out: &mut Vec<u8>) {
        let pal = self.palette_rgb();
        let mut lut = [0u32; 256];
        for i in 0..256 { lut[i] = u32::from_le_bytes([pal[i * 3], pal[i * 3 + 1], pal[i * 3 + 2], 0]); }
        rgb_convert(&self.screen, &lut, out);
    }
}

/// palette numbers -> 24-bit RGB using overlapping 4-byte stores
/// palette numbers -> 24-bit RGB
pub fn rgb_convert(src: &[u8], lut: &[u32; 256], out: &mut Vec<u8>) {
    let n = src.len();
    out.clear();
    out.reserve(n * 3 + 64);
    #[cfg(target_arch = "x86_64")]
    {
        if n % 64 == 0 && std::arch::is_x86_feature_detected!("avx512vbmi") && std::arch::is_x86_feature_detected!("avx512bw") {
            let mut tab = [[0u8; 256]; 3];
            for i in 0..256 { for c in 0..3 { tab[c][i] = (lut[i] >> (8 * c)) as u8; } }
            unsafe { rgb_avx512(src, &tab, out.as_mut_ptr()); out.set_len(n * 3); }
            return;
        }
    }
    unsafe {
        let o = out.as_mut_ptr() as *mut u32;
        let s = src.as_ptr() as *const u32;
        for i in 0..n / 4 {
            let q = s.add(i).read_unaligned();
            let a = *lut.get_unchecked((q & 255) as usize);
            let b = *lut.get_unchecked(((q >> 8) & 255) as usize);
            let c = *lut.get_unchecked(((q >> 16) & 255) as usize);
            let d = *lut.get_unchecked((q >> 24) as usize);
            o.add(i * 3).write_unaligned(a | (b << 24));
            o.add(i * 3 + 1).write_unaligned((b >> 8) | (c << 16));
            o.add(i * 3 + 2).write_unaligned((c >> 16) | (d << 8));
        }
        out.set_len(n * 3);
    }
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx512f,avx512bw,avx512vbmi")]
unsafe fn rgb_avx512(src: &[u8], tab: &[[u8; 256]; 3], out: *mut u8) {
    use std::arch::x86_64::*;
    let ld = |p: *const u8| _mm512_loadu_si512(p as *const _);
    let t: [[__m512i; 4]; 3] = [
        [ld(tab[0].as_ptr()), ld(tab[0].as_ptr().add(64)), ld(tab[0].as_ptr().add(128)), ld(tab[0].as_ptr().add(192))],
        [ld(tab[1].as_ptr()), ld(tab[1].as_ptr().add(64)), ld(tab[1].as_ptr().add(128)), ld(tab[1].as_ptr().add(192))],
        [ld(tab[2].as_ptr()), ld(tab[2].as_ptr().add(64)), ld(tab[2].as_ptr().add(128)), ld(tab[2].as_ptr().add(192))],
    ];
    // interleave indices: output chunk k, byte j -> pixel (64k+j)/3, channel (64k+j)%3
    let mut i1 = [[0u8; 64]; 3];
    let mut i2 = [[0u8; 64]; 3];
    for k in 0..3 {
        for j in 0..64 {
            let p = 64 * k + j;
            let px = (p / 3) as u8;
            match p % 3 {
                0 => { i1[k][j] = px; i2[k][j] = j as u8; }
                1 => { i1[k][j] = 64 + px; i2[k][j] = j as u8; }
                _ => { i1[k][j] = 0; i2[k][j] = 64 + px; }
            }
        }
    }
    let i1v = [ld(i1[0].as_ptr()), ld(i1[1].as_ptr()), ld(i1[2].as_ptr())];
    let i2v = [ld(i2[0].as_ptr()), ld(i2[1].as_ptr()), ld(i2[2].as_ptr())];
    let n = src.len() / 64;
    for b in 0..n {
        let idx = ld(src.as_ptr().add(b * 64));
        let m = _mm512_movepi8_mask(idx);
        let mut ch = [_mm512_setzero_si512(); 3];
        for c in 0..3 {
            let lo = _mm512_permutex2var_epi8(t[c][0], idx, t[c][1]);
            let hi = _mm512_permutex2var_epi8(t[c][2], idx, t[c][3]);
            ch[c] = _mm512_mask_blend_epi8(m, lo, hi);
        }
        let o = out.add(b * 192);
        for k in 0..3 {
            let rg = _mm512_permutex2var_epi8(ch[0], i1v[k], ch[1]);
            let v = _mm512_permutex2var_epi8(rg, i2v[k], ch[2]);
            _mm512_storeu_si512(o.add(64 * k) as *mut _, v);
        }
    }
}
