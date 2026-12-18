// Status bar (spec chapter 10 §1).
use crate::defs::*;
use crate::fixed::*;
use crate::game::*;
use crate::video::patch_dims;

const ST_Y: i32 = 168;
const FACESTRIDE: i32 = 8;
const TURNOFFSET: i32 = 3;
const OUCHOFFSET: i32 = 5;
const EVILGRINOFFSET: i32 = 6;
const RAMPAGEOFFSET: i32 = 7;
const GODFACE: i32 = 40;
const DEADFACE: i32 = 41;
const LARGEAMMO: i32 = 1994;

pub struct StState {
    // face
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub randomnumber: i32,
    // widgets
    pub firsttime: bool,
    pub statusbaron: bool,
    pub keyboxes: [i32; 3],
    pub fragscount: i32,
    pub ready_ammo: i32, // ammo index or -1 for none
    pub old_arms: [i32; 6],
    pub old_face: i32,
    pub old_keys: [i32; 3],
    pub old_armsbg: bool,
    pub palette: i32,
    pub faceback: i32,
    pub lastfullscreen: bool,
}

impl Default for StState {
    fn default() -> Self {
        StState {
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; NUMWEAPONS],
            randomnumber: 0,
            firsttime: true,
            statusbaron: true,
            keyboxes: [-1; 3],
            fragscount: 0,
            ready_ammo: -1,
            old_arms: [-1; 6],
            old_face: -1,
            old_keys: [-1; 3],
            old_armsbg: false,
            palette: -1,
            faceback: 0,
            lastfullscreen: false,
        }
    }
}

fn face_names() -> Vec<String> {
    let mut v = vec![];
    for i in 0..5 {
        for j in 0..3 {
            v.push(format!("STFST{}{}", i, j));
        }
        v.push(format!("STFTR{}0", i));
        v.push(format!("STFTL{}0", i));
        v.push(format!("STFOUCH{}", i));
        v.push(format!("STFEVL{}", i));
        v.push(format!("STFKILL{}", i));
    }
    v.push("STFGOD0".into());
    v.push("STFDEAD0".into());
    v
}

impl Game {
    pub fn st_init(&mut self) {
        self.ui.st.faceback = self.consoleplayer as i32;
    }

    /// The local player's body was created (spec 10 §1.4).
    pub fn st_start(&mut self) {
        let st = &mut self.ui.st;
        st.firsttime = true;
        st.statusbaron = true;
        st.faceindex = 0;
        st.palette = -1;
        st.oldhealth = -1;
        st.oldweaponsowned = self.players[self.consoleplayer].weaponowned;
        st.keyboxes = [-1; 3];
        st.old_arms = [-1; 6];
        st.old_face = -1;
        st.old_keys = [-1; 3];
        self.video.palette = 0;
    }

    fn pain_offset(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        FACESTRIDE * (((100 - h) * 5) / 101)
    }

    pub fn st_ticker(&mut self) {
        self.ui.st.randomnumber = self.rng.m_random();
        let cp = self.consoleplayer;
        let pl = &self.players[cp];
        let ammo = self.weaponinfo[pl.readyweapon as usize].ammo;
        self.ui.st.ready_ammo = if ammo == AM_NOAMMO { -1 } else { ammo };
        for i in 0..3 {
            self.ui.st.keyboxes[i] = if pl.cards[i] { i as i32 } else { -1 };
            if pl.cards[i + 3] {
                self.ui.st.keyboxes[i] = i as i32 + 3;
            }
        }
        self.update_face();
        let pl = &self.players[cp];
        let mut f = 0;
        for i in 0..4 {
            if i != cp {
                f += pl.frags[i];
            } else {
                f -= pl.frags[i];
            }
        }
        self.ui.st.fragscount = f;
        self.ui.st.oldhealth = self.players[cp].health;
    }

