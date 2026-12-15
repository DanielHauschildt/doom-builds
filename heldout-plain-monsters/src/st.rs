//! Status bar, face, palette effects, cheats (spec/10 §10.1).
use crate::fixed::*;
use crate::game::*;
use crate::tables::*;
use crate::wad::i16at;

pub struct StatusBar {
    firsttime: bool,
    randomnumber: i32,
    oldhealth: i32,
    oldweapons: [bool; 9],
    facecount: i32,
    faceindex: i32,
    priority: i32,
    lastattackdown: i32,
    pain: (i32, i32), // cached offset, health it was computed for
    pub palette: i32,
    keyboxes: [i32; 3],
    fragscount: i32,
    faceback: usize,
    // last drawn values of the icon widgets
    old_arms: [i32; 6],
    old_face: i32,
    old_keys: [i32; 3],
    old_armsbg: bool,
    cheats: Vec<Cheat>,
}
struct Cheat {
    seq: Vec<u8>,
    params: usize,
    pos: usize,
    got: [u8; 2],
}
const CHEATS: [(&str, &str, usize); 16] = [
    ("god mode", "iddqd", 0),
    ("ammo", "idfa", 0),
    ("ammo & keys", "idkfa", 0),
    ("change music", "idmus", 2),
    ("no clipping 1", "idspispopd", 0),
    ("no clipping 2", "idclip", 0),
    ("invincibility", "idbeholdv", 0),
    ("berserk", "idbeholds", 0),
    ("invisibility", "idbeholdi", 0),
    ("radiation suit", "idbeholdr", 0),
    ("auto-map", "idbeholda", 0),
    ("lite-amp goggles", "idbeholdl", 0),
    ("behold menu", "idbehold", 0),
    ("chainsaw", "idchoppers", 0),
    ("player position", "idmypos", 0),
    ("level warp", "idclev", 2),
];
impl Cheat {
    pub fn check(&mut self, key: u8) -> bool {
        let n = self.seq.len();
        if self.pos >= n {
            self.got[self.pos - n] = key;
            self.pos += 1;
        } else if self.seq[self.pos] == key {
            self.pos += 1;
        } else {
            self.pos = 0;
        }
        if self.pos == n + self.params {
            self.pos = 0;
            return true;
        }
        false
    }
}
impl StatusBar {
    pub fn new(deh: &crate::deh::Deh) -> StatusBar {
        StatusBar {
            firsttime: true,
            randomnumber: 0,
            oldhealth: -1,
            oldweapons: [false; 9],
            facecount: 0,
            faceindex: 0,
            priority: 0,
            lastattackdown: -1,
            pain: (0, -1),
            palette: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            faceback: 0,
            old_arms: [-1; 6],
            old_face: -1,
            old_keys: [-1; 3],
            old_armsbg: false,
            cheats: CHEATS
                .iter()
                .map(|&(name, seq, params)| Cheat {
                    seq: deh.cheats.get(name).cloned().unwrap_or_else(|| seq.as_bytes().to_vec()),
                    params,
                    pos: 0,
                    got: [0; 2],
                })
                .collect(),
        }
    }
    pub fn refresh(&mut self) {
        self.firsttime = true;
    }
}
fn face_name(i: i32) -> String {
    let (p, k) = (i / 8, i % 8);
    match (i, k) {
        (40, _) => "STFGOD0".into(),
        (41, _) => "STFDEAD0".into(),
        (_, 0..=2) => format!("STFST{p}{k}"),
        (_, 3) => format!("STFTR{p}0"),
        (_, 4) => format!("STFTL{p}0"),
        (_, 5) => format!("STFOUCH{p}"),
        (_, 6) => format!("STFEVL{p}"),
        _ => format!("STFKILL{p}"),
    }
}

