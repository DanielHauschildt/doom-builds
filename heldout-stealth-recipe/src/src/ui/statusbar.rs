//! The status bar (chapter 10 §1) with the face and its display draws, the palette choice (§1.5)
//! and the stealth visibility meter (VARIANT §6).
use crate::fixed::*;
use crate::game::types::*;
use crate::game::Game;
use crate::ui::gfx::{draw_pic, fill_rect, Pic};
use crate::video::{Video, SCREENWIDTH};
use crate::wad::Wad;

/// First row of the bar.
pub const ST_Y: i32 = 168;
pub const ST_HEIGHT: i32 = 32;

/// Value that a number field never draws (10 §1.3); also the ammo of fist and chainsaw.
const LARGEAMMO: i32 = 1994;

// face indexes (10 §1.4): per pain level 8 faces, then god and dead.
const ST_FACESTRIDE: usize = 8;
const ST_TURNOFFSET: usize = 3;
const ST_OUCHOFFSET: usize = 5;
const ST_EVILGRINOFFSET: usize = 6;
const ST_RAMPAGEOFFSET: usize = 7;
const ST_GODFACE: usize = 5 * ST_FACESTRIDE;
const ST_DEADFACE: usize = ST_GODFACE + 1;
const ST_MUCHPAIN: i32 = 20;
const ST_EVILGRINCOUNT: i32 = 70;
const ST_TURNCOUNT: i32 = 35;
const ST_STRAIGHTFACECOUNT: i32 = 17;
const ST_RAMPAGEDELAY: i32 = 70;

/// Rows of the ammo list for bullets, shells, cells, rockets (ammo type order).
const AMMO_Y: [i32; 4] = [173, 179, 191, 185];

/// Meter of VARIANT §6.
pub const METER_X0: i32 = 106;
pub const METER_X1: i32 = 141;
pub const METER_Y0: i32 = 191;
pub const METER_Y1: i32 = 196;

/// Palette to show for a player (10 §1.5), without the "only when changed" rule.
pub fn palette_number(p: &Player) -> usize {
    let mut cnt = p.damagecount;
    if p.powers[PW_STRENGTH] != 0 {
        let bzc = 12 - (p.powers[PW_STRENGTH] >> 6);
        if bzc > cnt { cnt = bzc; }
    }
    if cnt != 0 {
        (((cnt + 7) >> 3).min(7) + 1) as usize
    } else if p.bonuscount != 0 {
        (((p.bonuscount + 7) >> 3).min(3) + 9) as usize
    } else if p.powers[PW_IRONFEET] > 4 * 32 || p.powers[PW_IRONFEET] & 8 != 0 {
        13
    } else {
        0
    }
}

/// The visibility the meter shows for the local player: VARIANT §1, 0 if that player is dead.
pub fn meter_value(game: &Game) -> i32 {
    let p = &game.players[game.consoleplayer];
    if p.playerstate == PST_DEAD || p.health <= 0 { return 0; }
    game.visibility(game.consoleplayer)
}

/// Draws the visibility meter (VARIANT §6) for visibility `v` into a 320x200 screen.
pub fn draw_meter(screen: &mut [u8], v: i32) {
    fill_rect(screen, METER_X0, METER_Y0, METER_X1 - METER_X0 + 1, METER_Y1 - METER_Y0 + 1, 0);
    for k in 1..=18 {
        let color = if k <= v {
            if k <= 4 { 112 } else if k <= 10 { 231 } else { 176 }
        } else { 100 };
        fill_rect(screen, METER_X0 + 2 * (k - 1), 192, 1, 4, color);
    }
}

pub struct StatusBar {
    // graphics
    sbar: Option<Pic>,
    sbar_l: Option<Pic>,
    sbar_r: Option<Pic>,
    faceback: Pic,
    tallnum: Vec<Pic>,
    shortnum: Vec<Pic>,
    tallpercent: Pic,
    minus: Option<Pic>,
    armsbg: Pic,
    /// [weapon 2..7][0 not owned, 1 owned]
    arms: Vec<Vec<Pic>>,
    keys: Vec<Pic>,
    faces: Vec<Pic>,

