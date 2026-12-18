//! Status bar (10 §1).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::render::SCREENWIDTH;

#[derive(Clone, Debug)]
pub struct StData {
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub painhealth: i32,
    pub lastcalc: i32,
    pub oldweaponsowned: [bool; 9],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub randomnumber: i32,
    pub firsttime: bool,
    pub palette: i32,
    pub statusbaron: bool,
    pub old_arms: [i32; 6],
    pub old_face: i32,
    pub old_keys: [i32; 3],
    pub old_armsbg: i32,
    pub bg: Vec<u8>,
    pub faceback: i32,
    pub want_palette: i32,
}

impl Default for StData {
    fn default() -> Self {
        StData {
            faceindex: 0, facecount: 0, priority: 0, lastattackdown: -1, oldhealth: -1, painhealth: -1, lastcalc: 0,
            oldweaponsowned: [false; 9], keyboxes: [-1; 3], fragscount: 0, randomnumber: 0, firsttime: true, palette: -1,
            statusbaron: true, old_arms: [-1; 6], old_face: -1, old_keys: [-1; 3], old_armsbg: -1, bg: Vec::new(), faceback: 0, want_palette: 0,
        }
    }
}

const FACESTRIDE: i32 = 8;

impl Game {
    pub fn st_start(&mut self) {
        let p = &self.players[self.consoleplayer];
        let st = &mut self.ui.st;
        st.palette = -1;
        st.want_palette = 0;
        st.firsttime = true;
        st.faceindex = 0;
        st.oldhealth = -1;
        st.oldweaponsowned = p.weaponowned;
        st.keyboxes = [-1; 3];
        st.old_arms = [-1; 6];
        st.old_face = -1;
        st.old_keys = [-1; 3];
        st.old_armsbg = -1;
        self.ui.palette_reset = true;
    }

