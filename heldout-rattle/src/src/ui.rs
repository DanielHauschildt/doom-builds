// Status bar, messages, the order of drawing, the screen melt (chapter 10 §0-§2, §7).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;

const ST_Y: usize = 168;
const ST_FACESTRIDE: i32 = 8;
const ST_TURNOFFSET: i32 = 3;
const ST_OUCHOFFSET: i32 = 5;
const ST_EVILGRINOFFSET: i32 = 6;
const ST_RAMPAGEOFFSET: i32 = 7;
const ST_GODFACE: i32 = 40;
const ST_DEADFACE: i32 = 41;
const HU_MSGTIMEOUT: i32 = 140;

pub struct UiState {
    pub palette: i32,
    pub usegamma: i32,
    pub st_palette: i32,
    // status bar
    pub st_bg: Vec<u8>, // 320 x 32 empty bar
    pub st_firsttime: bool,
    pub st_statusbaron: bool,
    pub st_faceindex: i32,
    pub st_facecount: i32,
    pub st_priority: i32,
    pub st_lastattackdown: i32,
    pub st_oldhealth: i32,
    pub st_oldweaponsowned: [bool; NUMWEAPONS],
    pub st_randomnumber: i32,
    pub st_keyboxes: [i32; 3],
    pub st_fragscount: i32,
    pub st_faceback: i32, // player number at program start
    pub old_face: i32,
    pub old_keys: [i32; 3],
    pub old_arms: [i32; 6],
    pub old_armsbg: i32,
    pub fullscreen: bool,
    // messages
    pub message_on: bool,
    pub message_counter: i32,
    pub message_nottobefuckedwith: bool,
    pub message_dontfuckwithme: bool,
    pub message_text: String,
    pub show_messages: bool,
    pub title_text: String,
    pub chat_on: bool,
    pub chat_text: String,
    // display state
    pub wipegamestate: i32,
    pub oldgamestate: i32,
    pub viewactivestate: bool,
    pub menuactivestate: bool,
    pub inhelpscreens: bool,
    pub inhelpscreensstate: bool,
    pub help_gone_count: i32,
    pub wipe_y: Vec<i32>,
    pub wipe_start: Vec<u8>,
    pub wipe_end: Vec<u8>,
    pub font: Vec<i32>, // lump numbers for chars 33..95
}

impl UiState {
    pub fn new() -> UiState {
        UiState {
            palette: 0,
            usegamma: 0,
            st_palette: -1,
            st_bg: Vec::new(),
            st_firsttime: true,
            st_statusbaron: true,
            st_faceindex: 0,
            st_facecount: 0,
            st_priority: 0,
            st_lastattackdown: -1,
            st_oldhealth: -1,
            st_oldweaponsowned: [false; NUMWEAPONS],
            st_randomnumber: 0,
            st_keyboxes: [-1; 3],
            st_fragscount: 0,
            st_faceback: 0,
            old_face: -1,
            old_keys: [-1; 3],
            old_arms: [-1; 6],
            old_armsbg: -1,
            fullscreen: false,
            message_on: false,
            message_counter: 0,
            message_nottobefuckedwith: false,
            message_dontfuckwithme: false,
            message_text: String::new(),
            show_messages: true,
            title_text: String::new(),
            chat_on: false,
            chat_text: String::new(),
            wipegamestate: GS_DEMOSCREEN,
            oldgamestate: -1,
            viewactivestate: false,
            menuactivestate: false,
            inhelpscreens: false,
            inhelpscreensstate: false,
            help_gone_count: 0,
            wipe_y: Vec::new(),
            wipe_start: Vec::new(),
            wipe_end: Vec::new(),
            font: Vec::new(),
        }
    }
}

fn rd16(d: &[u8], p: usize) -> i32 {
    if p + 1 >= d.len() {
        return 0;
    }
    ((d[p] as u16) | ((d[p + 1] as u16) << 8)) as i16 as i32
}

