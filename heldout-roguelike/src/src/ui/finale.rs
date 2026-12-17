//! The finale: story texts, the end pictures of Doom 1 and the cast of Doom II (chapter 10 §6),
//! with the changes of the roguelike variant (VARIANT §4).
use super::{draw, font, patch, sfx, GameId, Mission, UiHost};
use crate::info::Info;
use crate::input::Event;
use crate::video::{Patch, SCREENWIDTH};
use crate::wad::Wad;

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;
/// state `player attack 1`
const S_PLAY_ATK1: i32 = 154;

/// What a tic of the finale asks for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FinaleResult {
    Continue,
    /// Doom II text done: going to the next level becomes the pending change.
    NextLevel,
    /// Roguelike, Doom 1: the episode text ended (a button with clock > 50, or the end picture
    /// would follow). The integrator goes on to the next episode or completes the run.
    EpisodeTextDone,
    /// Roguelike, Doom II: the text after MAP30 ended; the run is complete (no cast).
    RunComplete,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stage {
    Text,
    EndPicture,
    Cast,
}

/// The cast, in order: (type number in things.json, text key of the name).
static CAST: [(usize, &str); 17] = [
    (1, "cast zombieman"),
    (2, "cast shotgun guy"),
    (10, "cast chaingunner"),
    (11, "cast imp"),
    (12, "cast demon"),
    (18, "cast lost soul"),
    (14, "cast cacodemon"),
    (17, "cast hell knight"),
    (15, "cast baron"),
    (20, "cast arachnotron"),
    (22, "cast pain elemental"),
    (5, "cast revenant"),
    (8, "cast mancubus"),
    (3, "cast arch-vile"),
    (19, "cast spider mastermind"),
    (21, "cast cyberdemon"),
    (0, "cast player"),
];

pub struct Finale {
    commercial: bool,
    ultimate: bool,
    roguelike: bool,
    episode: i32,
    map: i32,
    text: String,
    flat: String,
    stage: Stage,
    /// finale clock
    count: i32,
    melt: bool,
    // bunny scroller: the highest `end` picture shown
    laststage: i32,
    // cast
    castnum: usize,
    caststate: i32,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: i32,
    castattacking: bool,
}

impl Default for Finale {
    fn default() -> Self {
        Self::new()
    }
}

impl Finale {
    pub fn new() -> Finale {
        Finale {
            commercial: false,
            ultimate: false,
            roguelike: false,
            episode: 1,
            map: 1,
            text: String::new(),
            flat: String::new(),
            stage: Stage::Text,
            count: 0,
            melt: false,
            laststage: 0,
            castnum: 0,
            caststate: 0,
            casttics: 0,
            castdeath: false,
            castframes: 0,
            castonmelee: 0,
            castattacking: false,
        }
    }

