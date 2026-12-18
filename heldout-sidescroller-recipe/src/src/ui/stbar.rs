//! Status bar (chapter 10 §1) and messages (§2).
use crate::fixed::*;
use crate::game::*;
use crate::render::Frame;
use super::draw::*;

#[derive(Clone, Debug, Default)]
pub struct StState {
    pub face: String,
    pub facecount: i32,
    pub rank: i32,
    pub lastattackdown: i32, // -1 none
    pub oldhealth: i32,
    pub oldweapons: [bool; 9],
    pub keys: [i32; 3],      // -1 none, else 0..5
    pub frags: i32,
    pub started: bool,
    pub start_player: usize,
}

#[derive(Clone, Debug, Default)]
pub struct HudState {
    pub on: bool,
    pub counter: i32,
    pub protected: bool,
    pub priority_next: bool,
    pub text: String,
    pub last: String,
    pub show_messages: bool,
}

fn pain_level(health: i32) -> i32 { (100 - health.min(100)) * 5 / 101 }

impl Game {
    pub fn st_player_start(&mut self) {
        let p = self.consoleplayer;
        self.ui.st.face = "STFST00".into();
        self.ui.st.oldhealth = -1;
        self.ui.st.oldweapons = self.players[p].weaponowned;
        if !self.ui.st.started { self.ui.st.lastattackdown = -1; self.ui.st.started = true; }
        self.ui.palette_forget = true;
        // messages (§2.1)
        self.ui.hud.on = false;
        self.ui.hud.text.clear();
        self.ui.hud.protected = false;
        self.ui.hud.priority_next = false;
        self.players[p].message = None;
    }

    /// Once per tic of a level (§1.4).
    pub fn st_ticker(&mut self) {
        let r = self.rng.m();
        let p = self.consoleplayer;
        let Some(mo) = self.players[p].mo else { return };
        let health = self.players[p].health;
        let pain = pain_level(health);
        let st = &mut self.ui.st;
        if st.rank < 10 && health == 0 {
            st.rank = 9; st.face = "STFDEAD0".into(); st.facecount = 1;
        }
        if st.rank < 9 && self.players[p].bonuscount != 0 {
            let now = self.players[p].weaponowned;
            let differs = now != st.oldweapons;
            st.oldweapons = now;
            if differs { st.rank = 8; st.facecount = 70; st.face = format!("STFEVL{}", pain); }
        }
        if st.rank < 8 && self.players[p].damagecount != 0 {
            if let Some(att) = self.players[p].attacker {
                if att != mo {
                    st.rank = 7;
                    if health - st.oldhealth > 20 {
                        st.face = format!("STFOUCH{}", pain);
                    } else {
                        let m = &self.mobjs[mo];
                        let a = &self.mobjs[att];
                        let bad = point_to_angle2(m.x, m.y, a.x, a.y);
                        let (diff, i) = if bad > m.angle { let d = bad.wrapping_sub(m.angle); (d, d > ANG180) } else { let d = m.angle.wrapping_sub(bad); (d, d <= ANG180) };
                        st.face = if diff < ANG45 { format!("STFKILL{}", pain) } else if i { format!("STFTR{}0", pain) } else { format!("STFTL{}0", pain) };
                    }
                    st.facecount = 35;
                }
            }
        }
        if st.rank < 7 && self.players[p].damagecount != 0 {
            if health - st.oldhealth > 20 { st.rank = 7; st.face = format!("STFOUCH{}", pain); }
            else { st.rank = 6; st.face = format!("STFKILL{}", pain); }
            st.facecount = 35;
        }
        if st.rank < 6 {
            if self.players[p].attackdown {
                if st.lastattackdown == -1 { st.lastattackdown = 70; }
                else {
                    st.lastattackdown -= 1;
                    if st.lastattackdown == 0 { st.rank = 5; st.face = format!("STFKILL{}", pain); st.facecount = 1; st.lastattackdown = 1; }
                }
            } else { st.lastattackdown = -1; }
        }
        if st.rank < 5 && (self.players[p].cheats & CF_GODMODE != 0 || self.players[p].powers[PW_INVULNERABILITY] != 0) {
            st.rank = 4; st.face = "STFGOD0".into(); st.facecount = 1;
        }
        if st.facecount == 0 {
            st.face = format!("STFST{}{}", pain, r % 3);
            st.facecount = 17;
            st.rank = 0;
        }
        st.facecount -= 1;
        st.oldhealth = health;
        // keys and frags
        for k in 0..3 {
            let pl = &self.players[p];
            st.keys[k] = if pl.cards[k + 3] { k as i32 + 3 } else if pl.cards[k] { k as i32 } else { -1 };
        }
        let pl = &self.players[p];
        let mut fr = 0;
        for i in 0..4 { if i != p { fr += pl.frags[i]; } else { fr -= pl.frags[i]; } }
        st.frags = fr;
    }

    /// Messages (§2.2).
    pub fn hu_ticker(&mut self) {
        let h = &mut self.ui.hud;
        if h.counter != 0 {
            h.counter -= 1;
            if h.counter == 0 { h.on = false; h.protected = false; }
        }
        let p = self.consoleplayer;
        if h.show_messages || h.priority_next {
            if let Some(m) = self.players[p].message.clone() {
                if !h.protected || h.priority_next {
                    h.text = m.clone();
                    h.last = m;
                    self.players[p].message = None;
                    h.on = true;
                    h.counter = 140;
                    h.protected = h.priority_next;
                    h.priority_next = false;
                }
            }
        }
    }