    fn update_face(&mut self) {
        let cp = self.consoleplayer;
        let pain = self.pain_offset();
        let pl = &self.players[cp];
        let st = &mut self.ui.st;
        if st.priority < 10 && pl.health == 0 {
            st.priority = 9;
            st.faceindex = DEADFACE;
            st.facecount = 1;
        }
        if st.priority < 9 && pl.bonuscount != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if st.oldweaponsowned[i] != pl.weaponowned[i] {
                    grin = true;
                    st.oldweaponsowned[i] = pl.weaponowned[i];
                }
            }
            if grin {
                st.priority = 8;
                st.facecount = 70;
                st.faceindex = pain + EVILGRINOFFSET;
            }
        }
        if st.priority < 8 && pl.damagecount != 0 {
            if let Some(att) = pl.attacker {
                if Some(att) != pl.mo {
                    st.priority = 7;
                    if pl.health - st.oldhealth > 20 {
                        st.facecount = 35;
                        st.faceindex = pain + OUCHOFFSET;
                    } else {
                        let mo = &self.mobjs[pl.mo.unwrap() as usize];
                        let a = &self.mobjs[att as usize];
                        let badguyangle = point_to_angle2(mo.x, mo.y, a.x, a.y);
                        let (diffang, i) = if badguyangle > mo.angle {
                            let d = badguyangle.wrapping_sub(mo.angle);
                            (d, d > ANG180)
                        } else {
                            let d = mo.angle.wrapping_sub(badguyangle);
                            (d, d <= ANG180)
                        };
                        st.facecount = 35;
                        st.faceindex = pain;
                        if diffang < ANG45 {
                            st.faceindex += RAMPAGEOFFSET;
                        } else if i {
                            st.faceindex += TURNOFFSET;
                        } else {
                            st.faceindex += TURNOFFSET + 1;
                        }
                    }
                }
            }
        }
        if st.priority < 7 && pl.damagecount != 0 {
            if pl.health - st.oldhealth > 20 {
                st.priority = 7;
                st.facecount = 35;
                st.faceindex = pain + OUCHOFFSET;
            } else {
                st.priority = 6;
                st.facecount = 35;
                st.faceindex = pain + RAMPAGEOFFSET;
            }
        }
        if st.priority < 6 {
            if pl.attackdown {
                if st.lastattackdown == -1 {
                    st.lastattackdown = 70;
                } else {
                    st.lastattackdown -= 1;
                    if st.lastattackdown == 0 {
                        st.priority = 5;
                        st.faceindex = pain + RAMPAGEOFFSET;
                        st.facecount = 1;
                        st.lastattackdown = 1;
                    }
                }
            } else {
                st.lastattackdown = -1;
            }
        }
        if st.priority < 5 && (pl.cheats & CF_GODMODE != 0 || pl.powers[PW_INVULNERABILITY] != 0) {
            st.priority = 4;
            st.faceindex = GODFACE;
            st.facecount = 1;
        }
        if st.facecount == 0 {
            st.faceindex = pain + st.randomnumber % 3;
            st.facecount = 17;
            st.priority = 0;
        }
        st.facecount -= 1;
    }

    /// Chooses the palette of the picture (spec 10 §1.5).
    pub fn st_palette_stuff(&mut self) {
        let pl = &self.players[self.consoleplayer];
        let mut cnt = pl.damagecount;
        if pl.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (pl.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let palette = if cnt != 0 {
            ((cnt + 7) >> 3).min(7) + 1
        } else if pl.bonuscount != 0 {
            ((pl.bonuscount + 7) >> 3).min(3) + 9
        } else if pl.powers[PW_IRONFEET] > 4 * 32 || pl.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if palette != self.ui.st.palette {
            self.ui.st.palette = palette;
            self.video.palette = palette as usize;
        }
    }

    fn st_patch(&mut self, x: i32, y: i32, name: &str) {
        self.video.draw_patch(&self.wad, x, y, name);
    }

    fn patch_field(&self, name: &str) -> (i32, i32, i32, i32) {
        let l = self.wad.check_num_for_name(name).unwrap_or_else(|| crate::wad::fatal(&format!("W_GetNumForName: {} not found!", name)));
        patch_dims(self.wad.lump(l))
    }

    fn draw_num(&mut self, x: i32, y: i32, mut num: i32, digits: i32, font: &str) {
        let (w, h, _, _) = self.patch_field(&format!("{}0", font));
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
        self.video.copy_from_bar(x0, y, w * digits, h);
        if num == LARGEAMMO {
            return;
        }
        let mut xx = x;
        if num == 0 {
            self.st_patch(xx - w, y, &format!("{}0", font));
        }
        let mut n = digits;
        while num != 0 && n > 0 {
            xx -= w;
            self.st_patch(xx, y, &format!("{}{}", font, num % 10));
            num /= 10;
            n -= 1;
        }
        if neg && self.wad.check_num_for_name("STTMINUS").is_some() {
            self.st_patch(xx - 8, y, "STTMINUS");
        }
    }

    fn multicon(&mut self, x: i32, y: i32, new: i32, old: i32, refresh: bool, name: &dyn Fn(i32) -> String) -> i32 {
        if (old != new || refresh) && new != -1 {
            if old != -1 {
                let (w, h, lo, to) = self.patch_field(&name(old));
                self.video.copy_from_bar(x - lo, y - to, w, h);
            }
            self.st_patch(x, y, &name(new));
            return new;
        }
        old
    }

    fn refresh_background(&mut self) {
        if !self.ui.st.statusbaron {
            return;
        }
        let mut bg = std::mem::take(&mut self.video.bar_bg);
        if let Some(l) = self.wad.check_num_for_name("STBAR") {
            crate::video::draw_patch_buf(&mut bg, 320, 32, 0, 0, self.wad.lump(l), false, "STBAR");
        } else {
            let l = self.wad.get_num_for_name("STMBARL");
            crate::video::draw_patch_buf(&mut bg, 320, 32, 0, 0, self.wad.lump(l), false, "STMBARL");
            let r = self.wad.get_num_for_name("STMBARR");
            crate::video::draw_patch_buf(&mut bg, 320, 32, 104, 0, self.wad.lump(r), false, "STMBARR");
        }
        if self.netgame {
            let n = format!("STFB{}", self.ui.st.faceback);
            let l = self.wad.get_num_for_name(&n);
            crate::video::draw_patch_buf(&mut bg, 320, 32, 143, 0, self.wad.lump(l), false, &n);
        }
        self.video.screen[168 * 320..].copy_from_slice(&bg);
        self.video.bar_bg = bg;
    }

    fn draw_widgets(&mut self, refresh: bool) {
        let on = self.ui.st.statusbaron;
        let armson = on && self.deathmatch == 0;
        let fragson = self.deathmatch != 0 && on;
        let pl = self.players[self.consoleplayer].clone();
        if on {
            let ra = self.ui.st.ready_ammo;
            let v = if ra < 0 { LARGEAMMO } else { pl.ammo[ra as usize] };
            self.draw_num(44, 171, v, 3, "STTNUM");
            const AY: [i32; 4] = [173, 179, 191, 185];
            for i in 0..4 {
                self.draw_num(288, AY[i], pl.ammo[i], 3, "STYSNUM");
                self.draw_num(314, AY[i], pl.maxammo[i], 3, "STYSNUM");
            }
            if refresh {
                self.st_patch(90, 171, "STTPRCNT");
            }
            self.draw_num(90, 171, pl.health, 3, "STTNUM");
            if refresh {
                self.st_patch(221, 171, "STTPRCNT");
            }
            self.draw_num(221, 171, pl.armorpoints, 3, "STTNUM");
            // arms background
            let notdm = self.deathmatch == 0;
            if self.ui.st.old_armsbg != notdm || refresh {
                if notdm {
                    self.st_patch(104, 168, "STARMS");
                } else {
                    let (w, h, lo, to) = self.patch_field("STARMS");
                    self.video.copy_from_bar(104 - lo, 168 - to, w, h);
                }
                self.ui.st.old_armsbg = notdm;
            }
        }
        if armson {
            for i in 0..6 {
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                let new = pl.weaponowned[i + 1] as i32;
                let old = self.ui.st.old_arms[i];
                let n = i as i32 + 2;
                let r = self.multicon(x, y, new, old, refresh, &|v| if v != 0 { format!("STYSNUM{}", n) } else { format!("STGNUM{}", n) });
                self.ui.st.old_arms[i] = r;
            }
        }
        if on {
            let names = face_names();
            let new = self.ui.st.faceindex;
            let old = self.ui.st.old_face;
            let r = self.multicon(143, 168, new, old, refresh, &|v| names[v as usize].clone());
            self.ui.st.old_face = r;
            for i in 0..3 {
                let new = self.ui.st.keyboxes[i];
                let old = self.ui.st.old_keys[i];
                let r = self.multicon(239, 171 + 10 * i as i32, new, old, refresh, &|v| format!("STKEYS{}", v));
                self.ui.st.old_keys[i] = r;
            }
        }
        if fragson {
            let f = self.ui.st.fragscount;
            self.draw_num(138, 171, f, 2, "STTNUM");
        }
    }

    /// Draws the status bar (spec 10 §1.2). `fullscreen`: the view is 320x200.
    pub fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.ui.st.statusbaron = !fullscreen || self.automapactive;
        self.ui.st.firsttime = self.ui.st.firsttime || refresh;
        self.st_palette_stuff();
        if self.ui.st.firsttime {
            self.ui.st.firsttime = false;
            self.refresh_background();
            self.draw_widgets(true);
        } else {
            self.draw_widgets(false);
        }
    }
}
