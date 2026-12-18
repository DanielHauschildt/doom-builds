//! The automap (chapter 10 §3).
use crate::event::*;
use crate::fixed::*;
use crate::game::level::{ML_DONTDRAW, ML_MAPPED, ML_SECRET};
use crate::game::types::PW_ALLMAP;
use crate::game::Game;
use crate::ui::gfx::{draw_pic, Pic};
use crate::video::SCREENWIDTH;
use crate::wad::Wad;

const F_W: i32 = 320;
const F_H: i32 = 168;
const F_PANINC: i32 = 4;
const M_ZOOMIN: i32 = 66846;
const M_ZOOMOUT: i32 = 64250;
const MAX_SCALE: i32 = 344064;
const NUMMARKS: usize = 10;

const BACKGROUND: u8 = 0;
const GRIDCOLOR: u8 = 104;
const WALLCOLOR: u8 = 176;
const TELECOLOR: u8 = 184;
const FDWALLCOLOR: u8 = 64;
const CDWALLCOLOR: u8 = 231;
const TSWALLCOLOR: u8 = 96;
const ALLMAPCOLOR: u8 = 99;
const PLAYERCOLOR: u8 = 209;
const THINGCOLOR: u8 = 112;
const XHAIRCOLOR: u8 = 96;
const THEIR_COLORS: [u8; 4] = [112, 96, 64, 176];
const INVISCOLOR: u8 = 246;

type MLine = ((i32, i32), (i32, i32));

const PLAYER_ARROW: [MLine; 7] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 299593)),
    ((1198372, 0), (599186, -299593)),
    ((-1048576, 0), (-1348168, 299593)),
    ((-1048576, 0), (-1348168, -299593)),
    ((-748983, 0), (-1048576, 299593)),
    ((-748983, 0), (-1048576, -299593)),
];

const CHEAT_PLAYER_ARROW: [MLine; 16] = [
    ((-1048576, 0), (1198372, 0)),
    ((1198372, 0), (599186, 199728)),
    ((1198372, 0), (599186, -199728)),
    ((-1048576, 0), (-1348168, 199728)),
    ((-1048576, 0), (-1348168, -199728)),
    ((-748983, 0), (-1048576, 199728)),
    ((-748983, 0), (-1048576, -199728)),
    ((-599186, 0), (-599186, -199728)),
    ((-599186, -199728), (-399458, -199728)),
    ((-399458, -199728), (-399458, 299593)),
    ((-199728, 0), (-199728, -199728)),
    ((-199728, -199728), (0, -199728)),
    ((0, -199728), (0, 299593)),
    ((199728, 299593), (199728, -171196)),
    ((199728, -171196), (237177, -208645)),
    ((237177, -208645), (319565, -171196)),
];

const THING_TRIANGLE: [MLine; 3] = [
    ((-524288, -734000), (1048576, 0)),
    ((1048576, 0), (-524288, 734000)),
    ((-524288, 734000), (-524288, -734000)),
];

pub struct Automap {
    marknums: Vec<Pic>,
    active: bool,
    /// "stopped" of the original: false after a new/loaded game closed the map without feeding the cheats.
    stopped: bool,
    lastlevel: i32,
    lastepisode: i32,

    pub followplayer: bool,
    pub grid: bool,
    /// cheat state 0, 1, 2
    pub cheating: i32,
    /// "overview" (the `0` key)
    pub bigstate: bool,
    /// The program was started with -playdemo (a recording from the command line): deathmatch shows every arrow.
    pub singledemo: bool,
    cheat_pos: usize,

    pnum: usize,
    m_x: i32, m_y: i32, m_w: i32, m_h: i32, m_x2: i32, m_y2: i32,
    old_m_x: i32, old_m_y: i32, old_m_w: i32, old_m_h: i32,
    min_x: i32, min_y: i32, max_x: i32, max_y: i32,
    min_scale_mtof: i32,
    max_scale_mtof: i32,
    scale_mtof: i32,
    scale_ftom: i32,
    paninc: (i32, i32),
    mtof_zoommul: i32,
    ftom_zoommul: i32,
    oldloc: (i32, i32),
    markpoints: [(i32, i32); NUMMARKS],
    markpointnum: usize,

