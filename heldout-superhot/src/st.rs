//! Chapter 10.1: status bar, face, palette flashes and cheats.
use crate::data::*;
use crate::game::*;
use crate::math::*;
use crate::video::*;

pub struct St {
    first: bool, pub palette: i32, oldhealth: i32, oldweapons: [bool; 9], keys: [i32; 3],
    face: i32, facecount: i32, priority: i32, lastattackdown: i32, pain_health: i32, pain_calc: i32,
    stopped: bool,
    // values last drawn by the multi-icon and bin-icon widgets
    d_arms: [i32; 6], d_face: i32, d_keys: [i32; 3], d_armsbg: bool,
    cheats: Vec<Cheat>,
}
impl Default for St {
    fn default() -> Self {
        let ch = [("iddqd", 0), ("idfa", 0), ("idkfa", 0), ("idmus", 2), ("idspispopd", 0), ("idclip", 0), ("idbeholdv", 0), ("idbeholds", 0),
            ("idbeholdi", 0), ("idbeholdr", 0), ("idbeholda", 0), ("idbeholdl", 0), ("idbehold", 0), ("idchoppers", 0), ("idmypos", 0), ("idclev", 2)];
        St { first: true, palette: 0, oldhealth: -1, oldweapons: [false; 9], keys: [-1; 3], face: 0, facecount: 0, priority: 0, lastattackdown: -1,
            pain_health: -1, pain_calc: 0, stopped: true, d_arms: [-1; 6], d_face: -1, d_keys: [-1; 3], d_armsbg: false,
            cheats: ch.iter().map(|&(s, n)| Cheat::new(s, n)).collect() }
    }
}
pub struct Cheat { seq: &'static [u8], params: usize, p: usize, pub buf: [u8; 2] }
impl Cheat {
    pub fn new(s: &'static str, params: usize) -> Cheat { Cheat { seq: s.as_bytes(), params, p: 0, buf: [0; 2] } }
    /// cht_CheckCheat: a mismatching key is not tested again against the first letter.
    pub fn check(&mut self, key: u8) -> bool {
        let n = self.seq.len();
        if self.p >= n { self.buf[self.p - n] = key; self.p += 1; }
        else if self.seq[self.p] == key { self.p += 1; }
        else { self.p = 0; }
        if self.p == n + self.params { self.p = 0; return true; }
        false
    }
}
const TALL: [&str; 10] = ["STTNUM0", "STTNUM1", "STTNUM2", "STTNUM3", "STTNUM4", "STTNUM5", "STTNUM6", "STTNUM7", "STTNUM8", "STTNUM9"];
const SHORT: [&str; 10] = ["STYSNUM0", "STYSNUM1", "STYSNUM2", "STYSNUM3", "STYSNUM4", "STYSNUM5", "STYSNUM6", "STYSNUM7", "STYSNUM8", "STYSNUM9"];
fn face_lump(i: i32) -> String {
    let (p, k) = (i / 8, i % 8);
    match i { 40 => "STFGOD0".into(), 41 => "STFDEAD0".into(), _ => match k {
        0..=2 => format!("STFST{p}{k}"), 3 => format!("STFTR{p}0"), 4 => format!("STFTL{p}0"), 5 => format!("STFOUCH{p}"), 6 => format!("STFEVL{p}"), _ => format!("STFKILL{p}"),
    } }
}

impl Game {
    pub fn st_start(&mut self) {
        if !self.ui.st.stopped { self.ui.disp.palette = 0; }
        let w = self.players[self.consoleplayer].weaponowned;
        let s = &mut self.ui.st;
        s.stopped = false; s.first = true; s.face = 0; s.palette = -1; s.oldhealth = -1; s.oldweapons = w; s.keys = [-1; 3];
        s.d_arms = [-1; 6]; s.d_face = -1; s.d_keys = [-1; 3]; s.d_armsbg = false;
    }
    pub fn st_redraw(&mut self) { self.ui.st.first = true; }
    pub fn st_ticker(&mut self) {
        let rnd = self.m_random();
        let p = &self.players[self.consoleplayer];
        let s = &mut self.ui.st;
        for i in 0..3 { s.keys[i] = if p.cards[i + 3] { i as i32 + 3 } else if p.cards[i] { i as i32 } else { -1 }; }
        // ---- ST_updateFaceWidget
        let h = p.health.min(100);
        if h != s.pain_health { s.pain_calc = 8 * (((100 - h) * 5) / 101); s.pain_health = h; }
        let pain = s.pain_calc;
        if s.priority < 10 && p.health == 0 { s.priority = 9; s.face = 41; s.facecount = 1; }
        if s.priority < 9 && p.bonuscount != 0 && s.oldweapons != p.weaponowned {
            s.oldweapons = p.weaponowned;
            s.priority = 8; s.facecount = 70; s.face = pain + 6;
        }
        if s.priority < 8 && p.damagecount != 0 && p.attacker != NIL && p.attacker != p.mo {
            s.priority = 7; s.facecount = 35;
            if p.health - s.oldhealth > 20 { s.face = pain + 5; }
            else {
                let (mo, at) = (&self.mobjs[p.mo], &self.mobjs[p.attacker]);
                let bad = point_to_angle(mo.x, mo.y, at.x, at.y);
                let (diff, i) = if bad > mo.angle { let d = bad - mo.angle; (d, d > ANG180) } else { let d = mo.angle - bad; (d, d <= ANG180) };
                s.face = pain + if diff < ANG45 { 7 } else if i { 3 } else { 4 };
            }
        }
        if s.priority < 7 && p.damagecount != 0 {
            s.facecount = 35;
            if p.health - s.oldhealth > 20 { s.priority = 7; s.face = pain + 5; } else { s.priority = 6; s.face = pain + 7; }
        }
        if s.priority < 6 {
            if p.attackdown {
                if s.lastattackdown == -1 { s.lastattackdown = 70; }
                else {
                    s.lastattackdown -= 1;
                    if s.lastattackdown == 0 { s.priority = 5; s.face = pain + 7; s.facecount = 1; s.lastattackdown = 1; }
                }
            } else { s.lastattackdown = -1; }
        }
        if s.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) { s.priority = 4; s.face = 40; s.facecount = 1; }
        if s.facecount == 0 { s.face = pain + rnd % 3; s.facecount = 17; s.priority = 0; }
        s.facecount -= 1;
        s.oldhealth = p.health;
    }
    // ---- drawing
    fn st_erase(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for r in y..y + h {
            let (d, s) = ((r * 320 + x) as usize, ((r - 168) * 320 + x) as usize);
            let w = w as usize;
            self.rend.fb[d..d + w].copy_from_slice(&self.rend.stbg[s..s + w]);
        }
    }
    fn st_num(&mut self, x: i32, y: i32, width: i32, font: &[&str; 10], v: i32) {
        let (w, h) = (self.pw(font[0]), self.ph(font[0]));
        let mut num = v;
        let neg = num < 0;
        if neg { num = -num.max(match width { 2 => -9, 3 => -99, _ => num }); }
        self.st_erase(x - width * w, y, width * w, h);
        if num == 1994 { return; }
        let mut px = x;
        if num == 0 { self.patch(x - w, y, font[0]); }
        let mut n = width;
        while num != 0 && n > 0 { px -= w; self.patch(px, y, font[(num % 10) as usize]); num /= 10; n -= 1; }
        if neg { self.patch(px - 8, y, "STTMINUS"); }
    }
    fn st_icon(&mut self, x: i32, y: i32, old: Option<String>, new: String) {
        if let Some(o) = old {
            let p = self.wad.named(&o);
            let r = (x - patch_left(p), y - patch_top(p), patch_w(p), patch_h(p));
            self.st_erase(r.0, r.1, r.2, r.3);
        }
        self.patch(x, y, &new);
    }
    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        let on = !fullscreen || self.automapactive;
        self.ui.st.first |= refresh;
        let cp = self.consoleplayer;
        // ST_doPaletteStuff
        let p = &self.players[cp];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 { cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6)); }
        let pal = if cnt != 0 { ((cnt + 7) >> 3).min(7) + 1 } else if p.bonuscount != 0 { ((p.bonuscount + 7) >> 3).min(3) + 9 }
            else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 { 13 } else { 0 };
        if pal != self.ui.st.palette { self.ui.st.palette = pal; self.ui.disp.palette = pal as usize; }
        let refresh = self.ui.st.first;
        self.ui.st.first = false;
        if !on { return; }
        if refresh {
            let mut scr = vec![0u8; W * H];
            draw_patch(&mut scr, 0, 0, self.wad.named("STBAR"), false);
            if self.netgame { draw_patch(&mut scr, 143, 0, self.wad.named("STFB0"), false); }
            self.rend.stbg.copy_from_slice(&scr[..W * 32]);
            self.rend.fb[168 * W..].copy_from_slice(&scr[..W * 32]);
        }
        let p = self.players[cp].clone();
        let dm = self.deathmatch != 0;
        let am = WEAPONINFO[p.readyweapon].ammo;
        self.st_num(44, 171, 3, &TALL, if am == AM_NOAMMO { 1994 } else { p.ammo[am] });
        for (i, y) in [(0, 173), (1, 179), (2, 191), (3, 185)] {
            self.st_num(288, y, 3, &SHORT, p.ammo[i]);
            self.st_num(314, y, 3, &SHORT, p.maxammo[i]);
        }
        if refresh { self.patch(90, 171, "STTPRCNT"); }
        self.st_num(90, 171, 3, &TALL, p.health);
        if refresh { self.patch(221, 171, "STTPRCNT"); }
        self.st_num(221, 171, 3, &TALL, p.armorpoints);
        if !dm {
            if refresh || !self.ui.st.d_armsbg { self.patch(104, 168, "STARMS"); self.ui.st.d_armsbg = true; }
            for i in 0..6usize {
                let v = p.weaponowned[i + 1] as i32;
                let o = self.ui.st.d_arms[i];
                if o == v && !refresh { continue; }
                let nm = |v: i32| if v != 0 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                self.st_icon(111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, (o != -1).then(|| nm(o)), nm(v));
                self.ui.st.d_arms[i] = v;
            }
        }
        let (f, o) = (self.ui.st.face, self.ui.st.d_face);
        if f != o || refresh { self.st_icon(143, 168, (o != -1).then(|| face_lump(o)), face_lump(f)); self.ui.st.d_face = f; }
        for i in 0..3 {
            let (k, o) = (self.ui.st.keys[i], self.ui.st.d_keys[i]);
            if (k != o || refresh) && k != -1 {
                self.st_icon(239, 171 + 10 * i as i32, (o != -1).then(|| format!("STKEYS{o}")), format!("STKEYS{k}"));
                self.ui.st.d_keys[i] = k;
            }
        }
        if dm {
            let n: i32 = (0..4).map(|i| if i == cp { -p.frags[i] } else { p.frags[i] }).sum();
            self.st_num(138, 171, 2, &TALL, n);
        }
    }

    // ---- cheats (§10.1.11)
    pub fn cheat_key(&mut self, key: u8) {
        let cp = self.consoleplayer;
        let hit = |g: &mut Game, i: usize| g.ui.st.cheats[i].check(key);
        if !self.netgame {
            if hit(self, 0) {
                self.players[cp].cheats ^= CF_GODMODE;
                if self.players[cp].cheats & CF_GODMODE != 0 {
                    let mo = self.players[cp].mo;
                    if mo != NIL { self.mobjs[mo].health = 100; }
                    self.players[cp].health = 100;
                    self.set_message(cp, "STSTR_DQDON");
                } else { self.set_message(cp, "STSTR_DQDOFF"); }
            } else if hit(self, 1) { self.cheat_ammo(false); }
            else if hit(self, 2) { self.cheat_ammo(true); }
            else if hit(self, 3) {
                self.set_message(cp, "STSTR_MUS");
                let [a, b] = self.ui.st.cheats[3].buf.map(|c| c as i32);
                let (n, m) = if self.commercial() || self.version < Version::Ultimate { let n = (a - 48) * 10 + b - 48; (n, if n > 35 { -1 } else { mus_runnin as i32 + n - 1 }) }
                    else { let n = (a - 49) * 9 + b - 49; (n, if n > 31 { -1 } else { mus_e1m1 as i32 + n }) };
                let _ = n;
                if m <= 0 || m as usize >= MUSIC.len() { self.set_message(cp, "STSTR_NOMUS"); } else { self.change_music(m as usize, true); }
            } else if hit(self, 4) || hit(self, 5) {
                self.players[cp].cheats ^= CF_NOCLIP;
                let on = self.players[cp].cheats & CF_NOCLIP != 0;
                self.set_message(cp, if on { "STSTR_NCON" } else { "STSTR_NCOFF" });
            }
            for i in 0..6 {
                if hit(self, 6 + i) {
                    if self.players[cp].powers[i] == 0 { self.give_power(cp, i); }
                    else { self.players[cp].powers[i] = (i != PW_STRENGTH) as i32; }
                    self.set_message(cp, "STSTR_BEHOLDX");
                }
            }
            if hit(self, 12) { self.set_message(cp, "STSTR_BEHOLD"); }
            else if hit(self, 13) {
                self.players[cp].weaponowned[WP_CHAINSAW] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                self.set_message(cp, "STSTR_CHOPPERS");
            } else if hit(self, 14) {
                let m = self.mobjs[self.players[cp].mo];
                self.players[cp].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y));
            }
        }
        if hit(self, 15) {
            let [a, b] = self.ui.st.cheats[15].buf.map(|c| c as i32 - 48);
            let (e, m) = if self.commercial() { (1, a * 10 + b) } else { (a, b) };
            let (me, mm) = match self.mode { GameMode::Retail => (4, 9), GameMode::Registered => (3, 9), GameMode::Shareware => (1, 9), GameMode::Commercial => (1, 34) };
            let lump = if self.commercial() { format!("MAP{m:02}") } else { format!("E{e}M{m}") };
            if e < 1 || m < 1 || e > me || m > mm || self.wad.check(&lump) < 0 { return; }
            self.set_message(cp, "STSTR_CLEV");
            self.defered_init_new(self.gameskill, e, m);
        }
    }
    fn cheat_ammo(&mut self, keys: bool) {
        let cp = self.consoleplayer;
        let p = &mut self.players[cp];
        p.armorpoints = 200; p.armortype = 2; p.weaponowned = [true; 9]; p.ammo = p.maxammo;
        if keys { p.cards = [true; 6]; }
        self.set_message(cp, if keys { "STSTR_KFAADDED" } else { "STSTR_FAADDED" });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spec01_cheat_matching() {
        let mut c = Cheat::new("iddqd", 0);
        assert!(!"iiddqd".bytes().any(|k| c.check(k)));
        let mut c = Cheat::new("iddqd", 0);
        assert!("iddqd".bytes().any(|k| c.check(k)));
        let mut c = Cheat::new("idclev", 2);
        assert!("idclev12".bytes().any(|k| c.check(k)));
        assert_eq!(&c.buf, b"12");
        assert_eq!((face_lump(8), face_lump(33), face_lump(5)), ("STFST10".into(), "STFST41".into(), "STFOUCH0".to_string()));
    }
}