impl Game {
    pub fn st_start(&mut self) {
        let w = self.players[self.consoleplayer].weaponowned;
        let s = &mut self.st;
        s.firsttime = true;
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
    fn st_pain_offset(&mut self) -> i32 {
        let health = self.players[self.consoleplayer].health.min(100);
        if health != self.st.pain.1 {
            self.st.pain = (8 * ((100 - health) * 5 / 101), health);
        }
        self.st.pain.0
    }
    pub fn st_ticker(&mut self) {
        self.st.randomnumber = self.m_random();
        let p = &self.players[self.consoleplayer];
        for i in 0..3 {
            self.st.keyboxes[i] = if p.cards[i + 3] {
                i as i32 + 3
            } else if p.cards[i] {
                i as i32
            } else {
                -1
            };
        }
        self.st_update_face();
        let cp = self.consoleplayer;
        let f = self.players[cp].frags;
        self.st.fragscount = (0..4).map(|i| if i == cp { -f[i] } else { f[i] }).sum();
        self.st.oldhealth = self.players[cp].health;
    }
    fn st_update_face(&mut self) {
        let pl = self.players[self.consoleplayer].clone();
        let pain = self.st_pain_offset();
        let mo = pl.mo;
        let s = &mut self.st;
        if s.priority < 10 && pl.health == 0 {
            s.priority = 9;
            s.faceindex = 41;
            s.facecount = 1;
        }
        if s.priority < 9 && pl.bonuscount != 0 && s.oldweapons != pl.weaponowned {
            s.oldweapons = pl.weaponowned;
            s.priority = 8;
            s.facecount = 70;
            s.faceindex = pain + 6;
        }
        if s.priority < 8 && pl.damagecount != 0 && pl.attacker.is_some() && pl.attacker != mo {
            s.priority = 7;
            s.facecount = 35;
            if pl.health - s.oldhealth > 20 {
                s.faceindex = pain + 5;
            } else {
                let (m, a) = (&self.mobjs[mo.unwrap()], &self.mobjs[pl.attacker.unwrap()]);
                let bad = point_to_angle(m.x, m.y, a.x, a.y);
                let (diff, right) = if bad > m.angle {
                    let d = bad - m.angle;
                    (d, d > ANG180)
                } else {
                    let d = m.angle - bad;
                    (d, d <= ANG180)
                };
                s.faceindex = pain + if diff < ANG45 { 7 } else if right { 3 } else { 4 };
            }
        }
        if s.priority < 7 && pl.damagecount != 0 {
            s.facecount = 35;
            if pl.health - s.oldhealth > 20 {
                s.priority = 7;
                s.faceindex = pain + 5;
            } else {
                s.priority = 6;
                s.faceindex = pain + 7;
            }
        }
        if s.priority < 6 {
            if pl.attackdown {
                if s.lastattackdown == -1 {
                    s.lastattackdown = 70;
                } else {
                    s.lastattackdown -= 1;
                    if s.lastattackdown == 0 {
                        s.priority = 5;
                        s.faceindex = pain + 7;
                        s.facecount = 1;
                        s.lastattackdown = 1;
                    }
                }
            } else {
                s.lastattackdown = -1;
            }
        }
        if s.priority < 5 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVULNERABILITY] != 0) {
            s.priority = 4;
            s.faceindex = 40;
            s.facecount = 1;
        }
        if s.facecount == 0 {
            s.faceindex = pain + s.randomnumber % 3;
            s.facecount = 17;
            s.priority = 0;
        }
        s.facecount -= 1;
    }
    fn st_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            cnt = cnt.max(12 - (p.powers[PW_STRENGTH] >> 6));
        }
        let pal = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.st.palette {
            self.st.palette = pal;
            self.r.palette = pal as usize;
        }
    }

    // ------------------------------------------------------------ drawing
    /// Restores a screen rectangle of the bar from the backing screen.
    fn st_erase(&mut self, x: i32, y: i32, w: i32, h: i32) {
        let [scr, .., bg] = &mut self.r.screens;
        for row in y.max(168)..(y + h).min(200) {
            let a = (x.max(0), (x + w).min(320));
            if a.0 < a.1 {
                let d = (row * 320 + a.0) as usize..(row * 320 + a.1) as usize;
                let s = d.start - 168 * 320..d.end - 168 * 320;
                scr[d].copy_from_slice(&bg[s]);
            }
        }
    }
    fn st_erase_patch(&mut self, x: i32, y: i32, name: &str) {
        let p = self.wad.lump(name);
        let g = |o| i16at(p, o) as i32;
        let (w, h, l, t) = (g(0), g(2), g(4), g(6));
        self.st_erase(x - l, y - t, w, h);
    }
    fn st_num(&mut self, mut x: i32, y: i32, font: &str, mut width: i32, mut num: i32) {
        let p = self.wad.lump(&format!("{font}0"));
        let (w, h) = (i16at(p, 0) as i32, i16at(p, 2) as i32);
        let neg = num < 0;
        if neg {
            num = -num.max(if width == 2 { -9 } else { -99 });
        }
        self.st_erase(x - width * w, y, width * w, h);
        if num == 1994 {
            return;
        }
        if num == 0 {
            self.draw(x - w, y, &format!("{font}0"));
        }
        while num != 0 && width > 0 {
            width -= 1;
            x -= w;
            self.draw(x, y, &format!("{font}{}", num % 10));
            num /= 10;
        }
        if neg {
            self.draw(x - 8, y, "STTMINUS");
        }
    }
    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        let on = !fullscreen || self.automapactive;
        self.st.firsttime |= refresh;
        self.st_palette();
        let refresh = std::mem::take(&mut self.st.firsttime);
        if !on {
            return;
        }
        if refresh {
            self.r.draw_patch(0, 0, 4, self.wad.lump("STBAR"), false);
            if self.netgame {
                self.r.draw_patch(143, 0, 4, self.wad.lump(&format!("STFB{}", self.st.faceback)), false);
            }
            self.st_erase(0, 168, 320, 32);
        }
        let pl = self.players[self.consoleplayer].clone();
        let armson = self.deathmatch == 0;
        let ammo = WEAPONINFO[pl.readyweapon as usize].ammo;
        self.st_num(44, 171, "STTNUM", 3, if ammo == AM_NOAMMO { 1994 } else { pl.ammo[ammo as usize] });
        for (i, y) in [(0, 173), (1, 179), (2, 191), (3, 185)] {
            self.st_num(288, y, "STYSNUM", 3, pl.ammo[i]);
            self.st_num(314, y, "STYSNUM", 3, pl.maxammo[i]);
        }
        for (x, v) in [(90, pl.health), (221, pl.armorpoints)] {
            if refresh {
                self.draw(x, 171, "STTPRCNT");
            }
            self.st_num(x, 171, "STTNUM", 3, v);
        }
        if refresh || self.st.old_armsbg != armson {
            if armson {
                self.draw(104, 168, "STARMS");
            } else {
                self.st_erase_patch(104, 168, "STARMS");
            }
            self.st.old_armsbg = armson;
        }
        if armson {
            for i in 0..6usize {
                let v = pl.weaponowned[i + 1] as i32;
                let old = self.st.old_arms[i];
                if v == old && !refresh {
                    continue;
                }
                let (x, y) = (111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10);
                let name = |v| if v == 1 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                if old != -1 {
                    self.st_erase_patch(x, y, &name(old));
                }
                self.draw(x, y, &name(v));
                self.st.old_arms[i] = v;
            }
        }
        let (f, old) = (self.st.faceindex, self.st.old_face);
        if f != old || refresh {
            if old != -1 {
                self.st_erase_patch(143, 168, &face_name(old));
            }
            self.draw(143, 168, &face_name(f));
            self.st.old_face = f;
        }
        for i in 0..3 {
            let (k, old) = (self.st.keyboxes[i], self.st.old_keys[i]);
            if (k != old || refresh) && k != -1 {
                let y = 171 + 10 * i as i32;
                if old != -1 {
                    self.st_erase_patch(239, y, &format!("STKEYS{old}"));
                }
                self.draw(239, y, &format!("STKEYS{k}"));
                self.st.old_keys[i] = k;
            }
        }
        if !armson {
            self.st_num(138, 171, "STTNUM", 2, self.st.fragscount);
        }
    }

    // ------------------------------------------------------------ cheats
    /// Feeds a key press to the cheat matchers.
    pub fn st_responder(&mut self, key: i32) {
        let key = key as u8;
        let cp = self.consoleplayer;
        let mut msg: Option<String> = None;
        if !self.netgame {
            if self.st.cheats[0].check(key) {
                let p = &mut self.players[cp];
                p.cheats ^= CF_GODMODE;
                if p.cheats & CF_GODMODE != 0 {
                    p.health = 100;
                    if let Some(mo) = p.mo {
                        self.mobjs[mo].health = 100;
                    }
                    msg = Some(self.string("STSTR_DQDON"));
                } else {
                    msg = Some(self.string("STSTR_DQDOFF"));
                }
            } else if let Some(keys) = {
                let c = &mut self.st.cheats;
                if c[1].check(key) { Some(false) } else { c[2].check(key).then_some(true) }
            } {
                let p = &mut self.players[cp];
                p.armorpoints = 200;
                p.armortype = 2;
                p.weaponowned = [true; 9];
                p.ammo = p.maxammo;
                if keys {
                    p.cards = [true; 6];
                }
                msg = Some(self.string(if keys { "STSTR_KFAADDED" } else { "STSTR_FAADDED" }));
            } else if self.st.cheats[3].check(key) {
                let [a, b] = self.st.cheats[3].got.map(|c| c as i32);
                let (n, max, base) = if self.commercial() {
                    ((a - 48) * 10 + b - 48, 35, MUS_RUNNIN - 1)
                } else {
                    ((a - 49) * 9 + b - 49, 31, MUS_E1M1)
                };
                // Selections the original would abort on are refused too.
                if n > max || base + n <= 0 {
                    msg = Some(self.string("STSTR_NOMUS"));
                } else {
                    msg = Some(self.string("STSTR_MUS"));
                    self.s_change_music(base + n, true);
                }
            } else if self.st.cheats[4].check(key) || self.st.cheats[5].check(key) {
                let p = &mut self.players[cp];
                p.cheats ^= CF_NOCLIP;
                let on = p.cheats & CF_NOCLIP != 0;
                msg = Some(self.string(if on { "STSTR_NCON" } else { "STSTR_NCOFF" }));
            }
            for i in 0..6 {
                if self.st.cheats[6 + i].check(key) {
                    if self.players[cp].powers[i] == 0 {
                        self.p_give_power(cp, i);
                    } else {
                        self.players[cp].powers[i] = (i != PW_STRENGTH) as i32;
                    }
                    msg = Some(self.string("STSTR_BEHOLDX"));
                }
            }
            if self.st.cheats[12].check(key) {
                msg = Some(self.string("STSTR_BEHOLD"));
            } else if self.st.cheats[13].check(key) {
                self.players[cp].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[cp].powers[PW_INVULNERABILITY] = 1;
                msg = Some(self.string("STSTR_CHOPPERS"));
            } else if self.st.cheats[14].check(key) {
                if let Some(mo) = self.players[cp].mo {
                    let m = &self.mobjs[mo];
                    msg = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x, m.y));
                }
            }
        }
        if self.st.cheats[15].check(key) {
            let [a, b] = self.st.cheats[15].got.map(|c| c as i32 - 48);
            let (e, m) = if self.commercial() { (1, a * 10 + b) } else { (a, b) };
            let (me, mm) = match self.gamemode {
                GameMode::Retail => (4, 9),
                GameMode::Registered => (3, 9),
                GameMode::Shareware => (1, 9),
                GameMode::Commercial => (1, 34),
            };
            let lump = if self.commercial() { format!("MAP{m:02}") } else { format!("E{e}M{m}") };
            if (1..=me).contains(&e) && (1..=mm).contains(&m) && self.wad.check(&lump) >= 0 {
                msg = Some(self.string("STSTR_CLEV"));
                self.g_defered_init_new(self.gameskill, e, m);
            }
        }
        if msg.is_some() {
            self.players[cp].message = msg;
        }
    }
}