    bar_refresh: bool,
    cheat_feeds: u32,
}

impl Automap {
    pub fn new(wad: &Wad) -> Automap {
        Automap {
            marknums: (0..10).map(|i| Pic::load(wad, &format!("AMMNUM{}", i))).collect(),
            active: false, stopped: true, lastlevel: -1, lastepisode: -1,
            followplayer: true, grid: false, cheating: 0, bigstate: false, singledemo: false, cheat_pos: 0,
            pnum: 0, m_x: 0, m_y: 0, m_w: 0, m_h: 0, m_x2: 0, m_y2: 0, old_m_x: 0, old_m_y: 0, old_m_w: 0, old_m_h: 0,
            min_x: 0, min_y: 0, max_x: 0, max_y: 0, min_scale_mtof: 0, max_scale_mtof: MAX_SCALE,
            scale_mtof: 0x10000, scale_ftom: 0x10000, paninc: (0, 0), mtof_zoommul: FRACUNIT, ftom_zoommul: FRACUNIT,
            oldloc: (i32::MAX, 0), markpoints: [(-1, 0); NUMMARKS], markpointnum: 0, bar_refresh: false, cheat_feeds: 0,
        }
    }

    pub fn is_active(&self) -> bool { self.active }

    /// True once after the map opened: the status bar must be drawn completely (10 §3.2 step 3).
    pub fn take_bar_refresh(&mut self) -> bool { std::mem::take(&mut self.bar_refresh) }

    /// How many keys with code 0 the cheats of chapter 01 must get now (10 §3.2 "closing feeds the cheats").
    pub fn take_cheat_feeds(&mut self) -> u32 { std::mem::take(&mut self.cheat_feeds) }

    #[inline] fn mtof(&self, x: i32) -> i32 { fixed_mul(x, self.scale_mtof) >> 16 }
    #[inline] fn ftom(&self, x: i32) -> i32 { fixed_mul(x << 16, self.scale_ftom) }
    #[inline] fn cxmtof(&self, x: i32) -> i32 { self.mtof(x.wrapping_sub(self.m_x)) }
    #[inline] fn cymtof(&self, y: i32) -> i32 { F_H - self.mtof(y.wrapping_sub(self.m_y)) }

    fn body(&self, game: &Game, p: usize) -> Option<(i32, i32, u32)> {
        let lvl = game.level.as_ref()?;
        let m = lvl.mobjs.get(game.players[p].mo? as usize)?;
        Some((m.x, m.y, m.angle))
    }

    fn activate_new_scale(&mut self) {
        self.m_x = self.m_x.wrapping_add(self.m_w / 2);
        self.m_y = self.m_y.wrapping_add(self.m_h / 2);
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        self.m_x = self.m_x.wrapping_sub(self.m_w / 2);
        self.m_y = self.m_y.wrapping_sub(self.m_h / 2);
        self.m_x2 = self.m_x.wrapping_add(self.m_w);
        self.m_y2 = self.m_y.wrapping_add(self.m_h);
    }

    fn min_out_window_scale(&mut self) {
        self.scale_mtof = self.min_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }

    fn max_out_window_scale(&mut self) {
        self.scale_mtof = self.max_scale_mtof;
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
        self.activate_new_scale();
    }

    fn change_window_loc(&mut self) {
        if self.paninc != (0, 0) {
            self.followplayer = false;
            self.oldloc.0 = i32::MAX;
        }
        self.m_x = self.m_x.wrapping_add(self.paninc.0);
        self.m_y = self.m_y.wrapping_add(self.paninc.1);
        if self.m_x.wrapping_add(self.m_w / 2) > self.max_x { self.m_x = self.max_x.wrapping_sub(self.m_w / 2); }
        else if self.m_x.wrapping_add(self.m_w / 2) < self.min_x { self.m_x = self.min_x.wrapping_sub(self.m_w / 2); }
        if self.m_y.wrapping_add(self.m_h / 2) > self.max_y { self.m_y = self.max_y.wrapping_sub(self.m_h / 2); }
        else if self.m_y.wrapping_add(self.m_h / 2) < self.min_y { self.m_y = self.min_y.wrapping_sub(self.m_h / 2); }
        self.m_x2 = self.m_x.wrapping_add(self.m_w);
        self.m_y2 = self.m_y.wrapping_add(self.m_h);
    }

