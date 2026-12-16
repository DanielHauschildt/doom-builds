//! Status bar (spec 10 §10.1), including the face logic, palette effects and cheats.
use crate::game::*;
use crate::math::*;
use crate::tables::*;

const ST_Y: i32 = 168;

pub struct StBar {
    pub firsttime: bool, pub statusbaron: bool,
    pub faceindex: i32, facecount: i32, priority: i32, lastattackdown: i32, randomnumber: i32, oldhealth: i32,
    pain_last: i32, pain_health: i32,
    palette: i32, oldweapons: [bool; 9], keyboxes: [i32; 3], frags: i32,
    old_arms: [i32; 6], old_face: i32, old_keys: [i32; 3], old_armsbg: bool,
    cheats: Vec<Cheat>,
}
/// One cheat matcher: text, number of parameter characters, cursor, stored parameters.
pub struct Cheat { pub text: &'static [u8], pub nparam: usize, pub pos: usize, pub param: Vec<u8> }
impl Cheat {
    pub fn new(text: &'static str, nparam: usize) -> Cheat { Cheat { text: text.as_bytes(), nparam, pos: 0, param: vec![] } }
    /// cht_CheckCheat: a mismatching key is not tested again against the start.
    pub fn check(&mut self, key: u8) -> bool {
        if self.pos >= self.text.len() {
            self.param.push(key);
            self.pos += 1;
        } else if self.text[self.pos] == key {
            if self.pos == 0 { self.param.clear(); }
            self.pos += 1;
        } else {
            self.pos = 0;
        }
        if self.pos == self.text.len() + self.nparam { self.pos = 0; return true; }
        false
    }
}
const C_GOD: usize = 0;
const C_FA: usize = 1;
const C_KFA: usize = 2;
const C_MUS: usize = 3;
const C_NOCLIP: usize = 4;
const C_CLIP: usize = 5;
const C_BEHOLD: usize = 6; // ..12, the last one without parameter
const C_CHOPPERS: usize = 13;
const C_MYPOS: usize = 14;
const C_CLEV: usize = 15;

impl StBar {
    pub fn new() -> StBar {
        StBar {
            firsttime: true, statusbaron: true, faceindex: 0, facecount: 0, priority: 0, lastattackdown: -1, randomnumber: 0, oldhealth: -1,
            pain_last: 0, pain_health: -1, palette: -1, oldweapons: [false; 9], keyboxes: [-1; 3], frags: 0,
            old_arms: [-1; 6], old_face: -1, old_keys: [-1; 3], old_armsbg: false,
            cheats: vec![
                Cheat::new("iddqd", 0), Cheat::new("idfa", 0), Cheat::new("idkfa", 0), Cheat::new("idmus", 2),
                Cheat::new("idspispopd", 0), Cheat::new("idclip", 0), Cheat::new("idbeholdv", 0), Cheat::new("idbeholds", 0),
                Cheat::new("idbeholdi", 0), Cheat::new("idbeholdr", 0), Cheat::new("idbeholda", 0), Cheat::new("idbeholdl", 0),
                Cheat::new("idbehold", 0), Cheat::new("idchoppers", 0), Cheat::new("idmypos", 0), Cheat::new("idclev", 2),
            ],
        }
    }
}

fn face_name(i: i32) -> String {
    match i {
        40 => "STFGOD0".into(),
        41 => "STFDEAD0".into(),
        _ => {
            let p = i / 8;
            match i % 8 {
                s @ 0..=2 => format!("STFST{}{}", p, s),
                3 => format!("STFTR{}0", p),
                4 => format!("STFTL{}0", p),
                5 => format!("STFOUCH{}", p),
                6 => format!("STFEVL{}", p),
                _ => format!("STFKILL{}", p),
            }
        }
    }
}

impl Game {
    pub fn st_start(&mut self) {
        self.gfx.palette = 0;
        let w = self.players[self.consoleplayer].weaponowned;
        let s = &mut self.st;
        s.firsttime = true;
        s.statusbaron = true;
        s.faceindex = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweapons = w;
        s.keyboxes = [-1; 3];
        s.old_arms = [-1; 6];
        s.old_face = -1;
        s.old_keys = [-1; 3];
        s.old_armsbg = false;
    }
    fn pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        if h != self.st.pain_health {
            self.st.pain_last = 8 * (((100 - h) * 5) / 101);
            self.st.pain_health = h;
        }
        self.st.pain_last
    }
    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.m_random();
        let cp = self.consoleplayer;
        for i in 0..3 {
            let c = &self.players[cp].cards;
            self.st.keyboxes[i] = if c[i + 3] { i as i32 + 3 } else if c[i] { i as i32 } else { -1 };
        }
        self.update_face();
        self.st.frags = (0..4).map(|i| if i != cp { self.players[cp].frags[i] } else { -self.players[cp].frags[i] }).sum();
        self.st.oldhealth = self.players[cp].health;
    }
    fn update_face(&mut self) {
        let p = self.players[self.consoleplayer].clone();
        let pain = self.pain_offset_peek();
        let po = pain; // the cached value depends only on the current health
        let gained = p.health - self.st.oldhealth > 20;
        let mut used = false;
        let s = &mut self.st;
        if s.priority < 10 && p.health == 0 { s.priority = 9; s.faceindex = 41; s.facecount = 1; }
        if s.priority < 9 && p.bonuscount != 0 {
            let grin = s.oldweapons != p.weaponowned;
            s.oldweapons = p.weaponowned;
            if grin { s.priority = 8; s.facecount = 70; s.faceindex = po + 6; used = true; }
        }
        if s.priority < 8 && p.damagecount != 0 && p.attacker != NIL && p.attacker != p.mo {
            s.priority = 7;
            s.facecount = 35;
            used = true;
            if gained {
                s.faceindex = po + 5;
            } else {
                let (m, a) = (&self.mobjs[p.mo], &self.mobjs[p.attacker]);
                let bad = point_to_angle(m.x, m.y, a.x, a.y);
                let (diff, i) = if bad > m.angle { let d = bad - m.angle; (d, d > ANG180) } else { let d = m.angle - bad; (d, d <= ANG180) };
                s.faceindex = po + if diff < ANG45 { 7 } else if i { 3 } else { 4 };
            }
        }
        if s.priority < 7 && p.damagecount != 0 {
            s.facecount = 35;
            used = true;
            if gained { s.priority = 7; s.faceindex = po + 5; } else { s.priority = 6; s.faceindex = po + 7; }
        }
        if s.priority < 6 {
            if p.attackdown {
                if s.lastattackdown == -1 {
                    s.lastattackdown = 70;
                } else {
                    s.lastattackdown -= 1;
                    if s.lastattackdown == 0 { s.priority = 5; s.faceindex = po + 7; s.facecount = 1; s.lastattackdown = 1; used = true; }
                }
            } else {
                s.lastattackdown = -1;
            }
        }
        if s.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) { s.priority = 4; s.faceindex = 40; s.facecount = 1; }
        if s.facecount == 0 {
            s.faceindex = po + s.randomnumber % 3;
            s.facecount = 17;
            s.priority = 0;
            used = true;
        }
        s.facecount -= 1;
        if used { self.pain_offset(); }
    }
    fn pain_offset_peek(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        if h == self.st.pain_health { self.st.pain_last } else { 8 * (((100 - h) * 5) / 101) }
    }

    // ---- drawing
    fn st_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 { cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6)); }
        let pal = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 128 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.st.palette { self.st.palette = pal; self.gfx.palette = pal; }
    }
    fn st_erase(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for r in y.max(ST_Y)..(y + h).min(200) {
            let d = (r * 320 + x) as usize;
            let s = ((r - ST_Y) * 320 + x) as usize;
            let (scr, bg) = self.gfx.screens.split_at_mut(4);
            scr[0][d..d + w as usize].copy_from_slice(&bg[0][s..s + w as usize]);
        }
    }
    fn st_num(&mut self, x: i32, y: i32, width: i32, font: &str, num: i32) {
        let (w, h) = self.patch_size(&format!("{}0", font));
        let mut n = num;
        let neg = n < 0;
        if neg {
            if width == 2 && n < -9 { n = -9 } else if width == 3 && n < -99 { n = -99 }
            n = -n;
        }
        self.st_erase(x - width * w, y, width * w, h);
        if n == 1994 { return; }
        let mut px = x;
        if n == 0 { self.patch(px - w, y, 0, &format!("{}0", font)); }
        let mut left = width;
        while n != 0 && left > 0 {
            px -= w;
            self.patch(px, y, 0, &format!("{}{}", font, n % 10));
            n /= 10;
            left -= 1;
        }
        if neg { self.patch(px - 8, y, 0, "STTMINUS"); }
    }
    fn st_icon(&mut self, x: i32, y: i32, old: i32, new: i32, refresh: bool, name: &dyn Fn(i32) -> String) -> i32 {
        if (old == new && !refresh) || new == -1 { return old; }
        if old != -1 {
            let d = self.wad.lump(&name(old));
            let r = |o| crate::wad::rd_i16(d, o);
            let (w, h, l, t) = (r(0), r(2), r(4), r(6));
            self.st_erase(x - l, y - t, w, h);
        }
        self.patch(x, y, 0, &name(new));
        new
    }
    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.st.statusbaron = !fullscreen || self.automapactive;
        let refresh = self.st.firsttime || refresh;
        self.st.firsttime = refresh;
        self.st_palette();
        let on = self.st.statusbaron;
        if refresh {
            self.st.firsttime = false;
            if on {
                self.patch(0, 0, 4, "STBAR");
                if self.netgame { self.patch(143, 0, 4, "STFB0"); }
                let (scr, bg) = self.gfx.screens.split_at_mut(4);
                scr[0][168 * 320..].copy_from_slice(&bg[0]);
            }
        }
        if !on { return; }
        let p = self.players[self.consoleplayer].clone();
        let am = WEAPONINFO[p.readyweapon as usize].ammo;
        self.st_num(44, 171, 3, "STTNUM", if am == AM_NOAMMO { 1994 } else { p.ammo[am] });
        for (i, y) in [(0usize, 173), (1, 179), (2, 191), (3, 185)] {
            self.st_num(288, y, 3, "STYSNUM", p.ammo[i]);
            self.st_num(314, y, 3, "STYSNUM", p.maxammo[i]);
        }
        for (x, v) in [(90, p.health), (221, p.armorpoints)] {
            if refresh { self.patch(x, 171, 0, "STTPRCNT"); }
            self.st_num(x, 171, 3, "STTNUM", v);
        }
        let ndm = self.deathmatch == 0;
        if self.st.old_armsbg != ndm || refresh {
            if ndm { self.patch(104, 168, 0, "STARMS"); } else { let (w, h) = self.patch_size("STARMS"); self.st_erase(104, 168, w, h); }
            self.st.old_armsbg = ndm;
        }
        if ndm {
            for i in 0..6i32 {
                let n = |v: i32| if v == 0 { format!("STGNUM{}", i + 2) } else { format!("STYSNUM{}", i + 2) };
                let old = self.st.old_arms[i as usize];
                self.st.old_arms[i as usize] =
                    self.st_icon(111 + (i % 3) * 12, 172 + (i / 3) * 10, old, p.weaponowned[i as usize + 1] as i32, refresh, &n);
            }
        }
        self.st.old_face = self.st_icon(143, 168, self.st.old_face, self.st.faceindex, refresh, &face_name);
        for i in 0..3 {
            self.st.old_keys[i] = self.st_icon(239, 171 + 10 * i as i32, self.st.old_keys[i], self.st.keyboxes[i], refresh, &|v| format!("STKEYS{}", v));
        }
        if !ndm { self.st_num(138, 171, 2, "STTNUM", self.st.frags); }
    }

    // ---- cheats
    pub fn st_responder(&mut self, key: u8) {
        let pn = self.consoleplayer;
        let mut msg: Option<String> = None;
        macro_rules! cht { ($i:expr) => { self.st.cheats[$i].check(key) } }
        if !self.netgame {
            if cht!(C_GOD) {
                self.players[pn].cheats ^= CF_GODMODE;
                if self.players[pn].cheats & CF_GODMODE != 0 {
                    let mo = self.players[pn].mo;
                    if mo != NIL { self.mobjs[mo].health = 100; }
                    self.players[pn].health = 100;
                    msg = Some(self.s("STSTR_DQDON"));
                } else {
                    msg = Some(self.s("STSTR_DQDOFF"));
                }
            } else {
                let fa = cht!(C_FA);
                let kfa = !fa && cht!(C_KFA);
                if fa || kfa {
                    let p = &mut self.players[pn];
                    p.armorpoints = 200;
                    p.armortype = 2;
                    p.weaponowned = [true; 9];
                    p.ammo = p.maxammo;
                    if kfa { p.cards = [true; 6]; }
                    msg = Some(self.s(if kfa { "STSTR_KFAADDED" } else { "STSTR_FAADDED" }));
                } else if cht!(C_MUS) {
                    let (x, y) = (self.st.cheats[C_MUS].param[0] as i32, self.st.cheats[C_MUS].param[1] as i32);
                    let (n, max, base) = if self.gamemode == COMMERCIAL || self.gameversion < EXE_ULTIMATE {
                        ((x - 48) * 10 + y - 48, 35, mus_runnin - 1)
                    } else {
                        ((x - 49) * 9 + y - 49, 31, mus_e1m1)
                    };
                    msg = Some(self.s("STSTR_MUS"));
                    if n > max || base + n <= 0 { msg = Some(self.s("STSTR_NOMUS")); } else { self.change_music(base + n); }
                } else if cht!(C_NOCLIP) || cht!(C_CLIP) {
                    self.players[pn].cheats ^= CF_NOCLIP;
                    msg = Some(self.s(if self.players[pn].cheats & CF_NOCLIP != 0 { "STSTR_NCON" } else { "STSTR_NCOFF" }));
                }
            }
            for i in 0..6 {
                if cht!(C_BEHOLD + i) {
                    if self.players[pn].powers[i] == 0 { self.give_power(pn, i); } else { self.players[pn].powers[i] = (i != PW_STRENGTH) as i32; }
                    msg = Some(self.s("STSTR_BEHOLDX"));
                }
            }
            if cht!(C_BEHOLD + 6) {
                msg = Some(self.s("STSTR_BEHOLD"));
            } else if cht!(C_CHOPPERS) {
                self.players[pn].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[pn].powers[PW_INVULNERABILITY] = 1;
                msg = Some(self.s("STSTR_CHOPPERS"));
            } else if cht!(C_MYPOS) {
                let m = &self.mobjs[self.players[pn].mo];
                msg = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y));
            }
        }
        if cht!(C_CLEV) {
            let (x, y) = (self.st.cheats[C_CLEV].param[0] as i32 - 48, self.st.cheats[C_CLEV].param[1] as i32 - 48);
            let (e, m) = if self.gamemode == COMMERCIAL { (1, x * 10 + y) } else { (x, y) };
            let maxe = match self.gamemode { RETAIL => 4, REGISTERED => 3, _ => 1 };
            if e >= 1 && m >= 1 && e <= maxe && m <= if self.gamemode == COMMERCIAL { 34 } else { 9 } && self.wad.check_num(&self.map_lump_name(e, m)).is_some() {
                msg = Some(self.s("STSTR_CLEV"));
                let sk = self.gameskill;
                self.defered_init_new(sk, e, m);
            }
        }
        if msg.is_some() { self.players[pn].message = msg; }
    }
}
