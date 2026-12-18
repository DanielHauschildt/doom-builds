// st_stuff.c: status bar logic (face uses M_Random) and drawing
use crate::defs::*;
use crate::game::Game;
use crate::tables::point_to_angle2;

const ST_NUMPAINFACES: i32 = 5;
const ST_NUMSTRAIGHTFACES: i32 = 3;
const ST_NUMTURNFACES: i32 = 2;
const ST_NUMSPECIALFACES: i32 = 3;
const ST_FACESTRIDE: i32 = ST_NUMSTRAIGHTFACES + ST_NUMTURNFACES + ST_NUMSPECIALFACES;
const ST_TURNOFFSET: i32 = ST_NUMSTRAIGHTFACES;
const ST_OUCHOFFSET: i32 = ST_TURNOFFSET + ST_NUMTURNFACES;
const ST_EVILGRINOFFSET: i32 = ST_OUCHOFFSET + 1;
const ST_RAMPAGEOFFSET: i32 = ST_EVILGRINOFFSET + 1;
const ST_GODFACE: i32 = ST_NUMPAINFACES * ST_FACESTRIDE;
const ST_DEADFACE: i32 = ST_GODFACE + 1;
const ST_EVILGRINCOUNT: i32 = 2 * TICRATE;
const ST_STRAIGHTFACECOUNT: i32 = TICRATE / 2;
const ST_TURNCOUNT: i32 = TICRATE;
const ST_RAMPAGEDELAY: i32 = 2 * TICRATE;
const ST_MUCHPAIN: i32 = 20;

pub struct StatusBar {
    pub clock: i32,
    pub randomnumber: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub faceindex: i32,
    pub facecount: i32,
    pub priority: i32,
    pub lastattackdown: i32,
    pub painoff_oldhealth: i32,
    pub painoff_lastcalc: i32,
    pub keyboxes: [i32; 3],
    pub palette: i32,
}

impl Default for StatusBar {
    fn default() -> Self {
        StatusBar {
            clock: 0, randomnumber: 0, oldhealth: -1, oldweaponsowned: [false; NUMWEAPONS], faceindex: 0, facecount: 0,
            priority: 0, lastattackdown: -1, painoff_oldhealth: -1, painoff_lastcalc: 0, keyboxes: [-1; 3], palette: 0,
        }
    }
}

impl Game {
    pub fn st_start(&mut self) {
        let p = &self.players[self.consoleplayer];
        let owned = p.weaponowned;
        let st = &mut self.st;
        st.clock = 0;
        st.faceindex = 0;
        st.palette = -1;
        st.oldhealth = -1;
        st.oldweaponsowned = owned;
        st.keyboxes = [-1; 3];
    }

    fn st_calc_pain_offset(&mut self) -> i32 {
        let health = self.players[self.consoleplayer].health.min(100);
        if health != self.st.painoff_oldhealth {
            self.st.painoff_lastcalc = ST_FACESTRIDE * (((100 - health) * ST_NUMPAINFACES) / 101);
            self.st.painoff_oldhealth = health;
        }
        self.st.painoff_lastcalc
    }