    fn clear_marks(&mut self) {
        self.markpoints = [(-1, 0); NUMMARKS];
        self.markpointnum = 0;
    }

    fn level_init(&mut self, game: &Game) {
        self.clear_marks();
        // limits of the level
        let (mut min_x, mut min_y, mut max_x, mut max_y) = (i32::MAX, i32::MAX, -i32::MAX, -i32::MAX);
        for v in &game.lvl().map.vertexes {
            if v.x < min_x { min_x = v.x; } else if v.x > max_x { max_x = v.x; }
            if v.y < min_y { min_y = v.y; } else if v.y > max_y { max_y = v.y; }
        }
        self.min_x = min_x; self.min_y = min_y; self.max_x = max_x; self.max_y = max_y;
        let max_w = max_x.wrapping_sub(min_x);
        let max_h = max_y.wrapping_sub(min_y);
        let a = fixed_div(F_W << 16, max_w);
        let b = fixed_div(F_H << 16, max_h);
        self.min_scale_mtof = a.min(b);
        self.max_scale_mtof = MAX_SCALE;
        self.scale_mtof = fixed_div(self.min_scale_mtof, 45875);
        if self.scale_mtof > self.max_scale_mtof { self.scale_mtof = self.min_scale_mtof; }
        self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
    }

    /// Opens the map (10 §3.2). Normally done by the responder on Tab.
    pub fn start(&mut self, game: &mut Game) {
        if !self.stopped { self.stop(); }
        self.stopped = false;
        if self.lastlevel != game.gamemap || self.lastepisode != game.gameepisode {
            self.level_init(game);
            self.lastlevel = game.gamemap;
            self.lastepisode = game.gameepisode;
        }
        // init variables
        self.active = true;
        self.oldloc.0 = i32::MAX;
        self.paninc = (0, 0);
        self.ftom_zoommul = FRACUNIT;
        self.mtof_zoommul = FRACUNIT;
        self.m_w = self.ftom(F_W);
        self.m_h = self.ftom(F_H);
        let mut pnum = game.consoleplayer;
        if !game.playeringame[pnum] {
            pnum = (0..4).find(|&i| game.playeringame[i]).unwrap_or(0);
        }
        self.pnum = pnum;
        if let Some((x, y, _)) = self.body(game, pnum) {
            self.m_x = x.wrapping_sub(self.m_w / 2);
            self.m_y = y.wrapping_sub(self.m_h / 2);
        }
        self.change_window_loc();
        self.old_m_x = self.m_x; self.old_m_y = self.m_y; self.old_m_w = self.m_w; self.old_m_h = self.m_h;
        self.bar_refresh = true;
    }

    /// Closes the map if it is open, without changing "overview": the local player died or the level was completed
    /// (10 §3.2). Feeds the cheats a key 0 (see take_cheat_feeds).
    pub fn close(&mut self) {
        if self.active { self.stop(); }
    }

    fn stop(&mut self) {
        self.active = false;
        self.stopped = true;
        self.cheat_feeds += 1;
    }

    /// A new or loaded game closes the map without feeding the cheats (that happens at the next opening).
    pub fn close_for_new_game(&mut self) {
        self.active = false;
    }

    fn message(&self, game: &mut Game, text: String) { game.players[self.pnum].message = Some(text); }

