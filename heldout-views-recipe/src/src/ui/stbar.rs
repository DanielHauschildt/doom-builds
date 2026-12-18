//! Status bar (chapter 10 §1).
use super::*;
use crate::fixed::*;

const ST_Y: i32 = 168;

#[derive(Default)]
pub struct StState {
    pub firsttime: bool,
    pub statusbaron: bool,
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; 9],
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    /// palette number chosen last (-1 = forgotten)
    pub st_palette: i32,
    pub randomnumber: i32,
    lastcalc: i32,
    oldcalchealth: i32,
    /// old graphic numbers of multi icons: arms 0..6, face 6, keys 7..10 (-1 none)
    oldinum: [i32; 10],
    /// the empty bar, 320x32
    pub bg: Vec<u8>,
    pub fullscreen_last: bool,
}

impl StState {
    pub fn init(&mut self) {
        self.lastattackdown = -1;
        self.oldcalchealth = -1;
        self.st_palette = -1;
        self.bg = vec![0; 320 * 32];
        self.oldinum = [-1; 10];
    }
}

const FACE_NAMES_PER_PAIN: [&str; 8] = ["stfst{}0", "stfst{}1", "stfst{}2", "stftr{}0", "stftl{}0", "stfouch{}", "stfevl{}", "stfkill{}"];

fn face_name(i: i32) -> String {
    if i == 40 {
        return "stfgod0".into();
    }
    if i == 41 {
        return "stfdead0".into();
    }
    let p = i / 8;
    FACE_NAMES_PER_PAIN[(i % 8) as usize].replace("{}", &p.to_string())
}

impl Game {
    /// ST_initData (when the local player's body is created)
    pub fn st_init_data(&mut self) {
        let cp = self.consoleplayer;
        let st = &mut self.ui.st;
        st.firsttime = true;
        st.statusbaron = true;
        st.faceindex = 0;
        st.st_palette = -1;
        st.oldhealth = -1;
        st.oldweaponsowned = self.players[cp].weaponowned;
        st.keyboxes = [-1; 3];
        st.oldinum = [-1; 10];
        self.ui.palette = 0;
    }