impl Game {
    pub fn ui_init(&mut self) {
        self.ui.font = Vec::new();
        for c in 33..96 {
            let n = format!("STCFN{:03}", c);
            self.ui.font.push(self.wad.get_num_for_name(&n) as i32);
        }
        self.ui.st_faceback = self.consoleplayer as i32;
    }

    pub fn font_height(&self) -> i32 {
        rd16(self.wad.lump(self.ui.font[0] as usize), 2)
    }

    fn lump_wh(&self, lump: usize) -> (i32, i32, i32, i32) {
        let d = self.wad.lump(lump);
        (rd16(d, 0), rd16(d, 2), rd16(d, 4), rd16(d, 6))
    }

    pub fn text_width(&self, s: &str) -> i32 {
        let mut w = 0;
        for c in s.bytes() {
            let c = c.to_ascii_uppercase();
            if c >= 33 && c <= 95 {
                w += self.lump_wh(self.ui.font[(c - 33) as usize] as usize).0;
            } else {
                w += 4;
            }
        }
        w
    }

    /// Draws a line of text as the message and chat lines do (§2.1).
    pub fn draw_text_line(&mut self, x: i32, y: i32, s: &str, cursor: bool) {
        let mut x = x;
        let mut n = 0;
        for c in s.bytes() {
            if n >= 80 {
                break;
            }
            n += 1;
            let c = c.to_ascii_uppercase();
            if c != b' ' && c >= 33 && c <= 95 {
                let l = self.ui.font[(c - 33) as usize] as usize;
                let w = self.lump_wh(l).0;
                if x + w > 320 {
                    break;
                }
                self.draw_patch(x, y, l, false);
                x += w;
            } else {
                x += 4;
                if x >= 320 {
                    break;
                }
            }
        }
        if cursor {
            let l = self.ui.font[(b'_' - 33) as usize] as usize;
            if x + self.lump_wh(l).0 <= 320 {
                self.draw_patch(x, y, l, false);
            }
        }
    }

    /// Menu and finale-style text with line breaks (§4.1).
    pub fn draw_menu_text(&mut self, x: i32, y: i32, s: &str, lineh: i32) {
        let mut cx = x;
        let mut cy = y;
        for c in s.bytes() {
            if c == b'\n' {
                cx = x;
                cy += lineh;
                continue;
            }
            let c = c.to_ascii_uppercase();
            if c < 33 || c > 95 {
                cx += 4;
                continue;
            }
            let l = self.ui.font[(c - 33) as usize] as usize;
            let w = self.lump_wh(l).0;
            if cx + w > 320 {
                break;
            }
            self.draw_patch(cx, cy, l, false);
            cx += w;
        }
    }

    // ---------------- status bar ----------------

    pub fn st_start(&mut self) {
        // the body of the local player was created
        self.ui.st_firsttime = true;
        self.ui.st_palette = -1;
        self.set_palette(0);
        self.ui.st_faceindex = 0;
        self.ui.st_oldhealth = -1;
        let cp = self.consoleplayer;
        self.ui.st_oldweaponsowned = self.players[cp].weaponowned;
        self.ui.st_keyboxes = [-1; 3];
        self.ui.old_face = -1;
        self.ui.old_keys = [-1; 3];
        // weapon numbers drawn since the body was created: none yet
        self.ui.old_arms = [-1; 6];
    }

    fn calc_pain_offset(&self, health: i32) -> i32 {
        let h = if health > 100 { 100 } else { health };
        ST_FACESTRIDE * (((100 - h) * 5) / 101)
    }