    /// The empty bar (rows 168..199 of the picture), the "BG" screen of the original.
    bg: Vec<u8>,

    // values worked out once per tic
    faceindex: usize,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    oldweaponsowned: [bool; NUMWEAPONS],
    randomnumber: i32,
    keyboxes: [i32; 3],
    fragscount: i32,

    // what was drawn last (-1: nothing since the body was created)
    arms_old: [i32; 6],
    face_old: i32,
    keys_old: [i32; 3],
    armsbg_old: bool,

    firsttime: bool,
    palette: i32,
    bar_on: bool,
}

impl StatusBar {
    /// Loads the graphics. `faceback_player` is the local player's number when the program started (10 §1.2).
    pub fn new(wad: &Wad, faceback_player: usize) -> StatusBar {
        let sbar = Pic::try_load(wad, "STBAR");
        let (sbar_l, sbar_r) = if sbar.is_none() {
            (Some(Pic::load(wad, "STMBARL")), Some(Pic::load(wad, "STMBARR")))
        } else { (None, None) };
        let tallnum = (0..10).map(|i| Pic::load(wad, &format!("STTNUM{}", i))).collect();
        let shortnum = (0..10).map(|i| Pic::load(wad, &format!("STYSNUM{}", i))).collect();
        let arms = (2..8).map(|i| vec![Pic::load(wad, &format!("STGNUM{}", i)), Pic::load(wad, &format!("STYSNUM{}", i))]).collect();
        let keys = (0..6).map(|i| Pic::load(wad, &format!("STKEYS{}", i))).collect();
        let mut faces = Vec::new();
        for p in 0..5 {
            for s in 0..3 { faces.push(Pic::load(wad, &format!("STFST{}{}", p, s))); }
            faces.push(Pic::load(wad, &format!("STFTR{}0", p)));
            faces.push(Pic::load(wad, &format!("STFTL{}0", p)));
            faces.push(Pic::load(wad, &format!("STFOUCH{}", p)));
            faces.push(Pic::load(wad, &format!("STFEVL{}", p)));
            faces.push(Pic::load(wad, &format!("STFKILL{}", p)));
        }
        faces.push(Pic::load(wad, "STFGOD0"));
        faces.push(Pic::load(wad, "STFDEAD0"));
        StatusBar {
            sbar, sbar_l, sbar_r,
            faceback: Pic::load(wad, &format!("STFB{}", faceback_player)),
            tallnum, shortnum,
            tallpercent: Pic::load(wad, "STTPRCNT"),
            minus: Pic::try_load(wad, "STTMINUS"),
            armsbg: Pic::load(wad, "STARMS"),
            arms, keys, faces,
            bg: vec![0; SCREENWIDTH * ST_HEIGHT as usize],
            faceindex: 0, facecount: 0, priority: 0, lastattackdown: -1, oldhealth: -1,
            oldweaponsowned: [false; NUMWEAPONS], randomnumber: 0, keyboxes: [-1; 3], fragscount: 0,
            arms_old: [-1; 6], face_old: -1, keys_old: [-1; 3], armsbg_old: true,
            firsttime: true, palette: -1, bar_on: true,
        }
    }

    /// The local player's body was created (level start, rebirth): 10 §1.2/§1.4/§1.5.
    /// The engine should show palette 0 now (the number is forgotten, so the next picture sets its palette again).
    pub fn start(&mut self, game: &Game) {
        let p = &game.players[game.consoleplayer];
        self.firsttime = true;
        self.faceindex = 0;
        self.palette = -1;
        self.oldhealth = -1;
        self.oldweaponsowned = p.weaponowned;
        self.keyboxes = [-1; 3];
        self.arms_old = [-1; 6];
        self.face_old = -1;
        self.keys_old = [-1; 3];
        self.armsbg_old = game.deathmatch == 0;
    }

    /// The level ended: the engine shows palette 0; the number is forgotten (10 §1.5).
    pub fn stop(&mut self) { self.palette = -1; }