    /// Keys (10 §3.2, §3.3). Call in a level after the chat and the cheats. Returns true if the key is used up.
    pub fn responder(&mut self, game: &mut Game, ev: &Event) -> bool {
        let mut rc = false;
        if !self.active {
            if *ev == Event::KeyDown(KEY_TAB) {
                self.start(game);
                game.viewactive = false;
                rc = true;
            }
            return rc;
        }
        match *ev {
            Event::KeyDown(key) => {
                rc = true;
                match key {
                    KEY_RIGHTARROW => { if !self.followplayer { self.paninc.0 = self.ftom(F_PANINC); } else { rc = false; } }
                    KEY_LEFTARROW => { if !self.followplayer { self.paninc.0 = -self.ftom(F_PANINC); } else { rc = false; } }
                    KEY_UPARROW => { if !self.followplayer { self.paninc.1 = self.ftom(F_PANINC); } else { rc = false; } }
                    KEY_DOWNARROW => { if !self.followplayer { self.paninc.1 = -self.ftom(F_PANINC); } else { rc = false; } }
                    KEY_MINUS => { self.mtof_zoommul = M_ZOOMOUT; self.ftom_zoommul = M_ZOOMIN; }
                    KEY_EQUALS => { self.mtof_zoommul = M_ZOOMIN; self.ftom_zoommul = M_ZOOMOUT; }
                    KEY_TAB => {
                        self.bigstate = false;
                        game.viewactive = true;
                        self.stop();
                    }
                    k if k == b'0' as i32 => {
                        self.bigstate = !self.bigstate;
                        if self.bigstate {
                            self.old_m_x = self.m_x; self.old_m_y = self.m_y; self.old_m_w = self.m_w; self.old_m_h = self.m_h;
                            self.min_out_window_scale();
                        } else {
                            self.m_w = self.old_m_w; self.m_h = self.old_m_h;
                            if !self.followplayer { self.m_x = self.old_m_x; self.m_y = self.old_m_y; }
                            else if let Some((x, y, _)) = self.body(game, self.pnum) {
                                self.m_x = x.wrapping_sub(self.m_w / 2);
                                self.m_y = y.wrapping_sub(self.m_h / 2);
                            }
                            self.m_x2 = self.m_x.wrapping_add(self.m_w);
                            self.m_y2 = self.m_y.wrapping_add(self.m_h);
                            self.scale_mtof = fixed_div(F_W << 16, self.m_w);
                            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
                        }
                    }
                    k if k == b'f' as i32 => {
                        self.followplayer = !self.followplayer;
                        self.oldloc.0 = i32::MAX;
                        let t = game.info.text(if self.followplayer { "follow mode on" } else { "follow mode off" }).to_string();
                        self.message(game, t);
                    }
                    k if k == b'g' as i32 => {
                        self.grid = !self.grid;
                        let t = game.info.text(if self.grid { "grid on" } else { "grid off" }).to_string();
                        self.message(game, t);
                    }
                    k if k == b'm' as i32 => {
                        let t = format!("{} {}", game.info.text("marked spot"), self.markpointnum);
                        self.message(game, t);
                        self.markpoints[self.markpointnum] = (self.m_x.wrapping_add(self.m_w / 2), self.m_y.wrapping_add(self.m_h / 2));
                        self.markpointnum = (self.markpointnum + 1) % NUMMARKS;
                    }
                    k if k == b'c' as i32 => {
                        self.clear_marks();
                        let t = game.info.text("marks cleared").to_string();
                        self.message(game, t);
                    }
                    _ => { rc = false; }
                }
                if game.deathmatch == 0 && self.check_cheat(game, key) {
                    rc = false;
                    self.cheating = (self.cheating + 1) % 3;
                }
            }
            Event::KeyUp(key) => {
                rc = false;
                match key {
                    KEY_RIGHTARROW | KEY_LEFTARROW => { if !self.followplayer { self.paninc.0 = 0; } }
                    KEY_UPARROW | KEY_DOWNARROW => { if !self.followplayer { self.paninc.1 = 0; } }
                    KEY_MINUS | KEY_EQUALS => { self.mtof_zoommul = FRACUNIT; self.ftom_zoommul = FRACUNIT; }
                    _ => {}
                }
            }
            _ => {}
        }
        rc
    }