    /// The palette of §1.5.
    pub fn st_palette(&self) -> usize {
        let p = self.consoleplayer;
        let pl = &self.players[p];
        let mut cnt = pl.damagecount;
        if pl.powers[PW_STRENGTH] != 0 {
            let bz = 12 - (pl.powers[PW_STRENGTH] >> 6);
            if bz > cnt { cnt = bz; }
        }
        if cnt != 0 {
            let mut pal = (cnt + 7) >> 3;
            if pal >= 8 { pal = 7; }
            return (pal + 1) as usize;
        }
        if pl.bonuscount != 0 {
            let mut pal = (pl.bonuscount + 7) >> 3;
            if pal >= 4 { pal = 3; }
            return (pal + 9) as usize;
        }
        if pl.powers[PW_IRONFEET] > 4 * 32 || pl.powers[PW_IRONFEET] & 8 != 0 { return 13; }
        0
    }
}

/// Right-aligned number (§1.3).
pub fn st_number(g: &Game, f: &mut Frame, x: i32, y: i32, mut v: i32, digits: i32, font: &str) {
    if v == 1994 { return; }
    let zero = match g.res.pic(&format!("{}0", font)) { Some(p) => p, None => return };
    let w = zero.w;
    let neg = v < 0;
    if neg {
        if digits == 2 && v < -9 { v = -9; } else if digits == 3 && v < -99 { v = -99; }
        v = -v;
    }
    let mut x = x;
    if v == 0 { patch_name(g, f, x - w, y, &format!("{}0", font)); x -= w; }
    let mut n = 0;
    while v != 0 && n < digits {
        x -= w;
        patch_name(g, f, x, y, &format!("{}{}", font, v % 10));
        v /= 10;
        n += 1;
    }
    if neg { if let Some(m) = g.res.pic("STTMINUS") { patch(f, x - 8, y, &m, false); } }
}

pub fn draw_stbar(g: &Game, f: &mut Frame) {
    let p = g.consoleplayer;
    let pl = &g.players[p];
    if g.res.pic("STBAR").is_some() { patch_name(g, f, 0, 168, "STBAR"); }
    else { patch_name(g, f, 0, 168, "STMBARL"); patch_name(g, f, 104, 168, "STMBARR"); }
    if g.netgame { patch_name(g, f, 143, 168, &format!("STFB{}", g.ui.st.start_player)); }
    let am = g.weaponinfo[pl.readyweapon as usize].ammo;
    if (0..4).contains(&am) { st_number(g, f, 44, 171, pl.ammo[am as usize], 3, "STTNUM"); }
    patch_name(g, f, 90, 171, "STTPRCNT");
    st_number(g, f, 90, 171, pl.health, 3, "STTNUM");
    if g.deathmatch == 0 {
        patch_name(g, f, 104, 168, "STARMS");
        for i in 0..6 {
            let x = 111 + (i % 3) * 12; let y = 172 + (i / 3) * 10;
            let owned = pl.weaponowned[(i + 1) as usize];
            patch_name(g, f, x, y, &format!("{}{}", if owned { "STYSNUM" } else { "STGNUM" }, i + 2));
        }
    } else {
        st_number(g, f, 138, 171, g.ui.st.frags, 2, "STTNUM");
    }
    if !g.ui.st.face.is_empty() { patch_name(g, f, 143, 168, &g.ui.st.face); }
    patch_name(g, f, 221, 171, "STTPRCNT");
    st_number(g, f, 221, 171, pl.armorpoints, 3, "STTNUM");
    for k in 0..3 {
        let v = g.ui.st.keys[k];
        if v >= 0 { patch_name(g, f, 239, 171 + 10 * k as i32, &format!("STKEYS{}", v)); }
    }
    let order = [0usize, 1, 3, 2];
    for (i, &a) in order.iter().enumerate() {
        let y = 173 + 6 * i as i32;
        st_number(g, f, 288, y, pl.ammo[a], 3, "STYSNUM");
        st_number(g, f, 314, y, pl.maxammo[a], 3, "STYSNUM");
    }
}

/// Text in the font (§0.3), returns the end x.
pub fn hu_text(g: &Game, f: &mut Frame, x: i32, y: i32, s: &str) -> i32 {
    let mut x = x;
    for (n, ch) in s.chars().enumerate() {
        if n >= 80 { break; }
        let c = ch.to_ascii_uppercase() as u32;
        if (33..=95).contains(&c) {
            if let Some(p) = g.res.pic(&format!("STCFN{:03}", c)) {
                if x + p.w > 320 { break; }
                patch(f, x, y, &p, false);
                x += p.w;
                continue;
            }
        }
        x += 4;
        if x >= 320 { break; }
    }
    x
}

pub fn text_width(g: &Game, s: &str) -> i32 {
    let mut w = 0;
    for ch in s.chars() {
        let c = ch.to_ascii_uppercase() as u32;
        if (33..=95).contains(&c) { if let Some(p) = g.res.pic(&format!("STCFN{:03}", c)) { w += p.w; continue; } }
        w += 4;
    }
    w
}

pub fn font_height(g: &Game) -> i32 { g.res.pic("STCFN033").map(|p| p.h).unwrap_or(7) }

pub fn draw_hud(g: &Game, f: &mut Frame) {
    if g.ui.hud.on { hu_text(g, f, 0, 0, &g.ui.hud.text); }
    if g.ui.automap.active {
        let t = map_title(g);
        hu_text(g, f, 0, 167 - font_height(g), &t);
    }
}

pub fn map_title(g: &Game) -> String {
    if g.mode == Mode::Commercial {
        if g.gamemap >= 33 { return String::new(); }
        g.text(&format!("title MAP{:02}", g.gamemap))
    } else if g.gameepisode == 5 {
        g.text("title episode 5")
    } else {
        g.text(&format!("title E{}M{}", g.gameepisode, g.gamemap))
    }
}