    /// The next picture draws the bar completely (10 §1.2): call when the automap opens.
    pub fn force_refresh(&mut self) { self.firsttime = true; }

    /// Once per tic of a level, after the game rules, also while paused or halted by the menu (10 §1.4).
    /// Makes exactly one display draw.
    pub fn ticker(&mut self, game: &mut Game) {
        self.randomnumber = game.rng.m();
        let cp = game.consoleplayer;
        // keys
        {
            let p = &game.players[cp];
            for i in 0..3 {
                self.keyboxes[i] = if p.cards[i] { i as i32 } else { -1 };
                if p.cards[i + 3] { self.keyboxes[i] = i as i32 + 3; }
            }
        }
        self.update_face(game);
        // frags
        let p = &game.players[cp];
        let mut f = 0i32;
        for i in 0..4 {
            if i != cp { f = f.wrapping_add(p.frags[i]); } else { f = f.wrapping_sub(p.frags[i]); }
        }
        self.fragscount = f;
        self.oldhealth = p.health;
    }

    fn pain_offset(health: i32) -> usize {
        let h = health.min(100);
        ST_FACESTRIDE * (((100 - h) * 5 / 101) as usize)
    }

    fn update_face(&mut self, game: &Game) {
        let p = &game.players[game.consoleplayer];
        if self.priority < 10 && p.health == 0 {
            self.priority = 9; self.faceindex = ST_DEADFACE; self.facecount = 1;
        }
        if self.priority < 9 && p.bonuscount != 0 {
            let mut grin = false;
            for i in 0..NUMWEAPONS {
                if self.oldweaponsowned[i] != p.weaponowned[i] { grin = true; self.oldweaponsowned[i] = p.weaponowned[i]; }
            }
            if grin {
                self.priority = 8; self.facecount = ST_EVILGRINCOUNT;
                self.faceindex = Self::pain_offset(p.health) + ST_EVILGRINOFFSET;
            }
        }
        if self.priority < 8 && p.damagecount != 0 && p.attacker.is_some() && p.attacker != p.mo {
            self.priority = 7;
            if p.health - self.oldhealth > ST_MUCHPAIN {
                self.facecount = ST_TURNCOUNT;
                self.faceindex = Self::pain_offset(p.health) + ST_OUCHOFFSET;
            } else {
                let lvl = game.lvl();
                let (bx, by, bangle) = match p.mo.and_then(|m| lvl.mobjs.get(m as usize)) {
                    Some(m) => (m.x, m.y, m.angle), None => (0, 0, 0),
                };
                let (ax, ay) = match p.attacker.and_then(|m| lvl.mobjs.get(m as usize)) {
                    Some(m) => (m.x, m.y), None => (0, 0),
                };
                let badguyangle = point_to_angle2(bx, by, ax, ay);
                let (diffang, turn_a) = if badguyangle > bangle {
                    let d = badguyangle.wrapping_sub(bangle); (d, d > ANG180)
                } else {
                    let d = bangle.wrapping_sub(badguyangle); (d, d <= ANG180)
                };
                self.facecount = ST_TURNCOUNT;
                self.faceindex = Self::pain_offset(p.health);
                if diffang < ANG45 { self.faceindex += ST_RAMPAGEOFFSET; }
                else if turn_a { self.faceindex += ST_TURNOFFSET; }
                else { self.faceindex += ST_TURNOFFSET + 1; }
            }
        }
        if self.priority < 7 && p.damagecount != 0 {
            if p.health - self.oldhealth > ST_MUCHPAIN {
                self.priority = 7; self.facecount = ST_TURNCOUNT;
                self.faceindex = Self::pain_offset(p.health) + ST_OUCHOFFSET;
            } else {
                self.priority = 6; self.facecount = ST_TURNCOUNT;
                self.faceindex = Self::pain_offset(p.health) + ST_RAMPAGEOFFSET;
            }
        }
        if self.priority < 6 {
            if p.attackdown {
                if self.lastattackdown == -1 { self.lastattackdown = ST_RAMPAGEDELAY; } else {
                    self.lastattackdown -= 1;
                    if self.lastattackdown == 0 {
                        self.priority = 5;
                        self.faceindex = Self::pain_offset(p.health) + ST_RAMPAGEOFFSET;
                        self.facecount = 1;
                        self.lastattackdown = 1;
                    }
                }
            } else { self.lastattackdown = -1; }
        }
        if self.priority < 5 && (p.cheats & CF_GODMODE != 0 || p.powers[PW_INVULNERABILITY] != 0) {
            self.priority = 4; self.faceindex = ST_GODFACE; self.facecount = 1;
        }
        if self.facecount == 0 {
            self.faceindex = Self::pain_offset(p.health) + (self.randomnumber % 3) as usize;
            self.facecount = ST_STRAIGHTFACECOUNT;
            self.priority = 0;
        }
        self.facecount -= 1;
    }