    /// Starts the finale (chapter 10 §6.1) after `map` of `episode` (the completed map; in Doom II
    /// 6, 11, 20, 30, 15 or 31). The caller closes the automap. `roguelike` switches on VARIANT §4.
    pub fn start(&mut self, game: &GameId, episode: i32, map: i32, roguelike: bool, info: &Info, host: &mut dyn UiHost) {
        self.commercial = game.commercial();
        self.ultimate = game.ultimate_or_later();
        self.roguelike = roguelike;
        self.episode = episode;
        self.map = map;
        self.stage = Stage::Text;
        self.count = 0;
        self.melt = false;
        let (key, flat, bg): (String, &str, &str) = if !self.commercial {
            host.change_music("victor", true);
            match episode {
                2 => ("finale E2".into(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".into(), "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4".into(), "MFLR8_3", "BGFLATE4"),
                // episode 1, and anything else (undefined)
                _ => ("finale E1".into(), "FLOOR4_8", "BGFLATE1"),
            }
        } else {
            host.change_music("read_m", true);
            let prefix = match game.mission {
                Mission::Plutonia => "finale Plutonia ",
                Mission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let (m, flat, bg) = match map {
                6 => ("MAP06", "SLIME16", "BGFLAT06"),
                11 => ("MAP11", "RROCK14", "BGFLAT11"),
                20 => ("MAP20", "RROCK07", "BGFLAT20"),
                15 => ("MAP15", "RROCK13", "BGFLAT15"),
                31 => ("MAP31", "RROCK19", "BGFLAT31"),
                _ => ("MAP30", "RROCK17", "BGFLAT30"),
            };
            (format!("{}{}", prefix, m), flat, bg)
        };
        self.text = info.text(&key).to_string();
        self.flat = info.bgflats.get(bg).cloned().unwrap_or_else(|| flat.to_string());
    }

    /// True once if the next picture must begin with a screen melt (end picture, cast start).
    pub fn take_melt_request(&mut self) -> bool {
        std::mem::replace(&mut self.melt, false)
    }

    /// The finale clock.
    pub fn clock(&self) -> i32 {
        self.count
    }

    /// One tic (chapter 10 §6.1). `buttons`: the command buttons of all four players, also of
    /// those not in the game.
    pub fn ticker(&mut self, buttons: [u8; 4], info: &Info, host: &mut dyn UiHost) -> FinaleResult {
        let mut result = FinaleResult::Continue;
        // 1. buttons
        if (self.commercial || self.roguelike) && self.count > 50 && buttons.iter().any(|&b| b != 0) {
            if !self.commercial {
                return FinaleResult::EpisodeTextDone;
            }
            if self.map == 30 {
                if self.roguelike {
                    return FinaleResult::RunComplete;
                }
                self.start_cast(info, host);
            } else {
                result = FinaleResult::NextLevel;
            }
        }
        // 2.
        self.count += 1;
        // 3.
        if self.stage == Stage::Cast {
            self.cast_ticker(info, host);
            return result;
        }
        if self.commercial {
            return result;
        }
        // 4.
        if self.stage == Stage::Text && self.count > self.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            if self.roguelike {
                return FinaleResult::EpisodeTextDone;
            }
            self.count = 0;
            self.stage = Stage::EndPicture;
            self.melt = true;
            if self.episode == 3 {
                host.change_music("bunny", false);
            }
        }
        // the `end` pictures of the bunny scroller: pistol for each higher number
        if self.stage == Stage::EndPicture && self.episode == 3 {
            if self.count >= 1130 && self.count < 1180 {
                self.laststage = 0;
            } else if self.count >= 1180 {
                let stage = ((self.count - 1180) / 5).min(6);
                if stage > self.laststage {
                    host.start_sound(sfx("pistol"));
                    self.laststage = stage;
                }
            }
        }
        result
    }

    fn start_cast(&mut self, info: &Info, host: &mut dyn UiHost) {
        self.melt = true;
        self.castnum = 0;
        self.caststate = info.mobjinfo[CAST[0].0].seestate;
        self.casttics = info.states[self.caststate as usize].tics;
        self.castdeath = false;
        self.stage = Stage::Cast;
        self.castframes = 0;
        self.castonmelee = 0;
        self.castattacking = false;
        host.change_music("evil", true);
    }

    fn cast_sound(st: i32) -> Option<&'static str> {
        Some(match st {
            154 => "dshtgn",
            185 => "pistol",
            218 => "shotgn",
            256 => "vilatk",
            336 => "skeswg",
            338 => "skepch",
            340 => "skeatk",
            377 | 380 | 383 => "firsht",
            417 | 418 | 419 => "shotgn",
            454 => "claw",
            486 => "sgtatk",
            505 | 538 | 567 => "firsht",
            590 => "sklatk",
            616 | 617 => "shotgn",
            648 => "plasma",
            685 | 687 | 689 => "rlaunc",
            710 => "sklatk",
            _ => return None,
        })
    }

    fn cast_ticker(&mut self, info: &Info, host: &mut dyn UiHost) {
        self.casttics -= 1;
        if self.casttics > 0 {
            return;
        }
        let ty = |s: &Self| CAST[s.castnum].0;
        let cur = info.states[self.caststate as usize];
        let mut stopattack = false;
        if cur.tics == -1 || cur.next == 0 {
            self.castnum = (self.castnum + 1) % CAST.len();
            self.castdeath = false;
            let mi = &info.mobjinfo[ty(self)];
            if mi.seesound > 0 {
                host.start_sound(mi.seesound);
            }
            self.caststate = mi.seestate;
            self.castframes = 0;
        } else if self.caststate == S_PLAY_ATK1 {
            stopattack = true;
        } else {
            let st = cur.next;
            self.caststate = st;
            self.castframes += 1;
            if let Some(s) = Self::cast_sound(st) {
                host.start_sound(sfx(s));
            }
        }
        if !stopattack && self.castframes == 12 {
            let mi = &info.mobjinfo[ty(self)];
            self.castattacking = true;
            self.caststate = if self.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
            self.castonmelee ^= 1;
            if self.caststate == 0 {
                self.caststate = if self.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
            }
        }
        if stopattack || (self.castattacking && (self.castframes == 24 || self.caststate == info.mobjinfo[ty(self)].seestate)) {
            self.castattacking = false;
            self.castframes = 0;
            self.caststate = info.mobjinfo[ty(self)].seestate;
        }
        self.casttics = info.states[self.caststate as usize].tics;
        if self.casttics == -1 {
            self.casttics = 15;
        }
    }

    /// Input during the finale (chapter 01 §2.2 step 5). Only the cast uses keys: each key going
    /// down is used up and kills the character (§6.3). Returns true if the event was used up.
    pub fn responder(&mut self, ev: &Event, info: &Info, host: &mut dyn UiHost) -> bool {
        if self.stage != Stage::Cast {
            return false;
        }
        if !matches!(ev, Event::KeyDown(_)) {
            return false;
        }
        if self.castdeath {
            return true;
        }
        let mi = &info.mobjinfo[CAST[self.castnum].0];
        self.castdeath = true;
        self.caststate = mi.deathstate;
        self.casttics = info.states[self.caststate as usize].tics;
        self.castframes = 0;
        self.castattacking = false;
        if mi.deathsound > 0 {
            host.start_sound(mi.deathsound);
        }
        true
    }

    /// Draws the picture of the finale.
    pub fn drawer(&self, screen: &mut [u8], wad: &Wad, info: &Info) {
        match self.stage {
            Stage::Cast => self.cast_drawer(screen, wad, info),
            Stage::Text => self.text_write(screen, wad),
            Stage::EndPicture => match self.episode {
                1 => draw(screen, 0, 0, patch(wad, if self.ultimate { "CREDIT" } else { "HELP2" })),
                2 => draw(screen, 0, 0, patch(wad, "VICTORY2")),
                3 => self.bunny_scroll(screen, wad),
                4 => draw(screen, 0, 0, patch(wad, "ENDPIC")),
                _ => {}
            },
        }
    }

    fn text_write(&self, screen: &mut [u8], wad: &Wad) {
        super::draw_flat_tiled(screen, wad, &self.flat);
        let mut cx = 10;
        let mut cy = 10;
        let mut count = (self.count - 10) / TEXTSPEED;
        if count < 0 {
            count = 0;
        }
        for c in self.text.bytes() {
            if count == 0 {
                break;
            }
            count -= 1;
            if c == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            match font::glyph(wad, c) {
                None => cx += 4,
                Some(d) => {
                    let w = Patch::new(d).width;
                    if cx + w > SCREENWIDTH as i32 {
                        break;
                    }
                    crate::video::draw_patch(screen, cx, cy, d);
                    cx += w;
                }
            }
        }
    }

    fn bunny_scroll(&self, screen: &mut [u8], wad: &Wad) {
        let p1 = Patch::new(patch(wad, "PFUB2"));
        let p2 = Patch::new(patch(wad, "PFUB1"));
        let scrolled = (320 - (self.count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (p, col) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
            draw_patch_col(screen, x, p, col);
        }
        if self.count < 1130 {
            return;
        }
        let stage = if self.count < 1180 { 0 } else { ((self.count - 1180) / 5).min(6) };
        draw(screen, (320 - 13 * 8) / 2, (200 - 8 * 8) / 2, patch(wad, &format!("END{}", stage)));
    }

    fn cast_drawer(&self, screen: &mut [u8], wad: &Wad, info: &Info) {
        let bg = info.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
        draw(screen, 0, 0, patch(wad, &bg));
        let name = info.text(CAST[self.castnum].1);
        font::draw_text(screen, wad, font::centered_x(wad, name), 180, name);
        let st = info.states[self.caststate as usize];
        if let Some((lump, flip)) = sprite_front_lump(wad, st.sprite, st.frame & 0x7fff) {
            crate::video::draw_patch_ex(screen, 160, 170, wad.lump(lump), flip, None);
        }
    }
}

/// One column of a graphic at screen column x from row 0, offsets ignored (bunny scroller).
fn draw_patch_col(screen: &mut [u8], x: i32, p: &Patch, col: i32) {
    if col < 0 || col >= p.width {
        return;
    }
    for (top, px) in p.posts(col) {
        for (i, &v) in px.iter().enumerate() {
            let y = top + i as i32;
            if (0..200).contains(&y) {
                screen[y as usize * SCREENWIDTH + x as usize] = v;
            }
        }
    }
}

/// The lump of the view for angle 0 (rotation 0, else rotation 1) of a sprite frame, and whether
/// it is the mirrored half of a lump name.
pub fn sprite_front_lump(wad: &Wad, sprite: i32, frame: i32) -> Option<(usize, bool)> {
    let start = wad.check_num("S_START")? + 1;
    let end = wad.check_num("S_END")?;
    let name = crate::data::SPRITE_NAMES.get(sprite as usize)?.as_bytes();
    let fc = b'A' + frame as u8;
    let mut rot1: Option<(usize, bool)> = None;
    for l in start..end {
        let n = &wad.lumps[l].name;
        if &n[0..4] != name {
            continue;
        }
        if n[4] == fc {
            if n[5] == b'0' {
                return Some((l, false));
            }
            if n[5] == b'1' && rot1.is_none() {
                rot1 = Some((l, false));
            }
        }
        if n[6] == fc {
            if n[7] == b'0' {
                return Some((l, true));
            }
            if n[7] == b'1' && rot1.is_none() {
                rot1 = Some((l, true));
            }
        }
    }
    rot1
}

// ---------------------------------------------------------------- test

pub fn uitest(t: &mut super::uitest::Ctx) {
    let game = t.game;
    let mut f = Finale::new();
    if !game.commercial() {
        f.start(&game, 1, 8, false, &t.info, &mut t.host);
        for _ in 0..400 {
            f.ticker([0; 4], &t.info, &mut t.host);
        }
        f.drawer(&mut t.video.screens[0], &t.wad, &t.info);
        t.save("fin_text_e1", 0);
        for _ in 0..3000 {
            f.ticker([0; 4], &t.info, &mut t.host);
            if f.stage == Stage::EndPicture {
                break;
            }
        }
        f.drawer(&mut t.video.screens[0], &t.wad, &t.info);
        t.save("fin_end_e1", 0);
        if game.mode != crate::info::GameMode::Shareware {
            f.start(&game, 3, 8, false, &t.info, &mut t.host);
            for _ in 0..3000 {
                f.ticker([0; 4], &t.info, &mut t.host);
                if f.stage == Stage::EndPicture {
                    break;
                }
            }
            for (n, k) in [(400, "fin_bunny_400"), (800, "fin_bunny_1200"), (25, "fin_bunny_1225")] {
                for _ in 0..n {
                    f.ticker([0; 4], &t.info, &mut t.host);
                }
                f.drawer(&mut t.video.screens[0], &t.wad, &t.info);
                t.save(k, 0);
            }
            // roguelike: text ends with a button
            f.start(&game, 2, 8, true, &t.info, &mut t.host);
            let mut r = FinaleResult::Continue;
            for i in 0..100 {
                r = f.ticker(if i == 60 { [1, 0, 0, 0] } else { [0; 4] }, &t.info, &mut t.host);
                if r != FinaleResult::Continue {
                    break;
                }
            }
            println!("roguelike e2 finale result {:?} at clock {}", r, f.count);
        }
    } else {
        f.start(&game, 1, 6, false, &t.info, &mut t.host);
        for _ in 0..600 {
            f.ticker([0; 4], &t.info, &mut t.host);
        }
        f.drawer(&mut t.video.screens[0], &t.wad, &t.info);
        t.save("fin_text_map06", 0);
        let r = f.ticker([1, 0, 0, 0], &t.info, &mut t.host);
        println!("map06 button result {:?}", r);
        f.start(&game, 1, 30, false, &t.info, &mut t.host);
        for _ in 0..60 {
            f.ticker([0; 4], &t.info, &mut t.host);
        }
        f.ticker([0, 0, 0, 2], &t.info, &mut t.host);
        // kill each character after a while; picture every second character while it walks
        let mut shot = 0;
        let mut last = usize::MAX;
        for i in 0..6000 {
            f.ticker([0; 4], &t.info, &mut t.host);
            if f.castnum != last {
                last = f.castnum;
                let mut big = false;
                let mi = &t.info.mobjinfo[CAST[f.castnum].0];
                for st in [mi.seestate, mi.missilestate, mi.meleestate, mi.deathstate] {
                    if st == 0 {
                        continue;
                    }
                    let sd = &t.info.states[st as usize];
                    if let Some((l, _)) = sprite_front_lump(&t.wad, sd.sprite, sd.frame & 0x7fff) {
                        let (w, h, lo, to) = super::patch_dims(t.wad.lump(l));
                        if 160 - lo < 0 || 160 - lo + w > 320 || 170 - to < 0 || 170 - to + h > 200 {
                            big = true;
                        }
                    }
                }
                if big {
                    println!("cast {} has a sprite outside the picture", CAST[f.castnum].1);
                }
            }
            if i % 120 == 60 && f.castnum % 2 == 0 && shot < 9 {
                f.drawer(&mut t.video.screens[0], &t.wad, &t.info);
                t.save(&format!("fin_cast_{}", shot), 0);
                shot += 1;
            }
            if i % 120 == 100 {
                f.responder(&Event::KeyDown(32), &t.info, &mut t.host);
            }
        }
        // every state of the cast fits?
        let mut f2 = Finale::new();
        f2.start(&game, 1, 30, true, &t.info, &mut t.host);
        let mut r = FinaleResult::Continue;
        for i in 0..100 {
            r = f2.ticker(if i == 70 { [1, 0, 0, 0] } else { [0; 4] }, &t.info, &mut t.host);
            if r != FinaleResult::Continue {
                break;
            }
        }
        println!("roguelike map30 result {:?}", r);
    }
}