    /// The `iddt` cheat by the rule of chapter 01 §9.1.
    fn check_cheat(&mut self, game: &Game, key: i32) -> bool {
        let seq: &[u8] = game.info.cheats.get("Map cheat").map(|v| v.as_slice()).unwrap_or(b"iddt");
        if seq.is_empty() { return false; }
        let k = if (b'A' as i32..=b'Z' as i32).contains(&key) { key + 32 } else { key };
        if self.cheat_pos < seq.len() && k == seq[self.cheat_pos].to_ascii_lowercase() as i32 { self.cheat_pos += 1; } else { self.cheat_pos = 0; }
        if self.cheat_pos >= seq.len() { self.cheat_pos = 0; return true; }
        false
    }

    /// Once per tic of a level while the map is open, also when paused (10 §3.4). Call after the status bar ticker.
    pub fn ticker(&mut self, game: &mut Game) {
        if !self.active { return; }
        if self.followplayer {
            if let Some((x, y, _)) = self.body(game, self.pnum) {
                if self.oldloc != (x, y) {
                    self.m_x = self.ftom(self.mtof(x)).wrapping_sub(self.m_w / 2);
                    self.m_y = self.ftom(self.mtof(y)).wrapping_sub(self.m_h / 2);
                    self.m_x2 = self.m_x.wrapping_add(self.m_w);
                    self.m_y2 = self.m_y.wrapping_add(self.m_h);
                    self.oldloc = (x, y);
                }
            }
        }
        if self.ftom_zoommul != FRACUNIT {
            self.scale_mtof = fixed_mul(self.scale_mtof, self.mtof_zoommul);
            self.scale_ftom = fixed_div(FRACUNIT, self.scale_mtof);
            if self.scale_mtof < self.min_scale_mtof { self.min_out_window_scale(); }
            else if self.scale_mtof > self.max_scale_mtof { self.max_out_window_scale(); }
            else { self.activate_new_scale(); }
        }
        if self.paninc != (0, 0) { self.change_window_loc(); }
    }

    /// Draws the map into rows 0..167 of the screen (10 §3.5). Call only while it is open.
    pub fn drawer(&self, game: &Game, screen: &mut [u8]) {
        if !self.active { return; }
        screen[..(F_W * F_H) as usize].fill(BACKGROUND);
        let lvl = game.lvl();
        let map = &lvl.map;
        if self.grid { self.draw_grid(game, screen); }
        // walls
        let plr = &game.players[self.pnum];
        for l in &map.lines {
            let a = map.vertexes[l.v1]; let b = map.vertexes[l.v2];
            let ml = ((a.x, a.y), (b.x, b.y));
            if self.cheating != 0 || l.flags & ML_MAPPED != 0 {
                if l.flags & ML_DONTDRAW != 0 && self.cheating == 0 { continue; }
                match l.backsector {
                    None => self.draw_mline(screen, ml, WALLCOLOR),
                    Some(bs) => {
                        let fs = &map.sectors[l.frontsector];
                        let bs = &map.sectors[bs];
                        if l.special == 39 { self.draw_mline(screen, ml, TELECOLOR); }
                        else if l.flags & ML_SECRET != 0 { self.draw_mline(screen, ml, WALLCOLOR); }
                        else if bs.floorheight != fs.floorheight { self.draw_mline(screen, ml, FDWALLCOLOR); }
                        else if bs.ceilingheight != fs.ceilingheight { self.draw_mline(screen, ml, CDWALLCOLOR); }
                        else if self.cheating != 0 { self.draw_mline(screen, ml, TSWALLCOLOR); }
                    }
                }
            } else if plr.powers[PW_ALLMAP] != 0 && l.flags & ML_DONTDRAW == 0 {
                self.draw_mline(screen, ml, ALLMAPCOLOR);
            }
        }
        // players
        if !game.netgame {
            if let Some((x, y, ang)) = self.body(game, self.pnum) {
                if self.cheating != 0 { self.draw_line_character(screen, &CHEAT_PLAYER_ARROW, ang, PLAYERCOLOR, x, y); }
                else { self.draw_line_character(screen, &PLAYER_ARROW, ang, PLAYERCOLOR, x, y); }
            }
        } else {
            for i in 0..4 {
                let p = &game.players[i];
                if game.deathmatch != 0 && !self.singledemo && i != self.pnum { continue; }
                if !game.playeringame[i] { continue; }
                let color = if p.powers[crate::game::types::PW_INVISIBILITY] != 0 { INVISCOLOR } else { THEIR_COLORS[i] };
                if let Some((x, y, ang)) = self.body(game, i) {
                    self.draw_line_character(screen, &PLAYER_ARROW, ang, color, x, y);
                }
            }
        }
        // things
        if self.cheating == 2 {
            for s in 0..map.numsectors() {
                let mut t = map.sectors[s].thinglist;
                let mut guard = 0;
                while let Some(id) = t {
                    let Some(m) = lvl.mobjs.get(id as usize) else { break };
                    self.draw_line_character(screen, &THING_TRIANGLE, m.angle, THINGCOLOR, m.x, m.y);
                    t = m.snext;
                    guard += 1;
                    if guard > 1_000_000 { break; }
                }
            }
        }
        // crosshair
        screen[((F_W * (F_H + 1)) / 2) as usize] = XHAIRCOLOR;
        // marks
        for i in 0..NUMMARKS {
            let (mx, my) = self.markpoints[i];
            if mx != -1 {
                let fx = self.cxmtof(mx);
                let fy = self.cymtof(my);
                if fx >= 0 && fx <= F_W - 5 && fy >= 0 && fy <= F_H - 6 { draw_pic(screen, fx, fy, &self.marknums[i]); }
            }
        }
    }

