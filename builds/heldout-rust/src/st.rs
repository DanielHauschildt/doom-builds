// Status bar (st_stuff.c / st_lib.c), spec ch10 §10.1
use crate::defs::*;
use crate::game::*;
use crate::info::*;
use crate::v_video::*;

#[derive(Clone, Default, Debug)]
pub struct StState {
    pub stopped: bool,
    pub firsttime: bool,
    pub clock: i32,
    pub randomnumber: i32,
    pub statusbaron: bool,
    pub faceindex: i32,
    pub facecount: i32,
    pub palette: i32,
    pub oldhealth: i32,
    pub oldweaponsowned: [bool; NUMWEAPONS],
    pub keyboxes: [i32; 3],
    pub priority: i32,
    pub lastattackdown: i32,
    pub pain_lastcalc: i32,
    pub pain_oldhealth: i32,
    pub notdeathmatch: bool,
    pub armson: bool,
    pub fragson: bool,
    pub fragscount: i32,
    pub msgcounter: i32,
    // widget memory
    pub arms_old: [i32; 6],
    pub face_old: i32,
    pub keys_old: [i32; 3],
    pub armsbg_old: bool,
    /// palette currently loaded in the "hardware"
    pub hw_palette: i32,
    pub faceback: i32, // STFB number chosen at ST_Init
}

impl StState {
    pub fn new() -> StState {
        StState { stopped: true, lastattackdown: -1, pain_oldhealth: -1, palette: -1, ..Default::default() }
    }
}

pub struct StGfx {
    tallnum: [Vec<u8>; 10],
    shortnum: [Vec<u8>; 10],
    tallpercent: Vec<u8>,
    minus: Vec<u8>,
    keys: Vec<Vec<u8>>,
    armsbg: Vec<u8>,
    arms: Vec<[Vec<u8>; 2]>,
    faceback: Vec<u8>,
    sbar: Vec<u8>,
    faces: Vec<Vec<u8>>,
}

impl StGfx {
    pub fn load(g: &Game) -> StGfx {
        let l = |n: &str| -> Vec<u8> { let i = g.wad.check_num(n); if i < 0 { vec![] } else { g.wad.lump(i as usize).to_vec() } };
        let tallnum: [Vec<u8>; 10] = std::array::from_fn(|i| l(&format!("STTNUM{}", i)));
        let shortnum: [Vec<u8>; 10] = std::array::from_fn(|i| l(&format!("STYSNUM{}", i)));
        let keys = (0..6).map(|i| l(&format!("STKEYS{}", i))).collect();
        let arms = (0..6).map(|i| [l(&format!("STGNUM{}", i + 2)), shortnum[i + 2].clone()]).collect();
        let mut faces = Vec::new();
        for p in 0..5 {
            for s in 0..3 { faces.push(l(&format!("STFST{}{}", p, s))); }
            faces.push(l(&format!("STFTR{}0", p)));
            faces.push(l(&format!("STFTL{}0", p)));
            faces.push(l(&format!("STFOUCH{}", p)));
            faces.push(l(&format!("STFEVL{}", p)));
            faces.push(l(&format!("STFKILL{}", p)));
        }
        faces.push(l("STFGOD0"));
        faces.push(l("STFDEAD0"));
        StGfx {
            tallpercent: l("STTPRCNT"), minus: l("STTMINUS"), keys, armsbg: l("STARMS"), arms,
            faceback: l(&format!("STFB{}", g.st.faceback)), sbar: l("STBAR"), faces, tallnum, shortnum,
        }
    }
}

const ST_Y: i32 = 168;

impl Game {
    fn st_stop(&mut self) {
        if self.st.stopped { return; }
        self.st.hw_palette = 0;
        self.st.stopped = true;
    }

