// Status bar (chapter 10 §1).
use crate::defs::*;
use crate::game::Game;
use crate::math::*;

const ST_Y: i32 = 168;
const AMMO_Y: [i32; 4] = [173, 179, 191, 185]; // clip, shell, cell, missile
const KEY_Y: [i32; 3] = [171, 181, 191];
const TICRATE_TURN: i32 = 35;

#[derive(Default)]
pub struct StState {
    /// the empty bar, 320 x 32
    bg: Vec<u8>,
    firsttime: bool,
    statusbaron: bool,
    stopped: bool,
    pub(crate) faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    randomnumber: i32,
    oldweaponsowned: [bool; NUMWEAPONS],
    keyboxes: [i32; 3],
    fragscount: i32,
    arms_old: [i32; 6],
    face_old: i32,
    keys_old: [i32; 3],
    /// palette number set last, -1 = forgotten
    pub(crate) palette: i32,
    faceback: usize,
    // graphics
    tallnum: [usize; 10],
    shortnum: [usize; 10],
    graynum: [usize; 10],
    minus: Option<usize>,
    percent: usize,
    armsbg: usize,
    faces: Vec<usize>,
    keys: [usize; 6],
    sbar: Option<usize>,
    sbar_l: usize,
    sbar_r: usize,
}

impl Game {
    pub(crate) fn st_init(&mut self) {
        let mut s = StState::default();
        s.bg = vec![0; 320 * 32];
        s.stopped = true;
        s.lastattackdown = -1;
        s.palette = -1;
        s.faceback = self.consoleplayer;
        for i in 0..10 {
            s.tallnum[i] = self.lump_num(&format!("STTNUM{}", i));
            s.shortnum[i] = self.lump_num(&format!("STYSNUM{}", i));
        }
        for i in 2..8 {
            s.graynum[i] = self.lump_num(&format!("STGNUM{}", i));
        }
        s.minus = self.wad.check("STTMINUS");
        s.percent = self.lump_num("STTPRCNT");
        s.armsbg = self.lump_num("STARMS");
        for i in 0..6 {
            s.keys[i] = self.lump_num(&format!("STKEYS{}", i));
        }
        for p in 0..5 {
            for j in 0..3 {
                s.faces.push(self.lump_num(&format!("STFST{}{}", p, j)));
            }
            s.faces.push(self.lump_num(&format!("STFTR{}0", p)));
            s.faces.push(self.lump_num(&format!("STFTL{}0", p)));
            s.faces.push(self.lump_num(&format!("STFOUCH{}", p)));
            s.faces.push(self.lump_num(&format!("STFEVL{}", p)));
            s.faces.push(self.lump_num(&format!("STFKILL{}", p)));
        }
        s.faces.push(self.lump_num("STFGOD0"));
        s.faces.push(self.lump_num("STFDEAD0"));
        s.sbar = self.wad.check("STBAR");
        if s.sbar.is_none() {
            s.sbar_l = self.lump_num("STMBARL");
            s.sbar_r = self.lump_num("STMBARR");
        }
        self.ui.st = s;
    }

    /// the local player's body was created (§1.2, §1.4, §1.5)
    pub fn st_start(&mut self) {
        if !self.ui.st.stopped {
            self.palette_index = 0;
            self.ui.st.stopped = true;
        }
        self.palette_index = 0;
        let pn = self.consoleplayer;
        let s = &mut self.ui.st;
        s.palette = -1;
        s.firsttime = true;
        s.statusbaron = true;
        s.faceindex = 0;
        s.oldhealth = -1;
        s.oldweaponsowned = self.players[pn].weaponowned;
        s.keyboxes = [-1; 3];
        s.arms_old = [-1; 6];
        s.face_old = -1;
        s.keys_old = [-1; 3];
        s.stopped = false;
    }