    fn draw_grid(&self, game: &Game, screen: &mut [u8]) {
        let map = &game.lvl().map;
        const BLOCK: i32 = 128 << 16;
        let mut start = self.m_x;
        let r = start.wrapping_sub(map.bmaporgx) % BLOCK;
        if r != 0 { start = start.wrapping_add(BLOCK - r); }
        let end = self.m_x.wrapping_add(self.m_w);
        let mut x = start;
        while x < end {
            self.draw_mline(screen, ((x, self.m_y), (x, self.m_y.wrapping_add(self.m_h))), GRIDCOLOR);
            x = x.wrapping_add(BLOCK);
            if x < start { break; }
        }
        let mut start = self.m_y;
        let r = start.wrapping_sub(map.bmaporgy) % BLOCK;
        if r != 0 { start = start.wrapping_add(BLOCK - r); }
        let end = self.m_y.wrapping_add(self.m_h);
        let mut y = start;
        while y < end {
            self.draw_mline(screen, ((self.m_x, y), (self.m_x.wrapping_add(self.m_w), y)), GRIDCOLOR);
            y = y.wrapping_add(BLOCK);
            if y < start { break; }
        }
    }

    fn draw_line_character(&self, screen: &mut [u8], lines: &[MLine], angle: u32, color: u8, x: i32, y: i32) {
        let rot = |(px, py): (i32, i32)| -> (i32, i32) {
            let (mut px, mut py) = (px, py);
            if angle != 0 {
                let f = fine(angle);
                let c = finecosine(f); let s = finesine(f);
                let nx = fixed_mul(px, c).wrapping_sub(fixed_mul(py, s));
                py = fixed_mul(px, s).wrapping_add(fixed_mul(py, c));
                px = nx;
            }
            (px.wrapping_add(x), py.wrapping_add(y))
        };
        for &(a, b) in lines {
            self.draw_mline(screen, (rot(a), rot(b)), color);
        }
    }

    fn draw_mline(&self, screen: &mut [u8], ml: MLine, color: u8) {
        if let Some(fl) = self.clip_mline(ml) { draw_fline(screen, fl, color); }
    }

