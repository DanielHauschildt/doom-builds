//! Status bar (chapter 10 §1): numbers, arms, keys, frags, the face and its display draws, and the
//! "complete drawing / changed parts only" redraw rules including the original's holes in the arms panel.
//!
//! The empty bar is kept in `Video::screens[4]`, rows 168 to 199 (same coordinates as on screen 0).
use super::UiHost;
use crate::fixed::*;
use crate::play::world::*;
use crate::video::{Patch, Video, SCREENWIDTH};
use crate::wad::Wad;

pub const ST_Y: i32 = 168;
pub const ST_HEIGHT: i32 = 32;

const FACESTRIDE: i32 = 8;
const NUMPAINFACES: i32 = 5;
const TURNOFFSET: i32 = 3;
const OUCHOFFSET: i32 = 5;
const EVILGRINOFFSET: i32 = 6;
const RAMPAGEOFFSET: i32 = 7;
const GODFACE: i32 = NUMPAINFACES * FACESTRIDE;
const DEADFACE: i32 = GODFACE + 1;
const MUCHPAIN: i32 = 20;

/// Graphic name of a face index.
pub fn face_name(i: i32) -> String {
    if i == GODFACE {
        return "STFGOD0".into();
    }
    if i == DEADFACE {
        return "STFDEAD0".into();
    }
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

/// What the integrator tells the status bar about the picture being drawn.
#[derive(Clone, Copy, Debug, Default)]
pub struct StFrame {
    /// The bar is shown: the view isn't full-screen (size 11), or the automap is open.
    pub visible: bool,
    /// The view of this picture is full-screen (screenblocks 11, viewheight 200).
    pub fullscreen: bool,
    /// This picture begins with a screen melt, or the automap was opened since the last picture.
    pub force_complete: bool,
    /// The menu draws a help page in this picture (`Menu::in_help_screen()` of this picture's menu state).
    pub in_help: bool,
    /// Network game (face background `STFB`n).
    pub netgame: bool,
    /// Local player's number when the program started (0 for every recording).
    pub faceback_player: usize,
}

#[derive(Clone, Copy)]
struct OldIcon {
    /// index of the graphic drawn last, -1 none
    inum: i32,
}

pub struct StatusBar {
    // face (persist across body creations, chapter 10 §1.4)
    faceindex: i32,
    facecount: i32,
    priority: i32,
    lastattackdown: i32,
    oldhealth: i32,
    oldweaponsowned: [bool; 9],
    lastcalc: i32,
    calc_oldhealth: i32,
    randomnumber: i32,
    // values updated once per tic
    keyboxes: [i32; 3],
    fragscount: i32,
    // drawing state
    firsttime: bool,
    last_fullscreen: bool,
    help_hist: [bool; 2],
    old_arms: [OldIcon; 6],
    old_face: OldIcon,
    old_keys: [OldIcon; 3],
    old_armsbg: Option<bool>,
    /// palette number set last (None: forgotten)
    palette: Option<usize>,
    pub clock: i32,
}

impl StatusBar {
    pub fn new() -> StatusBar {
        StatusBar {
            faceindex: 0,
            facecount: 0,
            priority: 0,
            lastattackdown: -1,
            oldhealth: -1,
            oldweaponsowned: [false; 9],
            lastcalc: 0,
            calc_oldhealth: -1,
            randomnumber: 0,
            keyboxes: [-1; 3],
            fragscount: 0,
            firsttime: true,
            last_fullscreen: false,
            help_hist: [false; 2],
            old_arms: [OldIcon { inum: -1 }; 6],
            old_face: OldIcon { inum: -1 },
            old_keys: [OldIcon { inum: -1 }; 3],
            old_armsbg: None,
            palette: None,
            clock: 0,
        }
    }

    /// The local player's body was created (level start or rebirth): ST_Start.
    pub fn on_body_created(&mut self, world: &World) {
        let plyr = &world.players[world.consoleplayer];
        self.firsttime = true;
        self.clock = 0;
        self.faceindex = 0;
        self.palette = None;
        self.oldhealth = -1;
        self.oldweaponsowned = plyr.weaponowned;
        self.keyboxes = [-1; 3];
        self.old_arms = [OldIcon { inum: -1 }; 6];
        self.old_face = OldIcon { inum: -1 };
        self.old_keys = [OldIcon { inum: -1 }; 3];
        self.old_armsbg = None;
    }

    /// The end of a level: palette 0 is set and the number forgotten (chapter 10 §1.5).
    pub fn forget_palette(&mut self) {
        self.palette = None;
    }

    /// Palette to show this picture, if it differs from the one set last (chapter 10 §1.5). Returns
    /// None if nothing must be set. After a body creation or `forget_palette` the next call always
    /// returns a value. (Choosing a gamma level shows palette 0 without calling this.)
    pub fn update_palette(&mut self, world: &World) -> Option<usize> {
        let p = super::palette_for(&world.players[world.consoleplayer]);
        if self.palette != Some(p) {
            self.palette = Some(p);
            Some(p)
        } else {
            None
        }
    }

    fn calc_pain_offset(&mut self, plyr: &Player) -> i32 {
        let health = if plyr.health > 100 { 100 } else { plyr.health };
        if health != self.calc_oldhealth {
            self.lastcalc = FACESTRIDE * (((100 - health) * 5) / 101);
            self.calc_oldhealth = health;
        }
        self.lastcalc
    }

    /// Once per tic of a level, after the game rules, also while paused or halted by the menu.
    pub fn ticker(&mut self, world: &World, host: &mut dyn UiHost) {
        self.clock += 1;
        self.randomnumber = host.m_random();
        let plyr = &world.players[world.consoleplayer];

        // keys
        for i in 0..3 {
            self.keyboxes[i] = if plyr.cards[i] { i as i32 } else { -1 };
            if plyr.cards[i + 3] {
                self.keyboxes[i] = i as i32 + 3;
            }
        }

        self.update_face(world);

        // frags
        self.fragscount = 0;
        for i in 0..MAXPLAYERS {
            if i != world.consoleplayer {
                self.fragscount = self.fragscount.wrapping_add(plyr.frags[i]);
            } else {
                self.fragscount = self.fragscount.wrapping_sub(plyr.frags[i]);
            }
        }
        self.oldhealth = plyr.health;
    }

    fn update_face(&mut self, world: &World) {
        let plyr = &world.players[world.consoleplayer];
        if self.priority < 10 && plyr.health == 0 {
            self.priority = 9;
            self.faceindex = DEADFACE;
            self.facecount = 1;
        }
        if self.priority < 9 && plyr.bonuscount != 0 {
            let mut doevilgrin = false;
            for i in 0..9 {
                if self.oldweaponsowned[i] != plyr.weaponowned[i] {
                    doevilgrin = true;
                    self.oldweaponsowned[i] = plyr.weaponowned[i];
                }
            }
            if doevilgrin {
                self.priority = 8;
                self.facecount = 70;
                self.faceindex = self.calc_pain_offset(plyr) + EVILGRINOFFSET;
            }
        }
        if self.priority < 8 && plyr.damagecount != 0 {
            if let Some(att) = plyr.attacker {
                if Some(att) != plyr.mo {
                    self.priority = 7;
                    if plyr.health - self.oldhealth > MUCHPAIN {
                        self.facecount = 35;
                        self.faceindex = self.calc_pain_offset(plyr) + OUCHOFFSET;
                    } else if let Some(me) = plyr.mo {
                        let mo = world.mo(me);
                        let a = world.mo(att);
                        let badguyangle = point_to_angle2(mo.x, mo.y, a.x, a.y);
                        let (diffang, i) = if badguyangle > mo.angle {
                            let d = badguyangle.wrapping_sub(mo.angle);
                            (d, d > ANG180)
                        } else {
                            let d = mo.angle.wrapping_sub(badguyangle);
                            (d, d <= ANG180)
                        };
                        self.facecount = 35;
                        self.faceindex = self.calc_pain_offset(plyr);
                        if diffang < ANG45 {
                            self.faceindex += RAMPAGEOFFSET;
                        } else if i {
                            self.faceindex += TURNOFFSET;
                        } else {
                            self.faceindex += TURNOFFSET + 1;
                        }
                    }
                }
            }
        }
        if self.priority < 7 && plyr.damagecount != 0 {
            if plyr.health - self.oldhealth > MUCHPAIN {
                self.priority = 7;
                self.facecount = 35;
                self.faceindex = self.calc_pain_offset(plyr) + OUCHOFFSET;
            } else {
                self.priority = 6;
                self.facecount = 35;
                self.faceindex = self.calc_pain_offset(plyr) + RAMPAGEOFFSET;
            }
        }
        if self.priority < 6 {
            if plyr.attackdown {
                if self.lastattackdown == -1 {
                    self.lastattackdown = 70;
                } else {
                    self.lastattackdown -= 1;
                    if self.lastattackdown == 0 {
                        self.priority = 5;
                        self.faceindex = self.calc_pain_offset(plyr) + RAMPAGEOFFSET;
                        self.facecount = 1;
                        self.lastattackdown = 1;
                    }
                }
            } else {
                self.lastattackdown = -1;
            }
        }
        if self.priority < 5 && (plyr.cheats & CF_GODMODE != 0 || plyr.powers[PW_INVULNERABILITY] != 0) {
            self.priority = 4;
            self.faceindex = GODFACE;
            self.facecount = 1;
        }
        if self.facecount == 0 {
            self.faceindex = self.calc_pain_offset(plyr) + self.randomnumber % 3;
            self.facecount = 17;
            self.priority = 0;
        }
        self.facecount -= 1;
    }

    /// Current face graphic index (for tests / the intermission).
    pub fn face_index(&self) -> i32 {
        self.faceindex
    }

    /// Draws the bar for one level picture (chapter 10 §1.2). Call in every level picture (also
    /// when the bar is hidden, with `visible` false), after the automap and before the 3D view.
    pub fn drawer(&mut self, video: &mut Video, wad: &Wad, world: &World, f: &StFrame) {
        let mut refresh = f.force_complete || (self.last_fullscreen && !f.fullscreen);
        if self.help_hist[1] && !self.help_hist[0] {
            refresh = true;
        }
        self.help_hist = [f.in_help, self.help_hist[0]];
        self.last_fullscreen = f.fullscreen;
        let complete = self.firsttime || refresh;
        self.firsttime = false;
        if !f.visible {
            return;
        }
        let [s0, _, _, _, bg] = &mut video.screens;
        if complete {
            // the empty bar
            if let Some(b) = wad.lump_by_name("STBAR") {
                super::draw(bg, 0, ST_Y, b);
            } else {
                super::draw_named(bg, wad, 0, ST_Y, "STMBARL");
                super::draw_named(bg, wad, 104, ST_Y, "STMBARR");
            }
            if f.netgame {
                super::draw_named(bg, wad, 143, ST_Y, &format!("STFB{}", f.faceback_player));
            }
            crate::video::copy_rect(bg, s0, 0, ST_Y as usize, SCREENWIDTH, ST_HEIGHT as usize);
        }
        self.draw_widgets(s0, bg, wad, world, complete);
    }

    fn draw_widgets(&mut self, s0: &mut [u8], bg: &[u8], wad: &Wad, world: &World, refresh: bool) {
        let plyr = &world.players[world.consoleplayer];
        let deathmatch = world.deathmatch != 0;
        let tall: Vec<&[u8]> = (0..10).map(|i| super::patch(wad, &format!("STTNUM{}", i))).collect();
        let short: Vec<&[u8]> = (0..10).map(|i| super::patch(wad, &format!("STYSNUM{}", i))).collect();
        let minus = wad.lump_by_name("STTMINUS");

        // ammo of the carried weapon
        let ammotype = world.info.weapons.get(plyr.readyweapon as usize).map(|w| w.ammo).unwrap_or(AM_NOAMMO);
        let ready = if ammotype == AM_NOAMMO || ammotype < 0 || ammotype > 3 { 1994 } else { plyr.ammo[ammotype as usize] };
        draw_num(s0, bg, &tall, minus, 44, 171, 3, ready);
        let rows = [173, 179, 191, 185]; // clip, shell, cell, rockets (index = ammo type)
        for i in 0..4 {
            draw_num(s0, bg, &short, minus, 288, rows[i], 3, plyr.ammo[i]);
            draw_num(s0, bg, &short, minus, 314, rows[i], 3, plyr.maxammo[i]);
        }
        let percent = super::patch(wad, "STTPRCNT");
        if refresh {
            super::draw(s0, 90, 171, percent);
        }
        draw_num(s0, bg, &tall, minus, 90, 171, 3, plyr.health);
        if refresh {
            super::draw(s0, 221, 171, percent);
        }
        draw_num(s0, bg, &tall, minus, 221, 171, 3, plyr.armorpoints);

        // arms panel
        let notdm = !deathmatch;
        if self.old_armsbg != Some(notdm) || refresh {
            if notdm {
                super::draw_named(s0, wad, 104, 168, "STARMS");
            } else {
                let p = Patch::new(super::patch(wad, "STARMS"));
                restore(s0, bg, 104 - p.leftoffset, 168 - p.topoffset, p.width, p.height);
            }
            self.old_armsbg = Some(notdm);
        }
        // weapon numbers
        if notdm {
            for i in 0..6 {
                let inum = if plyr.weaponowned[i + 1] { 1 } else { 0 };
                let old = self.old_arms[i].inum;
                if old != inum || refresh {
                    let x = 111 + (i as i32 % 3) * 12;
                    let y = 172 + (i as i32 / 3) * 10;
                    let name = |n: i32| if n == 1 { format!("STYSNUM{}", i + 2) } else { format!("STGNUM{}", i + 2) };
                    if old != -1 {
                        let p = Patch::new(super::patch(wad, &name(old)));
                        restore(s0, bg, x - p.leftoffset, y - p.topoffset, p.width, p.height);
                    }
                    super::draw_named(s0, wad, x, y, &name(inum));
                    self.old_arms[i].inum = inum;
                }
            }
        }
        // face
        if self.old_face.inum != self.faceindex || refresh {
            if self.old_face.inum != -1 {
                let p = Patch::new(super::patch(wad, &face_name(self.old_face.inum)));
                restore(s0, bg, 143 - p.leftoffset, 168 - p.topoffset, p.width, p.height);
            }
            super::draw_named(s0, wad, 143, 168, &face_name(self.faceindex));
            self.old_face.inum = self.faceindex;
        }
        // keys
        for i in 0..3 {
            let inum = self.keyboxes[i];
            let old = self.old_keys[i].inum;
            if (old != inum || refresh) && inum != -1 {
                let y = 171 + 10 * i as i32;
                if old != -1 {
                    let p = Patch::new(super::patch(wad, &format!("STKEYS{}", old)));
                    restore(s0, bg, 239 - p.leftoffset, y - p.topoffset, p.width, p.height);
                }
                super::draw_named(s0, wad, 239, y, &format!("STKEYS{}", inum));
                self.old_keys[i].inum = inum;
            }
        }
        // frags
        if deathmatch {
            draw_num(s0, bg, &tall, minus, 138, 171, 2, self.fragscount);
        }
    }
}

fn restore(s0: &mut [u8], bg: &[u8], x: i32, y: i32, w: i32, h: i32) {
    if x < 0 || y < 0 || w <= 0 || h <= 0 || x + w > 320 || y + h > 200 {
        return;
    }
    crate::video::copy_rect(bg, s0, x as usize, y as usize, w as usize, h as usize);
}

/// A number right-aligned at x (chapter 10 §1.3), after restoring its field from the empty bar.
fn draw_num(s0: &mut [u8], bg: &[u8], digits: &[&[u8]], minus: Option<&[u8]>, x: i32, y: i32, width: i32, value: i32) {
    let p0 = Patch::new(digits[0]);
    let w = p0.width;
    let h = p0.height;
    let mut numdigits = width;
    let mut num = value;
    let neg = num < 0;
    if neg {
        if numdigits == 2 && num < -9 {
            num = -9;
        } else if numdigits == 3 && num < -99 {
            num = -99;
        }
        num = -num;
    }
    let mut cx = x - numdigits * w;
    restore(s0, bg, cx, y, w * numdigits, h);
    if num == 1994 {
        return;
    }
    cx = x;
    if num == 0 {
        super::draw(s0, cx - w, y, digits[0]);
    }
    while num != 0 && numdigits != 0 {
        numdigits -= 1;
        cx -= w;
        super::draw(s0, cx, y, digits[(num % 10) as usize]);
        num /= 10;
    }
    if neg {
        if let Some(m) = minus {
            super::draw(s0, cx - 8, y, m);
        }
    }
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    let mut world = World::new(t.info.clone(), t.game.mode, t.game.version);
    world.playeringame[0] = true;
    // a body for the attack direction
    world.mobjs.push(Mobj { x: 0, y: 0, angle: 0, ..Default::default() });
    world.mobjs.push(Mobj { x: 100 << 16, y: 10 << 16, ..Default::default() });
    {
        let p = &mut world.players[0];
        p.mo = Some(0);
        p.health = 67;
        p.armorpoints = 42;
        p.readyweapon = WP_SHOTGUN;
        p.weaponowned = [true, true, true, false, true, false, false, false, false];
        p.ammo = [123, 17, 0, 4];
        p.maxammo = [200, 50, 300, 50];
        p.cards = [true, false, true, false, true, false];
    }
    let mut sb = StatusBar::new();
    t.clear(0);
    sb.on_body_created(&world);
    let fr = StFrame { visible: true, ..Default::default() };
    for _ in 0..5 {
        sb.ticker(&world, &mut t.host);
    }
    sb.drawer(&mut t.video, &t.wad, &world, &fr);
    t.save("stbar_normal", 0);
    // hurt from the right side: turned face, red palette
    world.players[0].damagecount = 20;
    world.players[0].attacker = Some(1);
    world.players[0].health = 15;
    sb.ticker(&world, &mut t.host);
    sb.drawer(&mut t.video, &t.wad, &world, &fr);
    let pal = sb.update_palette(&world).unwrap_or(0);
    t.save("stbar_hurt", pal);
    // weapon pickup grin, number changes -> hole in the arms panel
    world.players[0].damagecount = 0;
    world.players[0].bonuscount = 6;
    world.players[0].weaponowned[5] = true;
    world.players[0].health = 100;
    world.players[0].readyweapon = WP_FIST;
    sb.ticker(&world, &mut t.host);
    sb.drawer(&mut t.video, &t.wad, &world, &fr);
    let pal = sb.update_palette(&world).unwrap_or(0);
    t.save("stbar_grin", pal);
    // god mode, negative armor, complete drawing with holes
    world.players[0].bonuscount = 0;
    world.players[0].cheats = CF_GODMODE;
    world.players[0].armorpoints = -150;
    world.players[0].ammo[0] = 1994;
    sb.ticker(&world, &mut t.host);
    sb.drawer(&mut t.video, &t.wad, &world, &StFrame { force_complete: true, ..fr });
    t.save("stbar_god", 0);
    // deathmatch with frags, network face background
    world.deathmatch = 1;
    world.players[0].frags = [2, 5, 1, 0];
    world.players[0].cheats = 0;
    sb.on_body_created(&world);
    sb.ticker(&world, &mut t.host);
    sb.drawer(&mut t.video, &t.wad, &world, &StFrame { netgame: true, faceback_player: 1, ..fr });
    t.save("stbar_dm", 0);
}