    fn calc_pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        let st = &mut self.ui.st;
        if h != st.oldcalchealth {
            st.lastcalc = 8 * (((100 - h) * 5) / 101);
            st.oldcalchealth = h;
        }
        st.lastcalc
    }

    /// ST_Ticker
    pub fn st_ticker(&mut self) {
        self.ui.st.randomnumber = self.rng.m_random();
        let cp = self.consoleplayer;
        let p = self.players[cp].clone();
        for i in 0..3 {
            self.ui.st.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.ui.st.keyboxes[i] = i as i32 + 3;
            }
        }
        // face
        let painoffset = self.calc_pain_offset();
        let st = &mut self.ui.st;
        if st.priority < 10 && p.health == 0 {
            st.priority = 9;
            st.faceindex = 41;
            st.facecount = 1;
        }
        if st.priority < 9 && p.bonuscount != 0 {
            let mut grin = false;
            for i in 0..9 {
                if st.oldweaponsowned[i] != p.weaponowned[i] {
                    grin = true;
                    st.oldweaponsowned[i] = p.weaponowned[i];
                }
            }
            if grin {
                st.priority = 8;
                st.facecount = 70;
                st.faceindex = painoffset + 6;
            }
        }
        if st.priority < 8 && p.damagecount != 0 {
            if let (Some(att), Some(mo)) = (p.attacker, p.mo) {
                if att != mo {
                    st.priority = 7;
                    if p.health - st.oldhealth > 20 {
                        st.facecount = 35;
                        st.faceindex = painoffset + 5;
                    } else {
                        let m = &self.mobjs[mo as usize];
                        let a = &self.mobjs[att as usize];
                        let bad = point_to_angle2(m.x, m.y, a.x, a.y);
                        let (diff, i) = if bad > m.angle {
                            let d = bad.wrapping_sub(m.angle);
                            (d, d > ANG180)
                        } else {
                            let d = m.angle.wrapping_sub(bad);
                            (d, d <= ANG180)
                        };
                        st.facecount = 35;
                        st.faceindex = painoffset + if diff < ANG45 { 7 } else if i { 3 } else { 4 };
                    }
                }
            }
        }
        if st.priority < 7 && p.damagecount != 0 {
            if p.health - st.oldhealth > 20 {
                st.priority = 7;
                st.facecount = 35;
                st.faceindex = painoffset + 5;
            } else {
                st.priority = 6;
                st.facecount = 35;
                st.faceindex = painoffset + 7;
            }
        }
        if st.priority < 6 {
            if p.attackdown {
                if st.lastattackdown == -1 {
                    st.lastattackdown = 70;
                } else {
                    st.lastattackdown -= 1;
                    if st.lastattackdown == 0 {
                        st.priority = 5;
                        st.faceindex = painoffset + 7;
                        st.facecount = 1;
                        st.lastattackdown = 1;
                    }
                }
            } else {
                st.lastattackdown = -1;
            }
        }
        if st.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            st.priority = 4;
            st.faceindex = 40;
            st.facecount = 1;
        }
        if st.facecount == 0 {
            st.faceindex = painoffset + st.randomnumber % 3;
            st.facecount = 17;
            st.priority = 0;
        }
        st.facecount -= 1;
        // frags
        let mut f = 0;
        for i in 0..4 {
            if i != cp {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        st.fragscount = f;
        st.oldhealth = p.health;
    }

    /// §1.5: palette number for this picture
    pub fn st_palette(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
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
        if pal != self.ui.st.st_palette {
            self.ui.st.st_palette = pal;
            self.ui.palette = pal;
        }
    }

    fn st_restore(&mut self, scr: &mut Scr, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(ST_Y)..(y + h).min(200) {
            for xx in x.max(0)..(x + w).min(320) {
                let c = self.ui.st.bg[((yy - ST_Y) * 320 + xx) as usize];
                scr.put(xx as usize, yy as usize, c);
            }
        }
    }

    fn st_num(&mut self, scr: &mut Scr, x: i32, y: i32, digits: i32, mut num: i32, big: bool) {
        let pre = if big { "sttnum" } else { "stysnum" };
        let p0 = self.patch(&format!("{}0", pre));
        let (w, h) = (p0.width(), p0.height());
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
        self.st_restore(scr, x0, y, w * digits, h);
        if num == 1994 {
            return;
        }
        let mut xx = x;
        if num == 0 {
            scr.draw_patch(xx - w, y, &p0, false);
        }
        let mut n = digits;
        while num != 0 && n > 0 {
            xx -= w;
            let p = self.patch(&format!("{}{}", pre, num % 10));
            scr.draw_patch(xx, y, &p, false);
            num /= 10;
            n -= 1;
        }
        if neg {
            if let Some(m) = self.patch_opt("sttminus") {
                scr.draw_patch(xx - 8, y, &m, false);
            }
        }
    }

    fn st_multicon(&mut self, scr: &mut Scr, slot: usize, x: i32, y: i32, inum: i32, name: &str, refresh: bool) {
        let old = self.ui.st.oldinum[slot];
        if (old != inum || refresh) && inum != -1 {
            if old != -1 {
                let oname = self.ui.st.oldname(slot, old, self);
                let op = self.patch(&oname);
                self.st_restore(scr, x - op.leftoffset(), y - op.topoffset(), op.width(), op.height());
            }
            let p = self.patch(name);
            scr.draw_patch(x, y, &p, false);
            self.ui.st.oldinum[slot] = inum;
        }
    }

    /// ST_Drawer
    pub fn st_drawer(&mut self, scr: &mut Scr, fullscreen: bool, refresh: bool) {
        let st = &mut self.ui.st;
        st.statusbaron = !fullscreen || self.ui.automapactive;
        st.firsttime = st.firsttime || refresh;
        self.st_palette();
        if self.ui.st.firsttime {
            self.ui.st.firsttime = false;
            if self.ui.st.statusbaron {
                // empty bar into the background
                let mut tmp = Scr::default();
                if let Some(b) = self.patch_opt("stbar") {
                    tmp.draw_patch(0, ST_Y, &b, false);
                } else {
                    let l = self.patch("stmbarl");
                    tmp.draw_patch(0, ST_Y, &l, false);
                    let r = self.patch("stmbarr");
                    tmp.draw_patch(104, ST_Y, &r, false);
                }
                if self.netgame {
                    let f = self.patch(&format!("stfb{}", self.start_consoleplayer));
                    tmp.draw_patch(143, ST_Y, &f, false);
                }
                self.ui.st.bg.copy_from_slice(&tmp.pix[ST_Y as usize * 320..]);
                self.st_restore(scr, 0, ST_Y, 320, 32);
            }
            self.st_widgets(scr, true);
        } else if self.ui.st.statusbaron {
            self.st_widgets(scr, false);
        }
    }

    fn st_widgets(&mut self, scr: &mut Scr, refresh: bool) {
        if !self.ui.st.statusbaron {
            return;
        }
        let p = self.players[self.consoleplayer].clone();
        let dm = self.deathmatch != 0;
        let am = self.d.weaponinfo[p.readyweapon].ammo;
        let ready = if am >= 4 { 1994 } else { p.ammo[am as usize] };
        self.st_num(scr, 44, 171, 3, ready, true);
        const AY: [i32; 4] = [173, 179, 191, 185];
        for i in 0..4 {
            self.st_num(scr, 288, AY[i], 3, p.ammo[i], false);
            self.st_num(scr, 314, AY[i], 3, p.maxammo[i], false);
        }
        let pc = self.patch("sttprcnt");
        if refresh {
            scr.draw_patch(90, 171, &pc, false);
        }
        self.st_num(scr, 90, 171, 3, p.health, true);
        if refresh {
            scr.draw_patch(221, 171, &pc, false);
        }
        self.st_num(scr, 221, 171, 3, p.armorpoints, true);
        if !dm {
            if refresh {
                let a = self.patch("starms");
                scr.draw_patch(104, 168, &a, false);
            }
            for i in 0..6 {
                let owned = p.weaponowned[i + 1] as i32;
                let name = if owned == 1 { format!("stysnum{}", i + 2) } else { format!("stgnum{}", i + 2) };
                self.st_multicon(scr, i, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, owned, &name, refresh);
            }
        }
        let fi = self.ui.st.faceindex;
        self.st_multicon(scr, 6, 143, 168, fi, &face_name(fi), refresh);
        for i in 0..3 {
            let k = self.ui.st.keyboxes[i];
            if k >= 0 {
                self.st_multicon(scr, 7 + i, 239, 171 + 10 * i as i32, k, &format!("stkeys{}", k), refresh);
            }
        }
        if dm {
            let f = self.ui.st.fragscount;
            self.st_num(scr, 138, 171, 2, f, true);
        }
    }
}

impl StState {
    fn oldname(&self, slot: usize, old: i32, _g: &Game) -> String {
        match slot {
            0..=5 => {
                if old == 1 {
                    format!("stysnum{}", slot + 2)
                } else {
                    format!("stgnum{}", slot + 2)
                }
            }
            6 => face_name(old),
            _ => format!("stkeys{}", old),
        }
    }
}