    fn clip_mline(&self, ml: MLine) -> Option<MLine> {
        const LEFT: i32 = 1; const RIGHT: i32 = 2; const BOTTOM: i32 = 4; const TOP: i32 = 8;
        let ((ax, ay), (bx, by)) = ml;
        let mut oc1 = 0; let mut oc2 = 0;
        if ay > self.m_y2 { oc1 = TOP; } else if ay < self.m_y { oc1 = BOTTOM; }
        if by > self.m_y2 { oc2 = TOP; } else if by < self.m_y { oc2 = BOTTOM; }
        if oc1 & oc2 != 0 { return None; }
        if ax < self.m_x { oc1 |= LEFT; } else if ax > self.m_x2 { oc1 |= RIGHT; }
        if bx < self.m_x { oc2 |= LEFT; } else if bx > self.m_x2 { oc2 |= RIGHT; }
        if oc1 & oc2 != 0 { return None; }
        let mut a = (self.cxmtof(ax), self.cymtof(ay));
        let mut b = (self.cxmtof(bx), self.cymtof(by));
        let outcode = |(x, y): (i32, i32)| -> i32 {
            let mut oc = 0;
            if y < 0 { oc |= TOP; } else if y >= F_H { oc |= BOTTOM; }
            if x < 0 { oc |= LEFT; } else if x >= F_W { oc |= RIGHT; }
            oc
        };
        oc1 = outcode(a); oc2 = outcode(b);
        if oc1 & oc2 != 0 { return None; }
        while oc1 | oc2 != 0 {
            let outside = if oc1 != 0 { oc1 } else { oc2 };
            let tmp;
            if outside & TOP != 0 {
                let dy = a.1.wrapping_sub(b.1); let dx = b.0.wrapping_sub(a.0);
                if dy == 0 { return None; }
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1) / dy), 0);
            } else if outside & BOTTOM != 0 {
                let dy = a.1.wrapping_sub(b.1); let dx = b.0.wrapping_sub(a.0);
                if dy == 0 { return None; }
                tmp = (a.0.wrapping_add(dx.wrapping_mul(a.1.wrapping_sub(F_H)) / dy), F_H - 1);
            } else if outside & RIGHT != 0 {
                let dy = b.1.wrapping_sub(a.1); let dx = b.0.wrapping_sub(a.0);
                if dx == 0 { return None; }
                tmp = (F_W - 1, a.1.wrapping_add(dy.wrapping_mul(F_W - 1 - a.0) / dx));
            } else {
                let dy = b.1.wrapping_sub(a.1); let dx = b.0.wrapping_sub(a.0);
                if dx == 0 { return None; }
                tmp = (0, a.1.wrapping_add(dy.wrapping_mul(a.0.wrapping_neg()) / dx));
            }
            if outside == oc1 { a = tmp; oc1 = outcode(a); } else { b = tmp; oc2 = outcode(b); }
            if oc1 & oc2 != 0 { return None; }
        }
        Some((a, b))
    }
}

/// Pixels of a line on the map (10 §3.7 step 4).
fn draw_fline(screen: &mut [u8], ((ax0, ay0), (bx, by)): MLine, color: u8) {
    if ax0 < 0 || ax0 >= F_W || bx < 0 || bx >= F_W || ay0 < 0 || ay0 >= F_H || by < 0 || by >= F_H { return; }
    let dx = bx - ax0; let ax = 2 * dx.abs(); let sx = if dx < 0 { -1 } else { 1 };
    let dy = by - ay0; let ay = 2 * dy.abs(); let sy = if dy < 0 { -1 } else { 1 };
    let (mut x, mut y) = (ax0, ay0);
    let mut put = |x: i32, y: i32| screen[y as usize * SCREENWIDTH + x as usize] = color;
    if ax > ay {
        let mut d = ay - ax / 2;
        loop {
            put(x, y);
            if x == bx { return; }
            if d >= 0 { y += sy; d -= ax; }
            x += sx; d += ay;
        }
    } else {
        let mut d = ax - ay / 2;
        loop {
            put(x, y);
            if y == by { return; }
            if d >= 0 { x += sx; d -= ay; }
            y += sy; d += ax;
        }
    }
}