    /// Index of the face shown (0..=41), for tests.
    pub fn face_index(&self) -> usize { self.faceindex }

    /// Chooses the palette (10 §1.5). Returns Some(n) when palette n must be set now.
    pub fn update_palette(&mut self, game: &Game) -> Option<usize> {
        let pal = palette_number(&game.players[game.consoleplayer]) as i32;
        if pal != self.palette { self.palette = pal; Some(pal as usize) } else { None }
    }

    /// Draws the status bar for one picture of a level (10 §0.4 step 4, after the automap).
    /// `fullscreen`: the view has size 11. `refresh`: the composition asks for a complete drawing
    /// (screen melt, view got smaller than full screen, second picture after a help page).
    /// Also chooses the palette: returns Some(n) when palette n must be set now.
    /// Draws the visibility meter last when the bar is shown.
    pub fn drawer(&mut self, game: &Game, video: &mut Video, fullscreen: bool, automap_open: bool, refresh: bool) -> Option<usize> {
        self.bar_on = !fullscreen || automap_open;
        self.firsttime = self.firsttime || refresh;
        let pal = self.update_palette(game);
        let screen = &mut video.screens[0][..];
        if self.firsttime {
            self.firsttime = false;
            if self.bar_on { self.refresh_background(screen, game.netgame); }
            self.draw_widgets(game, screen, true);
        } else {
            self.draw_widgets(game, screen, false);
        }
        if self.bar_on { draw_meter(screen, meter_value(game)); }
        pal
    }

    fn refresh_background(&mut self, screen: &mut [u8], netgame: bool) {
        // draw the empty bar into a 320x200 scratch picture, keep rows 168..199
        let mut tmp = vec![0u8; SCREENWIDTH * 200];
        tmp[ST_Y as usize * SCREENWIDTH..].copy_from_slice(&self.bg);
        if let Some(b) = &self.sbar { draw_pic(&mut tmp, 0, ST_Y, b); } else {
            draw_pic(&mut tmp, 0, ST_Y, self.sbar_l.as_ref().unwrap());
            draw_pic(&mut tmp, 104, ST_Y, self.sbar_r.as_ref().unwrap());
        }
        if netgame { draw_pic(&mut tmp, 143, ST_Y, &self.faceback); }
        self.bg.copy_from_slice(&tmp[ST_Y as usize * SCREENWIDTH..]);
        screen[ST_Y as usize * SCREENWIDTH..].copy_from_slice(&self.bg);
    }

    /// Restores a rectangle of the picture from the empty bar.
    fn restore(&self, screen: &mut [u8], x: i32, y: i32, w: i32, h: i32) {
        if y - ST_Y < 0 { crate::fatal("drawNum: n->y - ST_Y < 0"); }
        let x0 = x.max(0); let x1 = (x + w).min(SCREENWIDTH as i32);
        for r in y..(y + h).min(200) {
            if x1 <= x0 { break; }
            let s = (r - ST_Y) as usize * SCREENWIDTH;
            let d = r as usize * SCREENWIDTH;
            screen[d + x0 as usize..d + x1 as usize].copy_from_slice(&self.bg[s + x0 as usize..s + x1 as usize]);
        }
    }