    pub fn st_ticker(&mut self) {
        self.ui.st_randomnumber = self.rng.m();
        let cp = self.consoleplayer;
        let p = self.players[cp].clone();
        for i in 0..3 {
            self.ui.st_keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.ui.st_keyboxes[i] = (i + 3) as i32;
            }
        }
        // face
        let u = &mut self.ui;
        if u.st_priority < 10 && p.health == 0 {
            u.st_priority = 9;
            u.st_faceindex = ST_DEADFACE;
            u.st_facecount = 1;
        }
        if u.st_priority < 9 && p.bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..NUMWEAPONS {
                if u.st_oldweaponsowned[i] != p.weaponowned[i] {
                    doevilgrin = true;
                    u.st_oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if doevilgrin {
                u.st_priority = 8;
                u.st_facecount = 70;
                u.st_faceindex = 0; // set below
                let po = self.calc_pain_offset(p.health);
                self.ui.st_faceindex = po + ST_EVILGRINOFFSET;
            }
        }
        let po = self.calc_pain_offset(p.health);
        let oldhealth = self.ui.st_oldhealth;
        if self.ui.st_priority < 8 && p.damagecount != 0 && p.attacker >= 0 && p.attacker != p.mo {
            self.ui.st_priority = 7;
            if p.health - oldhealth > 20 {
                self.ui.st_facecount = 35;
                self.ui.st_faceindex = po + ST_OUCHOFFSET;
            } else {
                let mo = self.mobjs[p.mo.max(0) as usize];
                let at = self.mobjs[p.attacker as usize];
                let badguyangle = point_to_angle2(mo.x, mo.y, at.x, at.y);
                let (diffang, i) = if badguyangle > mo.angle {
                    let d = badguyangle.wrapping_sub(mo.angle);
                    (d, d > ANG180)
                } else {
                    let d = mo.angle.wrapping_sub(badguyangle);
                    (d, d <= ANG180)
                };
                self.ui.st_facecount = 35;
                self.ui.st_faceindex = po;
                if diffang < ANG45 {
                    self.ui.st_faceindex += ST_RAMPAGEOFFSET;
                } else if i {
                    self.ui.st_faceindex += ST_TURNOFFSET;
                } else {
                    self.ui.st_faceindex += ST_TURNOFFSET + 1;
                }
            }
        }
        let u = &mut self.ui;
        if u.st_priority < 7 && p.damagecount != 0 {
            if p.health - oldhealth > 20 {
                u.st_priority = 7;
                u.st_facecount = 35;
                u.st_faceindex = po + ST_OUCHOFFSET;
            } else {
                u.st_priority = 6;
                u.st_facecount = 35;
                u.st_faceindex = po + ST_RAMPAGEOFFSET;
            }
        }
        if u.st_priority < 6 {
            if p.attackdown {
                if u.st_lastattackdown == -1 {
                    u.st_lastattackdown = 70;
                } else {
                    u.st_lastattackdown -= 1;
                    if u.st_lastattackdown == 0 {
                        u.st_priority = 5;
                        u.st_faceindex = po + ST_RAMPAGEOFFSET;
                        u.st_facecount = 1;
                        u.st_lastattackdown = 1;
                    }
                }
            } else {
                u.st_lastattackdown = -1;
            }
        }
        if u.st_priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            u.st_priority = 4;
            u.st_faceindex = ST_GODFACE;
            u.st_facecount = 1;
        }
        if u.st_facecount == 0 {
            u.st_faceindex = po + (u.st_randomnumber % 3);
            u.st_facecount = 17;
            u.st_priority = 0;
        }
        u.st_facecount -= 1;
        // frags
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if i != cp {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        self.ui.st_fragscount = f;
        self.ui.st_oldhealth = p.health;
    }

    pub fn set_palette(&mut self, n: i32) {
        self.ui.palette = n;
    }