    /// the end of a level sets palette 0 and forgets the number (§1.5)
    pub(crate) fn st_level_end(&mut self) {
        self.palette_index = 0;
        self.ui.st.palette = -1;
    }

    pub fn st_view_changed(&mut self) {
        // the bar always shows the local player; nothing changes
    }

    fn st_pain_offset(&self) -> i32 {
        let h = self.players[self.consoleplayer].health.min(100);
        8 * (((100 - h) * 5) / 101)
    }

    pub fn st_ticker(&mut self) {
        // one display draw, always (§1.4)
        self.ui.st.randomnumber = self.rng.m_random();
        let pn = self.consoleplayer;
        // keys
        for i in 0..3 {
            let p = &self.players[pn];
            let mut k = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                k = i as i32 + 3;
            }
            self.ui.st.keyboxes[i] = k;
        }
        self.st_update_face();
        // frags
        let p = &self.players[pn];
        let mut f = 0;
        for i in 0..MAXPLAYERS {
            if i != pn {
                f += p.frags[i];
            } else {
                f -= p.frags[i];
            }
        }
        self.ui.st.fragscount = f;
        self.ui.st.oldhealth = self.players[pn].health;
    }

    fn st_update_face(&mut self) {
        let pn = self.consoleplayer;
        if self.ui.st.priority < 10 && self.players[pn].health == 0 {
            let s = &mut self.ui.st;
            s.priority = 9;
            s.faceindex = 41;
            s.facecount = 1;
        }
        if self.ui.st.priority < 9 && self.players[pn].bonuscount != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if self.ui.st.oldweaponsowned[i] != self.players[pn].weaponowned[i] {
                    grin = true;
                    self.ui.st.oldweaponsowned[i] = self.players[pn].weaponowned[i];
                }
            }
            if grin {
                let po = self.st_pain_offset();
                let s = &mut self.ui.st;
                s.priority = 8;
                s.facecount = 70;
                s.faceindex = po + 6;
            }
        }
        if self.ui.st.priority < 8 {
            let p = &self.players[pn];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo && p.mo.is_some() {
                let po = self.st_pain_offset();
                let much = p.health - self.ui.st.oldhealth > 20;
                let me = &self.mobjs[p.mo.unwrap() as usize];
                let at = &self.mobjs[p.attacker.unwrap() as usize];
                let idx = if much {
                    po + 5
                } else {
                    let bad = point_to_angle2(me.x, me.y, at.x, at.y);
                    let (diff, i) = if bad > me.angle {
                        let d = bad.wrapping_sub(me.angle);
                        (d, d > ANG180)
                    } else {
                        let d = me.angle.wrapping_sub(bad);
                        (d, d <= ANG180)
                    };
                    if diff < ANG45 {
                        po + 7
                    } else if i {
                        po + 3
                    } else {
                        po + 4
                    }
                };
                let s = &mut self.ui.st;
                s.priority = 7;
                s.facecount = TICRATE_TURN;
                s.faceindex = idx;
            }
        }
        if self.ui.st.priority < 7 && self.players[pn].damagecount != 0 {
            let po = self.st_pain_offset();
            let much = self.players[pn].health - self.ui.st.oldhealth > 20;
            let s = &mut self.ui.st;
            if much {
                s.priority = 7;
                s.faceindex = po + 5;
            } else {
                s.priority = 6;
                s.faceindex = po + 7;
            }
            s.facecount = TICRATE_TURN;
        }
        if self.ui.st.priority < 6 {
            if self.players[pn].attackdown {
                if self.ui.st.lastattackdown == -1 {
                    self.ui.st.lastattackdown = 70;
                } else {
                    self.ui.st.lastattackdown -= 1;
                    if self.ui.st.lastattackdown == 0 {
                        let po = self.st_pain_offset();
                        let s = &mut self.ui.st;
                        s.priority = 5;
                        s.faceindex = po + 7;
                        s.facecount = 1;
                        s.lastattackdown = 1;
                    }
                }
            } else {
                self.ui.st.lastattackdown = -1;
            }
        }
        if self.ui.st.priority < 5 {
            let p = &self.players[pn];
            if p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0 {
                let s = &mut self.ui.st;
                s.priority = 4;
                s.faceindex = 40;
                s.facecount = 1;
            }
        }
        if self.ui.st.facecount == 0 {
            let po = self.st_pain_offset();
            let s = &mut self.ui.st;
            s.faceindex = po + s.randomnumber % 3;
            s.facecount = 17;
            s.priority = 0;
        }
        self.ui.st.facecount -= 1;
    }

    // ---------------- drawing ----------------

    fn st_palette_stuff(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt {
                cnt = bzc;
            }
        }
        let pal = if cnt != 0 {
            if self.version == GameVersion::Chex {
                13
            } else {
                ((cnt + 7) >> 3).min(7) + 1
            }
        } else if p.bonuscount != 0 {
            ((p.bonuscount + 7) >> 3).min(3) + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else {
            0
        };
        if pal != self.ui.st.palette {
            self.ui.st.palette = pal;
            self.palette_index = pal as usize;
        }
    }

    pub(crate) fn st_drawer(&mut self, fullscreen: bool, refresh: bool) {
        self.ui.st.statusbaron = !fullscreen || self.automapactive;
        self.ui.st.firsttime = self.ui.st.firsttime || refresh;
        self.st_palette_stuff();
        if self.ui.st.firsttime {
            self.ui.st.firsttime = false;
            if self.ui.st.statusbaron {
                let mut bg = std::mem::take(&mut self.ui.st.bg);
                match self.ui.st.sbar {
                    Some(l) => crate::ui::draw_patch_buf(&mut bg, 320, 32, 0, 0, self.wad.data(l), false, true),
                    None => {
                        crate::ui::draw_patch_buf(&mut bg, 320, 32, 0, 0, self.wad.data(self.ui.st.sbar_l), false, true);
                        crate::ui::draw_patch_buf(&mut bg, 320, 32, 104, 0, self.wad.data(self.ui.st.sbar_r), false, true);
                    }
                }
                if self.netgame {
                    let l = self.lump_num(&format!("STFB{}", self.ui.st.faceback));
                    crate::ui::draw_patch_buf(&mut bg, 320, 32, 143, 0, self.wad.data(l), false, true);
                }
                self.screen[(ST_Y * 320) as usize..].copy_from_slice(&bg);
                self.ui.st.bg = bg;
            }
            self.st_draw_widgets(true);
        } else {
            self.st_draw_widgets(false);
        }
    }

    /// restores a rectangle of the bar from the empty bar
    fn st_copy_rect(&mut self, x: i32, y: i32, w: i32, h: i32) {
        for yy in y.max(ST_Y)..(y + h).min(200) {
            let x0 = x.max(0);
            let x1 = (x + w).min(320);
            if x0 >= x1 {
                continue;
            }
            let so = ((yy - ST_Y) * 320) as usize;
            let d = (yy * 320) as usize;
            self.screen[d + x0 as usize..d + x1 as usize].copy_from_slice(&self.ui.st.bg[so + x0 as usize..so + x1 as usize]);
        }
    }

    /// §1.3
    fn st_draw_num(&mut self, x: i32, y: i32, digits: i32, num: i32, font: &[usize; 10]) {
        let (w, h, _, _) = self.patch_size(font[0]);
        let mut num = num;
        let neg = num < 0;
        let v12 = self.version == GameVersion::V1_2;
        if neg {
            if digits == 2 && num < -9 {
                num = -9;
            } else if digits == 3 && num < -99 {
                num = -99;
            }
            num = -num;
        }
        let x0 = x - digits * w;
        self.st_copy_rect(x0, y, w * digits, h);
        if v12 {
            if neg {
                return;
            }
        } else if num == 1994 {
            return;
        }
        let mut x = x;
        if num == 0 {
            self.draw_patch(x - w, y, font[0]);
        }
        let mut n = digits;
        while num != 0 && n > 0 {
            n -= 1;
            x -= w;
            self.draw_patch(x, y, font[(num % 10) as usize]);
            num /= 10;
        }
        if neg && !v12 {
            if let Some(m) = self.ui.st.minus {
                self.draw_patch(x - 8, y, m);
            }
        }
    }

    /// a graphic that changes (STlib_updateMultIcon)
    fn st_mult_icon(&mut self, x: i32, y: i32, old: i32, new: i32, refresh: bool, lump_of: &dyn Fn(&Game, i32) -> usize) -> i32 {
        if (old != new || refresh) && new != -1 {
            if old != -1 {
                let (w, h, lo, to) = self.patch_size(lump_of(self, old));
                self.st_copy_rect(x - lo, y - to, w, h);
            }
            let l = lump_of(self, new);
            self.draw_patch(x, y, l);
            return new;
        }
        old
    }

    fn st_draw_widgets(&mut self, refresh: bool) {
        let pn = self.consoleplayer;
        let on = self.ui.st.statusbaron;
        let armson = on && self.deathmatch == 0;
        let fragson = self.deathmatch != 0 && on;
        let tall = self.ui.st.tallnum;
        let short = self.ui.st.shortnum;
        if on {
            let p = &self.players[pn];
            let wa = self.weaponinfo[p.readyweapon as usize].ammo;
            let ready = if wa == AM_NOAMMO || !(0..4).contains(&wa) { 1994 } else { p.ammo[wa as usize] };
            self.st_draw_num(44, 171, 3, ready, &tall);
            for i in 0..4 {
                let (a, m) = (self.players[pn].ammo[i], self.players[pn].maxammo[i]);
                self.st_draw_num(288, AMMO_Y[i], 3, a, &short);
                self.st_draw_num(314, AMMO_Y[i], 3, m, &short);
            }
            if refresh {
                let pc = self.ui.st.percent;
                self.draw_patch(90, 171, pc);
            }
            let hp = self.players[pn].health;
            self.st_draw_num(90, 171, 3, hp, &tall);
            if refresh {
                let pc = self.ui.st.percent;
                self.draw_patch(221, 171, pc);
            }
            let ap = self.players[pn].armorpoints;
            self.st_draw_num(221, 171, 3, ap, &tall);
        }
        if self.deathmatch == 0 && refresh {
            let l = self.ui.st.armsbg;
            self.draw_patch(104, 168, l);
        }
        if armson {
            for i in 0..6 {
                let owned = self.players[pn].weaponowned[i + 1] as i32;
                let old = self.ui.st.arms_old[i];
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                let f = move |g: &Game, v: i32| if v != 0 { g.ui.st.shortnum[i + 2] } else { g.ui.st.graynum[i + 2] };
                self.ui.st.arms_old[i] = self.st_mult_icon(x, y, old, owned, refresh, &f);
            }
        }
        if on {
            let old = self.ui.st.face_old;
            let fi = self.ui.st.faceindex;
            let f = |g: &Game, v: i32| g.ui.st.faces[v as usize];
            self.ui.st.face_old = self.st_mult_icon(143, 168, old, fi, refresh, &f);
            for i in 0..3 {
                let old = self.ui.st.keys_old[i];
                let k = self.ui.st.keyboxes[i];
                let f = |g: &Game, v: i32| g.ui.st.keys[v as usize];
                self.ui.st.keys_old[i] = self.st_mult_icon(239, KEY_Y[i], old, k, refresh, &f);
            }
        }
        if fragson {
            let f = self.ui.st.fragscount;
            self.st_draw_num(138, 171, 2, f, &tall);
        }
    }
}

impl StState {
    /// the next picture draws the bar completely (§1.2)
    pub(crate) fn force_refresh(&mut self) {
        self.firsttime = true;
    }
}