    fn st_update_face_widget(&mut self) {
        let pn = self.consoleplayer;
        if self.st.priority < 10 && self.players[pn].health == 0 {
            self.st.priority = 9;
            self.st.faceindex = ST_DEADFACE;
            self.st.facecount = 1;
        }
        if self.st.priority < 9 && self.players[pn].bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..NUMWEAPONS {
                if self.st.oldweaponsowned[i] != self.players[pn].weaponowned[i] {
                    doevilgrin = true;
                    self.st.oldweaponsowned[i] = self.players[pn].weaponowned[i];
                }
            }
            if doevilgrin {
                self.st.priority = 8;
                self.st.facecount = ST_EVILGRINCOUNT;
                self.st.faceindex = self.st_calc_pain_offset() + ST_EVILGRINOFFSET;
            }
        }
        if self.st.priority < 8 {
            let p = &self.players[pn];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
                self.st.priority = 7;
                if p.health - self.st.oldhealth > ST_MUCHPAIN {
                    self.st.facecount = ST_TURNCOUNT;
                    self.st.faceindex = self.st_calc_pain_offset() + ST_OUCHOFFSET;
                } else {
                    let mo = &self.mobjs[p.mo.unwrap()];
                    let att = &self.mobjs[p.attacker.unwrap()];
                    let badguyangle = point_to_angle2(mo.x, mo.y, att.x, att.y);
                    let (diffang, right) = if badguyangle > mo.angle {
                        let d = badguyangle.wrapping_sub(mo.angle);
                        (d, d > ANG180)
                    } else {
                        let d = mo.angle.wrapping_sub(badguyangle);
                        (d, d <= ANG180)
                    };
                    self.st.facecount = ST_TURNCOUNT;
                    self.st.faceindex = self.st_calc_pain_offset();
                    if diffang < ANG45 {
                        self.st.faceindex += ST_RAMPAGEOFFSET;
                    } else if right {
                        self.st.faceindex += ST_TURNOFFSET;
                    } else {
                        self.st.faceindex += ST_TURNOFFSET + 1;
                    }
                }
            }
        }
        if self.st.priority < 7 && self.players[pn].damagecount != 0 {
            if self.players[pn].health - self.st.oldhealth > ST_MUCHPAIN {
                self.st.priority = 7;
                self.st.facecount = ST_TURNCOUNT;
                self.st.faceindex = self.st_calc_pain_offset() + ST_OUCHOFFSET;
            } else {
                self.st.priority = 6;
                self.st.facecount = ST_TURNCOUNT;
                self.st.faceindex = self.st_calc_pain_offset() + ST_RAMPAGEOFFSET;
            }
        }
        if self.st.priority < 6 {
            if self.players[pn].attackdown {
                if self.st.lastattackdown == -1 {
                    self.st.lastattackdown = ST_RAMPAGEDELAY;
                } else {
                    self.st.lastattackdown -= 1;
                    if self.st.lastattackdown == 0 {
                        self.st.priority = 5;
                        self.st.faceindex = self.st_calc_pain_offset() + ST_RAMPAGEOFFSET;
                        self.st.facecount = 1;
                        self.st.lastattackdown = 1;
                    }
                }
            } else {
                self.st.lastattackdown = -1;
            }
        }
        if self.st.priority < 5 {
            let p = &self.players[pn];
            if (p.cheats & CF_GODMODE) != 0 || p.powers[PW_INVULNERABILITY] != 0 {
                self.st.priority = 4;
                self.st.faceindex = ST_GODFACE;
                self.st.facecount = 1;
            }
        }
        if self.st.facecount == 0 {
            self.st.faceindex = self.st_calc_pain_offset() + (self.st.randomnumber % 3);
            self.st.facecount = ST_STRAIGHTFACECOUNT;
            self.st.priority = 0;
        }
        self.st.facecount -= 1;
    }

    pub fn st_ticker(&mut self) {
        self.st.clock += 1;
        self.st.randomnumber = self.m_random();
        // ST_updateWidgets
        let p = &self.players[self.consoleplayer];
        for i in 0..3 {
            self.st.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] {
                self.st.keyboxes[i] = i as i32 + 3;
            }
        }
        self.st_update_face_widget();
        self.st.oldhealth = self.players[self.consoleplayer].health;
    }

    fn st_draw_num(&mut self, x: i32, y: i32, digits: i32, mut num: i32, font: &str, minus: Option<&str>) {
        let w = self.patch_size(&format!("{}0", font)).0;
        let neg = num < 0;
        let mut nd = digits;
        if neg {
            if nd == 2 && num < -9 { num = -9; } else if nd == 3 && num < -99 { num = -99; }
            num = -num;
        }
        if num == 1994 { return; }
        let mut x = x;
        if num == 0 {
            self.v_draw_patch(x - w, y, &format!("{}0", font));
        }
        while num != 0 && nd > 0 {
            nd -= 1;
            x -= w;
            self.v_draw_patch(x, y, &format!("{}{}", font, num % 10));
            num /= 10;
        }
        if neg {
            if let Some(m) = minus { self.v_draw_patch(x - 8, y, m); }
        }
    }

    pub fn st_palette(&self) -> usize {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt { cnt = bzc; }
        }
        if cnt != 0 {
            let mut pal = (cnt + 7) >> 3;
            if pal >= 8 { pal = 7; }
            (pal + 1) as usize
        } else if p.bonuscount != 0 {
            let mut pal = (p.bonuscount + 7) >> 3;
            if pal >= 4 { pal = 3; }
            (pal + 9) as usize
        } else if p.powers[PW_IRONFEET] > 4 * 32 || (p.powers[PW_IRONFEET] & 8) != 0 {
            13
        } else {
            0
        }
    }

    pub fn st_drawer(&mut self) {
        let pn = self.consoleplayer;
        self.v_draw_patch(0, 168, "STBAR");
        if self.netgame {
            self.v_draw_patch(143, 169, &format!("STFB{}", pn));
        }
        let p = self.players[pn].clone();
        let ammotype = self.weaponinfo[p.readyweapon].ammo;
        let ready = if ammotype == AM_NOAMMO { 1994 } else { p.ammo[ammotype] };
        self.st_draw_num(44, 171, 3, ready, "STTNUM", Some("STTMINUS"));
        self.st_draw_num(90, 171, 3, p.health, "STTNUM", Some("STTMINUS"));
        self.v_draw_patch(90, 171, "STTPRCNT");
        self.st_draw_num(221, 171, 3, p.armorpoints, "STTNUM", Some("STTMINUS"));
        self.v_draw_patch(221, 171, "STTPRCNT");
        if self.deathmatch == 0 {
            self.v_draw_patch(104, 168, "STARMS");
            for i in 0..6 {
                let x = 111 + (i % 3) * 12;
                let y = 172 + (i / 3) * 10;
                let font = if p.weaponowned[i as usize + 1] { "STYSNUM" } else { "STGNUM" };
                self.v_draw_patch(x, y, &format!("{}{}", font, i + 2));
            }
        } else {
            let mut frags = 0;
            for i in 0..MAXPLAYERS {
                if i != pn { frags += p.frags[i]; } else { frags -= p.frags[i]; }
            }
            self.st_draw_num(138, 171, 2, frags, "STTNUM", Some("STTMINUS"));
        }
        let fi = self.st.faceindex;
        let name = face_name(fi);
        self.v_draw_patch(143, 168, &name);
        for i in 0..3 {
            let k = self.st.keyboxes[i];
            if k >= 0 {
                self.v_draw_patch(239, 171 + 10 * i as i32, &format!("STKEYS{}", k));
            }
        }
        let ys = [173, 179, 191, 185];
        for i in 0..4 {
            self.st_draw_num(288, ys[i], 3, p.ammo[i], "STYSNUM", None);
            self.st_draw_num(314, ys[i], 3, p.maxammo[i], "STYSNUM", None);
        }
    }
}

fn face_name(fi: i32) -> String {
    if fi == ST_GODFACE { return "STFGOD0".into(); }
    if fi == ST_DEADFACE { return "STFDEAD0".into(); }
    let pain = fi / ST_FACESTRIDE;
    let k = fi % ST_FACESTRIDE;
    match k {
        0..=2 => format!("STFST{}{}", pain, k),
        3 => format!("STFTR{}0", pain),
        4 => format!("STFTL{}0", pain),
        5 => format!("STFOUCH{}", pain),
        6 => format!("STFEVL{}", pain),
        _ => format!("STFKILL{}", pain),
    }
}