    fn st_do_palette_stuff(&mut self) {
        let cp = self.consoleplayer;
        let p = &self.players[cp];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let palette = if cnt != 0 {
            let mut pal = (cnt + 7) >> 3;
            if pal >= 8 {
                pal = 7;
            }
            if self.gameversion == EXE_CHEX {
                13
            } else {
                pal + 1
            }
        } else if p.bonuscount != 0 {
            let mut pal = (p.bonuscount + 7) >> 3;
            if pal >= 4 {
                pal = 3;
            }
            pal + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if palette != self.ui.st_palette {
            self.ui.st_palette = palette;
            self.set_palette(palette);
        }
    }

    fn st_copy_bg(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if self.ui.st_bg.len() != 320 * 32 {
            return;
        }
        for yy in y.max(ST_Y as i32)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                let s = ((yy - ST_Y as i32) * 320 + xx) as usize;
                self.r.screen[(yy * 320 + xx) as usize] = self.ui.st_bg[s];
            }
        }
    }

    fn st_draw_num(&mut self, x: i32, y: i32, digits: i32, num: i32, big: bool) {
        let prefix = if big { "STTNUM" } else { "STYSNUM" };
        let l0 = self.wad.get_num_for_name(&format!("{}0", prefix));
        let (w, h, _, _) = self.lump_wh(l0);
        let mut num = num;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let x0 = x - digits * w;
        self.st_copy_bg(x0, y, w * digits, h);
        if num == 1994 {
            return;
        }
        let mut xx = x;
        if num == 0 {
            self.draw_patch(xx - w, y, l0, false);
        }
        let mut d = digits;
        while num != 0 && d > 0 {
            d -= 1;
            xx -= w;
            let l = self.wad.get_num_for_name(&format!("{}{}", prefix, num % 10));
            self.draw_patch(xx, y, l, false);
            num /= 10;
        }
        if neg {
            let m = self.wad.check_num_for_name("STTMINUS");
            if m >= 0 {
                self.draw_patch(xx - 8, y, m as usize, false);
            }
        }
    }

    fn face_lump(&self, idx: i32) -> usize {
        let name = if idx == ST_GODFACE {
            "STFGOD0".to_string()
        } else if idx == ST_DEADFACE {
            "STFDEAD0".to_string()
        } else {
            let pain = idx / ST_FACESTRIDE;
            match idx % ST_FACESTRIDE {
                0 | 1 | 2 => format!("STFST{}{}", pain, idx % ST_FACESTRIDE),
                3 => format!("STFTR{}0", pain),
                4 => format!("STFTL{}0", pain),
                5 => format!("STFOUCH{}", pain),
                6 => format!("STFEVL{}", pain),
                _ => format!("STFKILL{}", pain),
            }
        };
        self.wad.get_num_for_name(&name)
    }

    fn st_mult_icon(&mut self, x: i32, y: i32, old: i32, new: i32, lump_of: &dyn Fn(&Game, i32) -> usize, refresh: bool) -> i32 {
        if self.ui.st_statusbaron && (old != new || refresh) && new != -1 {
            if old != -1 {
                let ol = lump_of(self, old);
                let (w, h, lo, to) = self.lump_wh(ol);
                self.st_copy_bg(x - lo, y - to, w, h);
            }
            let nl = lump_of(self, new);
            self.draw_patch(x, y, nl, false);
            return new;
        }
        old
    }

    fn st_draw_widgets(&mut self, refresh: bool) {
        let cp = self.consoleplayer;
        let p = self.players[cp].clone();
        let on = self.ui.st_statusbaron;
        let armson = on && self.deathmatch == 0;
        let fragson = self.deathmatch != 0 && on;
        if on {
            let ammo = self.weaponinfo[p.readyweapon as usize].ammo;
            let v = if ammo == AM_NOAMMO { 1994 } else { p.ammo[ammo as usize] };
            self.st_draw_num(44, 171, 3, v, true);
            for i in 0..4 {
                let ys = [173, 179, 191, 185];
                self.st_draw_num(288, ys[i], 3, p.ammo[i], false);
                self.st_draw_num(314, ys[i], 3, p.maxammo[i], false);
            }
            if refresh {
                self.draw_patch_name(90, 171, "STTPRCNT");
            }
            self.st_draw_num(90, 171, 3, p.health, true);
            if refresh {
                self.draw_patch_name(221, 171, "STTPRCNT");
            }
            self.st_draw_num(221, 171, 3, p.armorpoints, true);
            // arms background
            let val = if self.deathmatch == 0 { 1 } else { 0 };
            if self.ui.old_armsbg != val || refresh {
                let l = self.wad.get_num_for_name("STARMS");
                if val != 0 {
                    self.draw_patch(104, 168, l, false);
                } else {
                    let (w, h, lo, to) = self.lump_wh(l);
                    self.st_copy_bg(104 - lo, 168 - to, w, h);
                }
                self.ui.old_armsbg = val;
            }
        }
        if armson {
            for i in 0..6 {
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                let new = if p.weaponowned[i + 1] { 1 } else { 0 };
                let old = self.ui.old_arms[i];
                let f = move |g: &Game, v: i32| -> usize {
                    let name = if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                    g.wad.get_num_for_name(&name)
                };
                self.ui.old_arms[i] = self.st_mult_icon(x, y, old, new, &f, refresh);
            }
        }
        let face = self.ui.st_faceindex;
        let old = self.ui.old_face;
        let ff = |g: &Game, v: i32| -> usize { g.face_lump(v) };
        self.ui.old_face = self.st_mult_icon(143, 168, old, face, &ff, refresh);
        for i in 0..3 {
            let ys = [171, 181, 191];
            let new = self.ui.st_keyboxes[i];
            let old = self.ui.old_keys[i];
            let kf = |g: &Game, v: i32| -> usize { g.wad.get_num_for_name(&format!("STKEYS{}", v)) };
            self.ui.old_keys[i] = self.st_mult_icon(239, ys[i], old, new, &kf, refresh);
        }
        if fragson {
            let f = self.ui.st_fragscount;
            self.st_draw_num(138, 171, 2, f, true);
        }
    }

    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.ui.st_statusbaron = !fullscreen || self.automapactive;
        self.ui.st_firsttime = self.ui.st_firsttime || refresh;
        self.st_do_palette_stuff();
        if self.ui.st_firsttime {
            self.ui.st_firsttime = false;
            if self.ui.st_statusbaron {
                // build the empty bar
                let saved: Vec<u8> = self.r.screen[ST_Y * 320..].to_vec();
                if self.wad.check_num_for_name("STBAR") >= 0 {
                    self.draw_patch_name(0, 168, "STBAR");
                } else {
                    self.draw_patch_name(0, 168, "STMBARL");
                    self.draw_patch_name(104, 168, "STMBARR");
                }
                if self.netgame {
                    let n = format!("STFB{}", self.ui.st_faceback);
                    self.draw_patch_name(143, 168, &n);
                }
                self.ui.st_bg = self.r.screen[ST_Y * 320..].to_vec();
                let _ = saved;
            }
            self.st_draw_widgets(true);
        } else {
            self.st_draw_widgets(false);
        }
    }

    // ---------------- messages ----------------

    pub fn hu_start(&mut self) {
        self.ui.message_on = false;
        self.ui.message_dontfuckwithme = false;
        self.ui.message_nottobefuckedwith = false;
        self.ui.chat_on = false;
        self.ui.chat_text.clear();
        self.ui.message_text.clear();
        let cp = self.consoleplayer;
        self.players[cp].message = -1;
        let e = self.gameepisode;
        let m = self.gamemap;
        self.ui.title_text = if self.gamemode == COMMERCIAL {
            if m >= 1 && m <= 32 {
                let base = match self.gamemission {
                    MISSION_PLUTONIA => T_TITLE_PLUTONIA_MAP01,
                    MISSION_TNT => T_TITLE_TNT_MAP01,
                    _ => T_TITLE_MAP01,
                };
                self.text(base + (m - 1) as usize)
            } else {
                String::new()
            }
        } else if e >= 1 && e <= 4 && m >= 1 && m <= 9 {
            self.text(T_TITLE_E1M1 + ((e - 1) * 9 + m - 1) as usize)
        } else if e == 5 {
            self.text(T_TITLE_EPISODE_5)
        } else {
            String::new()
        };
    }

    pub fn hu_ticker(&mut self) {
        if self.ui.message_counter != 0 {
            self.ui.message_counter -= 1;
            if self.ui.message_counter == 0 {
                self.ui.message_on = false;
                self.ui.message_nottobefuckedwith = false;
            }
        }
        let cp = self.consoleplayer;
        if self.ui.show_messages || self.ui.message_dontfuckwithme {
            let m = self.players[cp].message;
            if m != -1 && (!self.ui.message_nottobefuckedwith || self.ui.message_dontfuckwithme) {
                let t = if m == -2 { self.players[cp].message_str.clone() } else { self.text(m as usize) };
                self.ui.message_text = t;
                self.players[cp].message = -1;
                self.ui.message_on = true;
                self.ui.message_counter = HU_MSGTIMEOUT;
                self.ui.message_nottobefuckedwith = self.ui.message_dontfuckwithme;
                self.ui.message_dontfuckwithme = false;
            }
        }
    }

    /// A message with priority (menu item and F8).
    pub fn priority_message(&mut self, id: usize) {
        let cp = self.consoleplayer;
        self.players[cp].message = id as i32;
        self.ui.message_dontfuckwithme = true;
    }

    fn hu_erase(&mut self) {
        if self.automapactive || self.r.viewwindowx == 0 {
            return;
        }
        let fh = self.font_height();
        let lh = fh + 1;
        let wx = self.r.viewwindowx as usize;
        let ww = self.r.viewwidth as usize;
        for &ly in [0, fh + 1].iter() {
            for y in ly..ly + lh {
                let yu = y as usize;
                if y < self.r.viewwindowy || y >= self.r.viewwindowy + self.r.viewheight {
                    self.r_video_erase(0, yu, 320, 1);
                } else {
                    self.r_video_erase(0, yu, wx, 1);
                    self.r_video_erase(wx + ww, yu, wx, 1);
                }
            }
        }
    }

    fn hu_drawer(&mut self) {
        if self.ui.message_on {
            let t = self.ui.message_text.clone();
            self.draw_text_line(0, 0, &t, false);
        }
        if self.ui.chat_on {
            let t = self.ui.chat_text.clone();
            let fh = self.font_height();
            self.draw_text_line(0, fh + 1, &t, true);
        }
        if self.automapactive {
            let t = self.ui.title_text.clone();
            let fh = self.font_height();
            self.draw_text_line(0, 167 - fh, &t, false);
        }
    }

    // ---------------- the whole picture (§0.4) ----------------

    /// Draws one picture. Returns true if it begins with a melt.
    pub fn d_display(&mut self) -> bool {
        let mut redrawsbar = false;
        if self.r.setsizeneeded {
            self.r_execute_set_view_size();
            self.ui.oldgamestate = -1;
            self.r.borderdrawcount = 3;
        }
        let wipe = self.gamestate != self.ui.wipegamestate || self.r.force_wipe;
        self.r.force_wipe = false;
        if wipe {
            self.ui.wipe_start = self.r.screen.clone();
        }
        if self.gamestate == GS_LEVEL && self.gametic != 0 {
            self.hu_erase();
        }
        match self.gamestate {
            GS_LEVEL => {
                if self.gametic != 0 {
                    if self.automapactive {
                        self.am_drawer();
                    }
                    if wipe || (self.r.viewheight != 200 && self.ui.fullscreen) {
                        redrawsbar = true;
                    }
                    if self.ui.help_gone_count == 1 {
                        redrawsbar = true;
                    }
                    let fs = self.r.viewheight == 200;
                    self.st_drawer(fs, redrawsbar);
                    self.ui.fullscreen = fs;
                }
            }
            GS_INTERMISSION => self.wi_drawer(),
            GS_FINALE => self.f_drawer(),
            _ => {
                let n = self.pagename.clone();
                if n.len() > 0 {
                    self.draw_patch_name(0, 0, &n);
                }
            }
        }
        if self.gamestate == GS_LEVEL && !self.automapactive && self.gametic != 0 {
            let dp = self.displayplayer;
            self.r_render_player_view(dp);
        }
        if self.gamestate == GS_LEVEL && self.gametic != 0 {
            self.hu_drawer();
        }
        if self.gamestate != self.ui.oldgamestate && self.gamestate != GS_LEVEL {
            self.set_palette(0);
        }
        if self.gamestate == GS_LEVEL && self.ui.oldgamestate != GS_LEVEL {
            self.ui.viewactivestate = false;
            self.r_fill_back_screen();
        }
        if self.gamestate == GS_LEVEL && !self.automapactive && self.r.scaledviewwidth != 320 {
            if self.menuactive || self.ui.menuactivestate || !self.ui.viewactivestate {
                self.r.borderdrawcount = 3;
            }
            if self.r.borderdrawcount != 0 {
                self.r_draw_view_border();
                self.r.borderdrawcount -= 1;
            }
        }
        self.ui.menuactivestate = self.menuactive;
        self.ui.viewactivestate = self.viewactive;
        if self.ui.help_gone_count > 0 {
            self.ui.help_gone_count -= 1;
        }
        if self.ui.inhelpscreensstate && !self.ui.inhelpscreens {
            self.ui.help_gone_count = 2;
        }
        self.ui.inhelpscreensstate = self.ui.inhelpscreens;
        self.ui.oldgamestate = self.gamestate;
        self.ui.wipegamestate = self.gamestate;
        if self.paused {
            let y = if self.automapactive { 4 } else { self.r.viewwindowy + 4 };
            let x = self.r.viewwindowx + (self.r.scaledviewwidth - 68) / 2;
            self.draw_patch_name(x, y, "M_PAUSE");
        }
        self.m_drawer();
        if self.io.devparm {
            self.draw_devparm_dots();
        }
        if wipe {
            self.ui.wipe_end = self.r.screen.clone();
            self.wipe_init();
        }
        wipe
    }

    fn draw_devparm_dots(&mut self) {
        let now = crate::sys::now_ms();
        let tics = if self.r.lastframe_ms == 0 { 0 } else { ((now - self.r.lastframe_ms) * 35 / 1000) as i32 };
        self.r.lastframe_ms = now;
        let n = tics.min(20);
        for i in 0..20 {
            self.r.screen[199 * 320 + (i * 4) as usize] = if i < n { 0xff } else { 0 };
        }
    }

    // ---------------- melt (§7) ----------------

    fn wipe_init(&mut self) {
        let mut y = vec![0i32; 320];
        y[0] = -(self.rng.m() % 16);
        for i in 1..320 {
            let r = (self.rng.m() % 3) - 1;
            y[i] = y[i - 1] + r;
            if y[i] > 0 {
                y[i] = 0;
            } else if y[i] == -16 {
                y[i] = -15;
            }
        }
        self.ui.wipe_y = y;
        // the old picture is shown again
        self.r.screen = self.ui.wipe_start.clone();
    }

    /// Makes `tics` steps of the melt and composes the screen. Returns true when done.
    pub fn wipe_do_melt(&mut self, tics: i32) -> bool {
        let mut done = true;
        for _ in 0..tics {
            for i in 0..160 {
                let v = self.ui.wipe_y[i];
                if v < 0 {
                    self.ui.wipe_y[i] = v + 1;
                    done = false;
                } else if v < 200 {
                    let mut dy = if v < 16 { v + 1 } else { 8 };
                    if v + dy >= 200 {
                        dy = 200 - v;
                    }
                    self.ui.wipe_y[i] = v + dy;
                    done = false;
                }
            }
        }
        // compose
        for i in 0..160 {
            let f = self.ui.wipe_y[i].max(0) as usize;
            for x in [i * 2, i * 2 + 1].iter() {
                let x = *x;
                for y in 0..200usize {
                    self.r.screen[y * 320 + x] = if y < f { self.ui.wipe_end[y * 320 + x] } else { self.ui.wipe_start[(y - f) * 320 + x] };
                }
            }
        }
        done
    }
}

impl Game {
    pub fn hu_responder(&mut self, ev: &crate::input::Event) -> bool {
        use crate::input::*;
        if ev.type_ != EV_KEYDOWN {
            return false;
        }
        if !self.ui.chat_on && ev.data1 == KEY_ENTER {
            self.ui.message_on = true;
            self.ui.message_counter = HU_MSGTIMEOUT;
            return true;
        }
        false
    }
    pub fn hu_dequeue_chat_char(&mut self) -> u8 {
        0
    }
}