    /// A number field (10 §1.3): right edge x, `digits` places.
    fn draw_num(&self, screen: &mut [u8], x: i32, y: i32, digits: i32, value: i32, font: &[Pic]) {
        let w = font[0].width();
        let h = font[0].height();
        let mut num = value;
        let neg = num < 0;
        if neg {
            if digits == 2 && num < -9 { num = -9; } else if digits == 3 && num < -99 { num = -99; }
            num = num.wrapping_neg();
        }
        self.restore(screen, x - digits * w, y, w * digits, h);
        if num == LARGEAMMO { return; }
        let mut cx = x;
        if num == 0 { draw_pic(screen, cx - w, y, &font[0]); }
        let mut n = digits;
        while num != 0 && n > 0 {
            n -= 1;
            cx -= w;
            draw_pic(screen, cx, y, &font[(num % 10) as usize]);
            num /= 10;
        }
        if neg {
            if let Some(m) = &self.minus { draw_pic(screen, cx - 8, y, m); }
        }
    }

    /// A graphic that changes (weapon numbers, face, keys): restore the old field, draw the new one.
    fn update_icon(&self, screen: &mut [u8], x: i32, y: i32, old: i32, new: i32, refresh: bool, pics: &[Pic]) -> i32 {
        if (old != new || refresh) && new != -1 {
            if old != -1 {
                let (fx, fy, fw, fh) = pics[old as usize].field(x, y);
                self.restore(screen, fx, fy, fw, fh);
            }
            draw_pic(screen, x, y, &pics[new as usize]);
            return new;
        }
        old
    }

    fn draw_widgets(&mut self, game: &Game, screen: &mut [u8], refresh: bool) {
        let p = &game.players[game.consoleplayer];
        let on = self.bar_on;
        let armson = on && game.deathmatch == 0;
        let fragson = on && game.deathmatch != 0;
        if on {
            // ammo of the carried weapon
            let at = game.info.weapons.get(p.readyweapon as usize).map(|w| w.ammo).unwrap_or(AM_NOAMMO);
            let ready = if at >= 0 && (at as usize) < 4 { p.ammo[at as usize] } else { LARGEAMMO };
            self.draw_num(screen, 44, 171, 3, ready, &self.tallnum);
            for i in 0..4 {
                self.draw_num(screen, 288, AMMO_Y[i], 3, p.ammo[i], &self.shortnum);
                self.draw_num(screen, 314, AMMO_Y[i], 3, p.maxammo[i], &self.shortnum);
            }
            if refresh { draw_pic(screen, 90, 171, &self.tallpercent); }
            self.draw_num(screen, 90, 171, 3, p.health, &self.tallnum);
            if refresh { draw_pic(screen, 221, 171, &self.tallpercent); }
            self.draw_num(screen, 221, 171, 3, p.armorpoints, &self.tallnum);
            // arms panel
            let val = game.deathmatch == 0;
            if self.armsbg_old != val || refresh {
                if val { draw_pic(screen, 104, ST_Y, &self.armsbg); } else {
                    let (fx, fy, fw, fh) = self.armsbg.field(104, ST_Y);
                    self.restore(screen, fx, fy, fw, fh);
                }
                self.armsbg_old = val;
            }
        }
        if armson {
            for i in 0..6 {
                let x = 111 + (i as i32 % 3) * 12;
                let y = 172 + (i as i32 / 3) * 10;
                let new = p.weaponowned[i + 1] as i32;
                self.arms_old[i] = self.update_icon(screen, x, y, self.arms_old[i], new, refresh, &self.arms[i]);
            }
        }
        if on {
            self.face_old = self.update_icon(screen, 143, ST_Y, self.face_old, self.faceindex as i32, refresh, &self.faces);
            for i in 0..3 {
                self.keys_old[i] = self.update_icon(screen, 239, 171 + 10 * i as i32, self.keys_old[i], self.keyboxes[i], refresh, &self.keys);
            }
        }
        if fragson { self.draw_num(screen, 138, 171, 2, self.fragscount, &self.tallnum); }
    }
}