    fn calc_pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        let st = &mut self.ui.st;
        if h != st.painhealth {
            st.lastcalc = FACESTRIDE * (((100 - h) * 5) / 101);
            st.painhealth = h;
        }
        st.lastcalc
    }

    pub fn st_view_changed(&mut self) { self.ui.st.firsttime = true; }

    pub fn st_ticker(&mut self) {
        self.ui.st.randomnumber = self.rng.m_random();
        let cp = self.consoleplayer;
        // keys
        for i in 0..3 {
            let p = &self.players[cp];
            self.ui.st.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] { self.ui.st.keyboxes[i] = i as i32 + 3; }
        }
        self.update_face();
        let p = &self.players[cp];
        let mut f = 0;
        for i in 0..MAXPLAYERS { if i != cp { f += p.frags[i]; } else { f -= p.frags[i]; } }
        self.ui.st.fragscount = f;
        self.ui.st.oldhealth = self.players[cp].health;
    }

    fn update_face(&mut self) {
        let cp = self.consoleplayer;
        let p = self.players[cp].clone();
        if self.ui.st.priority < 10 && p.health == 0 {
            let st = &mut self.ui.st;
            st.priority = 9;
            st.faceindex = 41;
            st.facecount = 1;
        }
        if self.ui.st.priority < 9 && p.bonuscount != 0 {
            let mut grin = false;
            for i in 0..9 {
                if self.ui.st.oldweaponsowned[i] != p.weaponowned[i] {
                    grin = true;
                    self.ui.st.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if grin {
                let o = self.calc_pain_offset();
                let st = &mut self.ui.st;
                st.priority = 8;
                st.facecount = 70;
                st.faceindex = o + 6;
            }
        }
        if self.ui.st.priority < 8 && p.damagecount != 0 {
            if let Some(att) = p.attacker {
                if Some(att) != p.mo {
                    let o = self.calc_pain_offset();
                    self.ui.st.priority = 7;
                    if p.health - self.ui.st.oldhealth > 20 {
                        self.ui.st.facecount = 35;
                        self.ui.st.faceindex = o + 5;
                    } else {
                        let mo = &self.mobjs[p.mo.unwrap()];
                        let a = &self.mobjs[att];
                        let bad = point_to_angle2(mo.x, mo.y, a.x, a.y);
                        let (diff, i) = if bad > mo.angle { let d = bad.wrapping_sub(mo.angle); (d, d > ANG180) } else { let d = mo.angle.wrapping_sub(bad); (d, d <= ANG180) };
                        self.ui.st.facecount = 35;
                        self.ui.st.faceindex = o + if diff < ANG45 { 7 } else if i { 3 } else { 4 };
                    }
                }
            }
        }
        if self.ui.st.priority < 7 && p.damagecount != 0 {
            let o = self.calc_pain_offset();
            let st = &mut self.ui.st;
            if p.health - st.oldhealth > 20 {
                st.priority = 7;
                st.facecount = 35;
                st.faceindex = o + 5;
            } else {
                st.priority = 6;
                st.facecount = 35;
                st.faceindex = o + 7;
            }
        }
        if self.ui.st.priority < 6 {
            if p.attackdown {
                if self.ui.st.lastattackdown == -1 {
                    self.ui.st.lastattackdown = 70;
                } else {
                    self.ui.st.lastattackdown -= 1;
                    if self.ui.st.lastattackdown == 0 {
                        let o = self.calc_pain_offset();
                        let st = &mut self.ui.st;
                        st.priority = 5;
                        st.faceindex = o + 7;
                        st.facecount = 1;
                        st.lastattackdown = 1;
                    }
                }
            } else {
                self.ui.st.lastattackdown = -1;
            }
        }
        if self.ui.st.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            let st = &mut self.ui.st;
            st.priority = 4;
            st.faceindex = 40;
            st.facecount = 1;
        }
        if self.ui.st.facecount == 0 {
            let o = self.calc_pain_offset();
            let st = &mut self.ui.st;
            st.faceindex = o + st.randomnumber % 3;
            st.facecount = 17;
            st.priority = 0;
        }
        self.ui.st.facecount -= 1;
    }

    fn face_name(i: i32) -> String {
        if i == 40 { return "STFGOD0".into(); }
        if i == 41 { return "STFDEAD0".into(); }
        let p = i / FACESTRIDE;
        match i % FACESTRIDE {
            0 | 1 | 2 => format!("STFST{}{}", p, i % FACESTRIDE),
            3 => format!("STFTR{}0", p),
            4 => format!("STFTL{}0", p),
            5 => format!("STFOUCH{}", p),
            6 => format!("STFEVL{}", p),
            _ => format!("STFKILL{}", p),
        }
    }

    /// Palette for this picture (10 §1.5).
    pub fn st_palette(&self) -> i32 {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt { cnt = bzc; }
        }
        if cnt != 0 {
            let pal = ((cnt + 7) >> 3).min(7);
            if self.version == GameVersion::Chex { 13 } else { pal + 1 }
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        }
    }

    fn st_bg_restore(&mut self, x: i32, y: i32, w: i32, h: i32) {
        if y - 168 < 0 { fatal("drawNum: n->y - ST_Y < 0"); }
        let bg = std::mem::take(&mut self.ui.st.bg);
        if !bg.is_empty() { Game::copy_rect(&bg, &mut self.r.screen, x, y, w, h); }
        self.ui.st.bg = bg;
    }

    fn st_draw_num(&mut self, x: i32, y: i32, digits: i32, mut num: i32, big: bool) {
        let prefix = if big { "STTNUM" } else { "STYSNUM" };
        let p0 = self.patch_info_name(&format!("{}0", prefix));
        let (w, h) = (p0.width, p0.height);
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 { num = -9; } else if digits == 3 && num < -99 { num = -99; }
            num = -num;
        }
        let mut xx = x - digits * w;
        self.st_bg_restore(xx, y, w * digits, h);
        if num == 1994 { return; }
        xx = x;
        if num == 0 { self.draw_patch(xx - w, y, &format!("{}0", prefix)); }
        let mut d = digits;
        while num != 0 && d > 0 {
            xx -= w;
            self.draw_patch(xx, y, &format!("{}{}", prefix, num % 10));
            num /= 10;
            d -= 1;
        }
        if neg && self.wad.check_num("STTMINUS").is_some() { self.draw_patch(xx - 8, y, "STTMINUS"); }
    }

    fn st_mult_icon(&mut self, x: i32, y: i32, old: i32, new: i32, name: &dyn Fn(i32) -> String, refresh: bool) -> i32 {
        if (old != new || refresh) && new != -1 {
            if old != -1 {
                let pi = self.patch_info_name(&name(old));
                self.st_bg_restore(x - pi.left, y - pi.top, pi.width, pi.height);
            }
            self.draw_patch(x, y, &name(new));
            return new;
        }
        old
    }

    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.ui.st.statusbaron = !fullscreen || self.automapactive;
        self.ui.st.firsttime = self.ui.st.firsttime || refresh;
        self.ui.st.want_palette = self.st_palette();
        if self.ui.st.bg.is_empty() { self.st_make_bg(); }
        let refresh = if self.ui.st.firsttime {
            self.ui.st.firsttime = false;
            if self.ui.st.statusbaron {
                let bg = std::mem::take(&mut self.ui.st.bg);
                Game::copy_rect(&bg, &mut self.r.screen, 0, 168, 320, 32);
                self.ui.st.bg = bg;
            }
            true
        } else { false };
        if !self.ui.st.statusbaron { return; }
        let cp = self.consoleplayer;
        let p = self.players[cp].clone();
        let dm = self.opts.deathmatch != 0;
        let ammo_t = self.weaponinfo[p.readyweapon as usize].ammo;
        let ready = if ammo_t >= 0 && (ammo_t as usize) < NUMAMMO { p.ammo[ammo_t as usize] } else { 1994 };
        self.st_draw_num(44, 171, 3, ready, true);
        let ys = [173, 179, 191, 185];
        for i in 0..4 {
            self.st_draw_num(288, ys[i], 3, p.ammo[i], false);
            self.st_draw_num(314, ys[i], 3, p.maxammo[i], false);
        }
        if refresh { self.draw_patch(90, 171, "STTPRCNT"); }
        self.st_draw_num(90, 171, 3, p.health, true);
        if refresh { self.draw_patch(221, 171, "STTPRCNT"); }
        self.st_draw_num(221, 171, 3, p.armorpoints, true);
        // arms background
        let armsbg = (!dm) as i32;
        if self.ui.st.old_armsbg != armsbg || refresh {
            if armsbg != 0 { self.draw_patch(104, 168, "STARMS"); } else {
                let pi = self.patch_info_name("STARMS");
                self.st_bg_restore(104 - pi.left, 168 - pi.top, pi.width, pi.height);
            }
            self.ui.st.old_armsbg = armsbg;
        }
        if !dm {
            for i in 0..6 {
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                let new = p.weaponowned[i + 1] as i32;
                let old = self.ui.st.old_arms[i];
                let n = i + 2;
                self.ui.st.old_arms[i] = self.st_mult_icon(x, y, old, new, &|v| if v != 0 { format!("STYSNUM{}", n) } else { format!("STGNUM{}", n) }, refresh);
            }
        }
        let old = self.ui.st.old_face;
        let fi = self.ui.st.faceindex;
        self.ui.st.old_face = self.st_mult_icon(143, 168, old, fi, &|v| Game::face_name(v), refresh);
        for i in 0..3 {
            let old = self.ui.st.old_keys[i];
            let k = self.ui.st.keyboxes[i];
            self.ui.st.old_keys[i] = self.st_mult_icon(239, 171 + 10 * i as i32, old, k, &|v| format!("STKEYS{}", v), refresh);
        }
        if dm {
            let f = self.ui.st.fragscount;
            self.st_draw_num(138, 171, 2, f, true);
        }
    }

    fn st_make_bg(&mut self) {
        let mut bg = vec![0u8; SCREENWIDTH * 200];
        if let Some(l) = self.wad.check_num("STBAR") {
            let p = self.wad.lump(l).to_vec();
            Game::draw_patch_buf(&mut bg, &p, 0, 168, false);
        } else {
            let p = self.wad.lump_name("STMBARL").to_vec();
            Game::draw_patch_buf(&mut bg, &p, 0, 168, false);
            let p = self.wad.lump_name("STMBARR").to_vec();
            Game::draw_patch_buf(&mut bg, &p, 104, 168, false);
        }
        if self.opts.netgame {
            let n = format!("STFB{}", self.ui.st.faceback);
            if let Some(l) = self.wad.check_num(&n) {
                let p = self.wad.lump(l).to_vec();
                Game::draw_patch_buf(&mut bg, &p, 143, 168, false);
            }
        }
        self.ui.st.bg = bg;
    }
}