    pub fn st_start(&mut self) {
        if !self.st.stopped { self.st_stop(); }
        // ST_initData
        let pn = self.consoleplayer;
        let s = &mut self.st;
        s.firsttime = true;
        s.clock = 0;
        s.statusbaron = true;
        s.faceindex = 0;
        s.palette = -1;
        s.oldhealth = -1;
        s.oldweaponsowned = self.players[pn].weaponowned;
        s.keyboxes = [-1; 3];
        // widgets
        s.arms_old = [-1; 6];
        s.face_old = -1;
        s.keys_old = [-1; 3];
        s.armsbg_old = false;
        s.stopped = false;
    }

    fn st_calc_pain_offset(&mut self) -> i32 {
        let h = self.players[self.consoleplayer].health;
        let health = if h > 100 { 100 } else { h };
        if health != self.st.pain_oldhealth {
            self.st.pain_lastcalc = 8 * (((100 - health) * 5) / 101);
            self.st.pain_oldhealth = health;
        }
        self.st.pain_lastcalc
    }

    fn st_update_face_widget(&mut self) {
        let pn = self.consoleplayer;
        if self.st.priority < 10 {
            if self.players[pn].health == 0 {
                self.st.priority = 9; self.st.faceindex = 41; self.st.facecount = 1;
            }
        }
        if self.st.priority < 9 {
            if self.players[pn].bonuscount != 0 {
                let mut doevilgrin = false;
                for i in 0..NUMWEAPONS {
                    if self.st.oldweaponsowned[i] != self.players[pn].weaponowned[i] {
                        doevilgrin = true;
                        self.st.oldweaponsowned[i] = self.players[pn].weaponowned[i];
                    }
                }
                if doevilgrin {
                    self.st.priority = 8; self.st.facecount = 70;
                    self.st.faceindex = self.st_calc_pain_offset() + 6;
                }
            }
        }
        if self.st.priority < 8 {
            let p = &self.players[pn];
            if p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
                self.st.priority = 7;
                if p.health - self.st.oldhealth > 20 {
                    self.st.facecount = 35;
                    self.st.faceindex = self.st_calc_pain_offset() + 5;
                } else {
                    let mo = &self.mobjs[p.mo.unwrap()];
                    let at = &self.mobjs[p.attacker.unwrap()];
                    let badguyangle = point_to_angle2(mo.x, mo.y, at.x, at.y);
                    let (diffang, i) = if badguyangle > mo.angle {
                        let d = badguyangle.wrapping_sub(mo.angle); (d, d > ANG180)
                    } else {
                        let d = mo.angle.wrapping_sub(badguyangle); (d, d <= ANG180)
                    };
                    self.st.facecount = 35;
                    self.st.faceindex = self.st_calc_pain_offset();
                    if diffang < ANG45 { self.st.faceindex += 7; }
                    else if i { self.st.faceindex += 3; }
                    else { self.st.faceindex += 4; }
                }
            }
        }
        if self.st.priority < 7 {
            let p = &self.players[pn];
            if p.damagecount != 0 {
                if p.health - self.st.oldhealth > 20 {
                    self.st.priority = 7; self.st.facecount = 35;
                    self.st.faceindex = self.st_calc_pain_offset() + 5;
                } else {
                    self.st.priority = 6; self.st.facecount = 35;
                    self.st.faceindex = self.st_calc_pain_offset() + 7;
                }
            }
        }
        if self.st.priority < 6 {
            if self.players[pn].attackdown {
                if self.st.lastattackdown == -1 { self.st.lastattackdown = 70; }
                else {
                    self.st.lastattackdown -= 1;
                    if self.st.lastattackdown == 0 {
                        self.st.priority = 5;
                        self.st.faceindex = self.st_calc_pain_offset() + 7;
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
            if p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0 {
                self.st.priority = 4; self.st.faceindex = 40; self.st.facecount = 1;
            }
        }
        if self.st.facecount == 0 {
            self.st.faceindex = self.st_calc_pain_offset() + (self.st.randomnumber % 3);
            self.st.facecount = 17;
            self.st.priority = 0;
        }
        self.st.facecount -= 1;
    }

    pub fn st_ticker(&mut self) {
        self.st.clock += 1;
        self.st.randomnumber = self.m_random();
        // ST_updateWidgets
        let pn = self.consoleplayer;
        for i in 0..3 {
            let p = &self.players[pn];
            self.st.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
            if p.cards[i + 3] { self.st.keyboxes[i] = (i + 3) as i32; }
        }
        self.st_update_face_widget();
        self.st.notdeathmatch = self.deathmatch == 0;
        self.st.armson = self.st.statusbaron && self.deathmatch == 0;
        self.st.fragson = self.deathmatch != 0 && self.st.statusbaron;
        let p = &self.players[pn];
        let mut fc = 0;
        for i in 0..MAXPLAYERS {
            if i != pn { fc += p.frags[i]; } else { fc -= p.frags[i]; }
        }
        self.st.fragscount = fc;
        self.st.msgcounter -= 1;
        self.st.oldhealth = self.players[pn].health;
    }

    fn st_do_palette_stuff(&mut self) {
        let p = &self.players[self.consoleplayer];
        let mut cnt = p.damagecount;
        if p.powers[PW_STRENGTH] != 0 {
            let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
            if bzc > cnt { cnt = bzc; }
        }
        let palette = if cnt != 0 {
            let mut pal = (cnt + 7) >> 3;
            if pal >= 8 { pal = 7; }
            pal + 1
        } else if p.bonuscount != 0 {
            let mut pal = (p.bonuscount + 7) >> 3;
            if pal >= 4 { pal = 3; }
            pal + 9
        } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
            13
        } else { 0 };
        if palette != self.st.palette {
            self.st.palette = palette;
            self.st.hw_palette = palette;
        }
    }

    /// ST_Drawer(fullscreen, refresh); screens[0] = fg, screens[4] = bg
    pub fn st_drawer(&mut self, gfx: &StGfx, fg: &mut [u8], bg: &mut [u8], fullscreen: bool, refresh: bool) {
        self.st.statusbaron = !fullscreen || self.automapactive;
        self.st.firsttime = self.st.firsttime || refresh;
        self.st_do_palette_stuff();
        if self.st.firsttime {
            self.st.firsttime = false;
            if self.st.statusbaron {
                draw_patch(bg, 0, 0, &gfx.sbar);
                if self.netgame { draw_patch(bg, 143, 0, &gfx.faceback); }
                copy_rect(bg, 0, 0, 320, 32, fg, 0, ST_Y);
            }
            self.st_draw_widgets(gfx, fg, bg, true);
        } else {
            self.st_draw_widgets(gfx, fg, bg, false);
        }
    }

    fn st_draw_num(&self, fg: &mut [u8], bg: &[u8], digits: &[Vec<u8>; 10], minus: &[u8], x: i32, y: i32, width: i32, num: i32) {
        let w = patch_w(&digits[0]);
        let h = patch_h(&digits[0]);
        let mut num = num;
        let neg = num < 0;
        if neg {
            if width == 2 && num < -9 { num = -9; } else if width == 3 && num < -99 { num = -99; }
            num = -num;
        }
        let ex = x - width * w;
        copy_rect(bg, ex, y - ST_Y, w * width, h, fg, ex, y);
        if num == 1994 { return; }
        let mut xx = x;
        if num == 0 { draw_patch(fg, xx - w, y, &digits[0]); }
        let mut nd = width;
        while num != 0 && nd > 0 {
            nd -= 1;
            xx -= w;
            draw_patch(fg, xx, y, &digits[(num % 10) as usize]);
            num /= 10;
        }
        if neg { draw_patch(fg, xx - 8, y, minus); }
    }

    fn st_mult_icon(fg: &mut [u8], bg: &[u8], x: i32, y: i32, pats: &[&Vec<u8>], inum: i32, old: &mut i32, on: bool, refresh: bool) {
        if on && (*old != inum || refresh) && inum != -1 {
            if *old != -1 {
                let op = pats[*old as usize];
                let ox = x - patch_left(op);
                let oy = y - patch_top(op);
                copy_rect(bg, ox, oy - ST_Y, patch_w(op), patch_h(op), fg, ox, oy);
            }
            draw_patch(fg, x, y, pats[inum as usize]);
            *old = inum;
        }
    }

    fn st_draw_widgets(&mut self, gfx: &StGfx, fg: &mut [u8], bg: &[u8], refresh: bool) {
        let pn = self.consoleplayer;
        self.st.armson = self.st.statusbaron && self.deathmatch == 0;
        self.st.fragson = self.deathmatch != 0 && self.st.statusbaron;
        let on = self.st.statusbaron;
        let p = self.players[pn].clone();
        // ready ammo
        if on {
            let am = WEAPONINFO[p.readyweapon as usize].ammo;
            let v = if am == AM_NOAMMO { 1994 } else { p.ammo[am as usize] };
            self.st_draw_num(fg, bg, &gfx.tallnum, &gfx.minus, 44, 171, 3, v);
        }
        let ammo_y = [173, 179, 191, 185];
        for i in 0..4 {
            if on {
                self.st_draw_num(fg, bg, &gfx.shortnum, &gfx.minus, 288, ammo_y[i], 3, p.ammo[i]);
                self.st_draw_num(fg, bg, &gfx.shortnum, &gfx.minus, 314, ammo_y[i], 3, p.maxammo[i]);
            }
        }
        // health %, armor %
        if refresh && on { draw_patch(fg, 90, 171, &gfx.tallpercent); }
        if on { self.st_draw_num(fg, bg, &gfx.tallnum, &gfx.minus, 90, 171, 3, p.health); }
        if refresh && on { draw_patch(fg, 221, 171, &gfx.tallpercent); }
        if on { self.st_draw_num(fg, bg, &gfx.tallnum, &gfx.minus, 221, 171, 3, p.armorpoints); }
        // arms background bin icon
        let val = self.st.notdeathmatch;
        if on && (self.st.armsbg_old != val || refresh) {
            if val { draw_patch(fg, 104, 168, &gfx.armsbg); }
            else {
                let ap = &gfx.armsbg;
                let x = 104 - patch_left(ap);
                let y = 168 - patch_top(ap);
                copy_rect(bg, x, y - ST_Y, patch_w(ap), patch_h(ap), fg, x, y);
            }
            self.st.armsbg_old = val;
        }
        for i in 0..6 {
            let pats = [&gfx.arms[i][0], &gfx.arms[i][1]];
            let mut old = self.st.arms_old[i];
            Self::st_mult_icon(fg, bg, 111 + (i as i32 % 3) * 12, 172 + (i as i32 / 3) * 10, &pats, p.weaponowned[i + 1] as i32, &mut old, self.st.armson, refresh);
            self.st.arms_old[i] = old;
        }
        {
            let pats: Vec<&Vec<u8>> = gfx.faces.iter().collect();
            let mut old = self.st.face_old;
            Self::st_mult_icon(fg, bg, 143, 168, &pats, self.st.faceindex, &mut old, on, refresh);
            self.st.face_old = old;
        }
        for i in 0..3 {
            let pats: Vec<&Vec<u8>> = gfx.keys.iter().collect();
            let mut old = self.st.keys_old[i];
            Self::st_mult_icon(fg, bg, 239, 171 + 10 * i as i32, &pats, self.st.keyboxes[i], &mut old, on, refresh);
            self.st.keys_old[i] = old;
        }
        if self.st.fragson {
            self.st_draw_num(fg, bg, &gfx.tallnum, &gfx.minus, 138, 171, 2, self.st.fragscount);
        }
    }
}

// ---------------- cheats (m_cheat.c, ST_Responder) ----------------
fn scramble(a: u8) -> u8 {
    let a = a as u32;
    (((a & 1) << 7) + ((a & 2) << 5) + (a & 4) + ((a & 8) << 1) + ((a & 16) >> 1) + (a & 32) + ((a & 64) >> 5) + ((a & 128) >> 7)) as u8
}

#[derive(Clone, Debug, Default)]
pub struct Cheat { pub seq: Vec<u8>, pub start: Vec<u8>, pub p: usize }
impl Cheat {
    pub fn new(text: &str, nparams: usize) -> Cheat {
        let mut seq: Vec<u8> = text.bytes().map(scramble).collect();
        if nparams > 0 { seq.push(1); for _ in 0..nparams { seq.push(0); } }
        seq.push(0xff);
        Cheat { start: seq.clone(), seq, p: 0 }
    }
    pub fn check(&mut self, key: u8) -> bool {
        if self.seq[self.p] == 0 { self.seq[self.p] = key; self.p += 1; }
        else if scramble(key) == self.seq[self.p] { self.p += 1; }
        else { self.p = 0; }
        if self.seq[self.p] == 1 { self.p += 1; }
        else if self.seq[self.p] == 0xff { self.p = 0; return true; }
        false
    }
    pub fn get_param(&mut self) -> Vec<u8> {
        let mut i = self.seq.iter().position(|&b| b == 1).map(|x| x + 1).unwrap_or(self.seq.len());
        let mut out = Vec::new();
        while i < self.seq.len() && self.seq[i] != 0xff {
            out.push(self.seq[i]);
            self.seq[i] = 0;
            i += 1;
        }
        out
    }
}

#[derive(Clone, Debug)]
pub struct Cheats {
    pub god: Cheat, pub ammo: Cheat, pub ammonokey: Cheat, pub mus: Cheat, pub noclip: Cheat, pub commercial_noclip: Cheat,
    pub powerup: Vec<Cheat>, pub choppers: Cheat, pub clev: Cheat, pub mypos: Cheat, pub behold: Cheat,
}
impl Default for Cheats {
    fn default() -> Self {
        Cheats {
            god: Cheat::new("iddqd", 0), ammo: Cheat::new("idkfa", 0), ammonokey: Cheat::new("idfa", 0),
            mus: Cheat::new("idmus", 2), noclip: Cheat::new("idspispopd", 0), commercial_noclip: Cheat::new("idclip", 0),
            powerup: ["idbeholdv", "idbeholds", "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl"].iter().map(|s| Cheat::new(s, 0)).collect(),
            behold: Cheat::new("idbehold", 0), choppers: Cheat::new("idchoppers", 0), clev: Cheat::new("idclev", 2), mypos: Cheat::new("idmypos", 0),
        }
    }
}

impl Game {
    /// ST_Responder for a keydown (cheats). Never eats the key.
    pub fn st_cheat_key(&mut self, key: i32) {
        let k = key as u8;
        let pn = self.consoleplayer;
        let mut c = std::mem::take(&mut self.cheats);
        if !self.netgame {
            if c.god.check(k) {
                self.players[pn].cheats ^= CF_GODMODE;
                if self.players[pn].cheats & CF_GODMODE != 0 {
                    if let Some(mo) = self.players[pn].mo { self.mobjs[mo].health = 100; }
                    self.players[pn].health = 100;
                    self.players[pn].message = Some(self.text("STSTR_DQDON"));
                } else { self.players[pn].message = Some(self.text("STSTR_DQDOFF")); }
            } else if c.ammonokey.check(k) {
                let p = &mut self.players[pn];
                p.armorpoints = 200; p.armortype = 2;
                for i in 0..NUMWEAPONS { p.weaponowned[i] = true; }
                for i in 0..NUMAMMO { p.ammo[i] = p.maxammo[i]; }
                self.players[pn].message = Some(self.text("STSTR_FAADDED"));
            } else if c.ammo.check(k) {
                let p = &mut self.players[pn];
                p.armorpoints = 200; p.armortype = 2;
                for i in 0..NUMWEAPONS { p.weaponowned[i] = true; }
                for i in 0..NUMAMMO { p.ammo[i] = p.maxammo[i]; }
                for i in 0..NUMCARDS { p.cards[i] = true; }
                self.players[pn].message = Some(self.text("STSTR_KFAADDED"));
            } else if c.mus.check(k) {
                self.players[pn].message = Some(self.text("STSTR_MUS"));
                let b = c.mus.get_param();
                let (x, y) = (b.first().copied().unwrap_or(b'0') as i32, b.get(1).copied().unwrap_or(b'0') as i32);
                if self.gamemode == GameMode::Commercial {
                    let n = (x - b'0' as i32) * 10 + (y - b'0' as i32);
                    if n > 35 { self.players[pn].message = Some(self.text("STSTR_NOMUS")); }
                    else { self.s_change_music(crate::info::mus_runnin + n - 1, true); }
                } else {
                    let n = (x - b'1' as i32) * 9 + (y - b'1' as i32);
                    if n > 31 { self.players[pn].message = Some(self.text("STSTR_NOMUS")); }
                    else { self.s_change_music(crate::info::mus_e1m1 + n, true); }
                }
            } else if c.noclip.check(k) || c.commercial_noclip.check(k) {
                self.players[pn].cheats ^= CF_NOCLIP;
                let m = if self.players[pn].cheats & CF_NOCLIP != 0 { "STSTR_NCON" } else { "STSTR_NCOFF" };
                self.players[pn].message = Some(self.text(m));
            }
            for i in 0..6 {
                if c.powerup[i].check(k) {
                    if self.players[pn].powers[i] == 0 { self.give_power(pn, i); }
                    else if i != PW_STRENGTH { self.players[pn].powers[i] = 1; }
                    else { self.players[pn].powers[i] = 0; }
                    self.players[pn].message = Some(self.text("STSTR_BEHOLDX"));
                }
            }
            if c.behold.check(k) {
                self.players[pn].message = Some(self.text("STSTR_BEHOLD"));
            } else if c.choppers.check(k) {
                self.players[pn].weaponowned[WP_CHAINSAW as usize] = true;
                self.players[pn].powers[PW_INVULNERABILITY] = 1;
                self.players[pn].message = Some(self.text("STSTR_CHOPPERS"));
            } else if c.mypos.check(k) {
                if let Some(mo) = self.players[pn].mo {
                    let m = &self.mobjs[mo];
                    self.players[pn].message = Some(format!("ang=0x{:x};x,y=(0x{:x},0x{:x})", m.angle, m.x as u32, m.y as u32));
                }
            }
        }
        if c.clev.check(k) {
            let b = c.clev.get_param();
            let (x, y) = (b.first().copied().unwrap_or(b'0') as i32, b.get(1).copied().unwrap_or(b'0') as i32);
            let (epsd, map) = if self.gamemode == GameMode::Commercial { (1, (x - b'0' as i32) * 10 + y - b'0' as i32) }
                              else { (x - b'0' as i32, y - b'0' as i32) };
            let bad = epsd < 1 || map < 1
                || (self.gamemode == GameMode::Retail && (epsd > 4 || map > 9))
                || (self.gamemode == GameMode::Registered && (epsd > 3 || map > 9))
                || (self.gamemode == GameMode::Shareware && (epsd > 1 || map > 9))
                || (self.gamemode == GameMode::Commercial && (epsd > 1 || map > 34));
            if !bad {
                self.players[pn].message = Some(self.text("STSTR_CLEV"));
                let sk = self.gameskill;
                self.g_defered_init_new(sk, epsd, map);
            }
        }
        self.cheats = c;
    }
}
