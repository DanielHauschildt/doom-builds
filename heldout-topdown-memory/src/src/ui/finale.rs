//! The end of an episode (f_finale): the text on a flat, the art screens, the bunny scroll of
//! episode 3 and the cast of characters of DOOM II.

use super::Event;
use crate::game::*;
use crate::render::screen::{Gfx, Screen};
use crate::wad::Patch;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;
const HU_FONTSTART: u8 = b'!';
const HU_FONTSIZE: i32 = (b'_' - b'!' + 1) as i32;

/// A character of the small font STCFNxxx, or None for a space.
pub fn font_char(gfx: &Gfx, c: u8) -> Option<Rc<Patch>> {
    let c = c.to_ascii_uppercase();
    let i = c as i32 - HU_FONTSTART as i32;
    if i < 0 || i >= HU_FONTSIZE {
        return None;
    }
    gfx.patch(&format!("STCFN{:03}", c))
}

const CAST: [(&str, usize); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED),
    ("CC_SHOTGUN", MT_SHOTGUY),
    ("CC_HEAVY", MT_CHAINGUY),
    ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT),
    ("CC_LOST", MT_SKULL),
    ("CC_CACO", MT_HEAD),
    ("CC_HELL", MT_KNIGHT),
    ("CC_BARON", MT_BRUISER),
    ("CC_ARACH", MT_BABY),
    ("CC_PAIN", MT_PAIN),
    ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO),
    ("CC_ARCH", MT_VILE),
    ("CC_SPIDER", MT_SPIDER),
    ("CC_CYBER", MT_CYBORG),
    ("CC_HERO", MT_PLAYER),
];

pub struct Finale {
    /// 0 text, 1 art screen, 2 cast
    pub finalestage: i32,
    pub finalecount: i32,
    text: String,
    flat: String,
    castnum: usize,
    casttics: i32,
    caststate: usize,
    castdeath: bool,
    castframes: i32,
    castonmelee: i32,
    castattacking: bool,
    laststage: i32,
    /// set when the original forces a melt (wipegamestate = -1); the caller clears it
    pub wipe_request: bool,
    sprite_cache: RefCell<HashMap<(usize, i32), Option<(String, bool)>>>,
}

impl Default for Finale {
    fn default() -> Self {
        Self::new()
    }
}

impl Finale {
    pub fn new() -> Finale {
        Finale {
            finalestage: 0,
            finalecount: 0,
            text: String::new(),
            flat: String::new(),
            castnum: 0,
            casttics: 0,
            caststate: 0,
            castdeath: false,
            castframes: 0,
            castonmelee: 0,
            castattacking: false,
            laststage: 0,
            wipe_request: false,
            sprite_cache: RefCell::new(HashMap::new()),
        }
    }

    /// F_StartFinale. (The caller closes the automap.)
    pub fn start(&mut self, game: &mut Game) {
        game.gameaction = GameAction::Nothing;
        game.gamestate = GameState::Finale;
        game.viewactive = false;
        let (flat, text) = if game.gamemode == GameMode::Commercial {
            match game.gamemap {
                6 => ("BGFLAT06", "C1TEXT"),
                11 => ("BGFLAT11", "C2TEXT"),
                20 => ("BGFLAT20", "C3TEXT"),
                30 => ("BGFLAT30", "C4TEXT"),
                15 => ("BGFLAT15", "C5TEXT"),
                31 => ("BGFLAT31", "C6TEXT"),
                _ => ("BGFLAT06", "C1TEXT"),
            }
        } else {
            match game.gameepisode {
                1 => ("BGFLATE1", "E1TEXT"),
                2 => ("BGFLATE2", "E2TEXT"),
                3 => ("BGFLATE3", "E3TEXT"),
                4 => ("BGFLATE4", "E4TEXT"),
                _ => ("BGFLATE1", "E1TEXT"),
            }
        };
        self.flat = game.info.s(flat).to_string();
        self.text = game.info.s(text).to_string();
        self.finalestage = 0;
        self.finalecount = 0;
        self.laststage = 0;
    }

    fn start_cast(&mut self, game: &mut Game) {
        self.wipe_request = true;
        self.castnum = 0;
        self.caststate = game.info.mobjinfo[CAST[0].1].seestate;
        self.casttics = game.info.states[self.caststate].tics;
        self.castdeath = false;
        self.finalestage = 2;
        self.castframes = 0;
        self.castonmelee = 0;
        self.castattacking = false;
    }

    /// F_Ticker
    pub fn ticker(&mut self, game: &mut Game) {
        if game.gamemode == GameMode::Commercial && self.finalecount > 50 {
            let pressed = (0..MAXPLAYERS).any(|i| game.players[i].cmd.buttons != 0);
            if pressed {
                if game.gamemap == 30 {
                    self.start_cast(game);
                } else {
                    game.gameaction = GameAction::WorldDone; // F_Ticker sets the action itself, not G_WorldDone
                }
            }
        }
        self.finalecount += 1;
        if self.finalestage == 2 {
            self.cast_ticker(game);
            return;
        }
        if game.gamemode == GameMode::Commercial {
            return;
        }
        if self.finalestage == 0 && self.finalecount > self.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            self.finalecount = 0;
            self.finalestage = 1;
            self.wipe_request = true;
        }
        // the sounds of "THE END" in the bunny scroll
        if self.finalestage == 1 && game.gameepisode == 3 && self.finalecount >= 1180 {
            let stage = ((self.finalecount - 1180) / 5).min(6);
            if stage > self.laststage {
                game.start_sound(SoundOrigin::None, SFX_PISTOL);
                self.laststage = stage;
            }
        }
    }

    fn cast_ticker(&mut self, game: &mut Game) {
        self.casttics -= 1;
        if self.casttics > 0 {
            return;
        }
        let kind = CAST[self.castnum].1;
        let st = game.info.states[self.caststate];
        let mut stop_attack = false;
        if st.tics == -1 || st.nextstate == S_NULL {
            self.castnum += 1;
            self.castdeath = false;
            if self.castnum >= CAST.len() {
                self.castnum = 0;
            }
            let info = game.info.mobjinfo[CAST[self.castnum].1];
            if info.seesound != 0 {
                game.start_sound(SoundOrigin::None, info.seesound);
            }
            self.caststate = info.seestate;
            self.castframes = 0;
        } else {
            if self.caststate == S_PLAY_ATK1 {
                stop_attack = true;
            } else {
                let next = st.nextstate;
                self.caststate = next;
                self.castframes += 1;
                let sfx = match next {
                    S_PLAY_ATK1 => SFX_DSHTGN,
                    S_POSS_ATK2 => SFX_PISTOL,
                    S_SPOS_ATK2 => SFX_SHOTGN,
                    S_VILE_ATK2 => SFX_VILATK,
                    S_SKEL_FIST2 => SFX_SKESWG,
                    S_SKEL_FIST4 => SFX_SKEPCH,
                    S_SKEL_MISS2 => SFX_SKEATK,
                    S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 => SFX_FIRSHT,
                    S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 => SFX_SHOTGN,
                    S_TROO_ATK3 => SFX_CLAW,
                    S_SARG_ATK2 => SFX_SGTATK,
                    S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => SFX_FIRSHT,
                    S_SKULL_ATK2 => SFX_SKLATK,
                    S_SPID_ATK2 | S_SPID_ATK3 => SFX_SHOTGN,
                    S_BSPI_ATK2 => SFX_PLASMA,
                    S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => SFX_RLAUNC,
                    S_PAIN_ATK3 => SFX_SKLATK,
                    _ => 0,
                };
                if sfx != 0 {
                    game.start_sound(SoundOrigin::None, sfx);
                }
            }
        }
        let info = game.info.mobjinfo[CAST[self.castnum].1];
        let _ = kind;
        if !stop_attack && self.castframes == 12 {
            self.castattacking = true;
            self.caststate = if self.castonmelee != 0 { info.meleestate } else { info.missilestate };
            self.castonmelee ^= 1;
            if self.caststate == S_NULL {
                self.caststate = if self.castonmelee != 0 { info.meleestate } else { info.missilestate };
            }
        }
        if stop_attack || (self.castattacking && (self.castframes == 24 || self.caststate == info.seestate)) {
            self.castattacking = false;
            self.castframes = 0;
            self.caststate = info.seestate;
        }
        self.casttics = game.info.states[self.caststate].tics;
        if self.casttics == -1 {
            self.casttics = 15;
        }
    }

    /// F_Responder
    pub fn responder(&mut self, game: &mut Game, ev: &Event) -> bool {
        if self.finalestage != 2 {
            return false;
        }
        if !matches!(ev, Event::KeyDown(_)) {
            return false;
        }
        if self.castdeath {
            return true;
        }
        self.castdeath = true;
        let info = game.info.mobjinfo[CAST[self.castnum].1];
        self.caststate = info.deathstate;
        self.casttics = game.info.states[self.caststate].tics;
        self.castframes = 0;
        self.castattacking = false;
        if info.deathsound != 0 {
            game.start_sound(SoundOrigin::None, info.deathsound);
        }
        true
    }

    // ---- drawing ----

    fn text_write(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let fnum = game.texnames.flat_num(&self.flat);
        if fnum >= 0 {
            if let Some(f) = gfx.flats.get(fnum as usize) {
                scr.tile_flat_lo(0, 0, 320, 200, f);
            }
        } else {
            scr.fill_rect_lo(0, 0, 320, 200, 0);
        }
        let mut cx = 10;
        let mut cy = 10;
        let mut count = (self.finalecount - 10) / TEXTSPEED;
        if count < 0 {
            count = 0;
        }
        for &c in self.text.as_bytes() {
            if count == 0 {
                break;
            }
            count -= 1;
            if c == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            match font_char(gfx, c) {
                None => cx += 4,
                Some(p) => {
                    if cx + p.width > 320 {
                        break;
                    }
                    scr.draw_patch_lo(cx, cy, &p);
                    cx += p.width;
                }
            }
        }
    }

    fn draw_full(gfx: &Gfx, scr: &mut Screen, name: &str) {
        scr.fill_rect_lo(0, 0, 320, 200, 0);
        if let Some(p) = gfx.patch(name) {
            scr.draw_patch_lo(0, 0, &p);
        }
    }

    /// F_DrawPatchCol: column `col` of a picture at screen column x, from the top.
    fn draw_patch_col(scr: &mut Screen, x: i32, p: &Patch, col: i32) {
        if col < 0 || col >= p.width {
            return;
        }
        for (top, px) in &p.columns[col as usize] {
            for (i, &c) in px.iter().enumerate() {
                scr.put_lo(x, top + i as i32, c);
            }
        }
    }

    fn bunny_scroll(&self, gfx: &Gfx, scr: &mut Screen) {
        let p1 = gfx.patch("PFUB2").unwrap_or_default();
        let p2 = gfx.patch("PFUB1").unwrap_or_default();
        scr.fill_rect_lo(0, 0, 320, 200, 0);
        let scrolled = (320 - (self.finalecount - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            if x + scrolled < 320 {
                Self::draw_patch_col(scr, x, &p1, x + scrolled);
            } else {
                Self::draw_patch_col(scr, x, &p2, x + scrolled - 320);
            }
        }
        if self.finalecount < 1130 {
            return;
        }
        let name = if self.finalecount < 1180 {
            "END0".to_string()
        } else {
            format!("END{}", ((self.finalecount - 1180) / 5).min(6))
        };
        if let Some(p) = gfx.patch(&name) {
            scr.draw_patch_lo((320 - 13 * 8) / 2, (200 - 8 * 8) / 2, &p);
        }
    }

    /// The picture of a sprite frame seen from the front: (lump name, mirrored).
    fn sprite_front(&self, game: &Game, sprite: usize, frame: i32) -> Option<(String, bool)> {
        if let Some(r) = self.sprite_cache.borrow().get(&(sprite, frame)) {
            return r.clone();
        }
        let name = game.info.sprnames.get(sprite)?.clone();
        let fc = (b'A' + frame as u8) as char;
        let mut found = None;
        for i in game.wad.range("S_START", "S_END") {
            let ln = &game.wad.lumps[i].name;
            if ln.len() < 6 || ln[..4] != name[..] {
                continue;
            }
            let b = ln.as_bytes();
            if b[4] as char == fc && (b[5] == b'0' || b[5] == b'1') {
                found = Some((ln.clone(), false));
            } else if b.len() >= 8 && b[6] as char == fc && (b[7] == b'0' || b[7] == b'1') && found.is_none() {
                found = Some((ln.clone(), true));
            }
        }
        self.sprite_cache.borrow_mut().insert((sprite, frame), found.clone());
        found
    }

    fn cast_drawer(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        let bg = game.info.s("BGCASTCALL");
        Self::draw_full(gfx, scr, if bg.is_empty() { "BOSSBACK" } else { bg });
        // the name
        let text = game.info.s(CAST[self.castnum].0).to_string();
        let mut width = 0;
        for &c in text.as_bytes() {
            width += font_char(gfx, c).map(|p| p.width).unwrap_or(4);
        }
        let mut cx = 160 - width / 2;
        for &c in text.as_bytes() {
            match font_char(gfx, c) {
                None => cx += 4,
                Some(p) => {
                    scr.draw_patch_lo(cx, 180, &p);
                    cx += p.width;
                }
            }
        }
        // the monster
        let st = game.info.states[self.caststate];
        if let Some((lump, flip)) = self.sprite_front(game, st.sprite, st.frame & FF_FRAMEMASK) {
            if let Some(p) = gfx.patch(&lump) {
                if flip {
                    let x0 = 160 - p.leftoffset;
                    let y0 = 170 - p.topoffset;
                    for (cx, col) in p.columns.iter().enumerate() {
                        let sx = x0 + (p.width - 1 - cx as i32);
                        for (top, px) in col {
                            for (i, &c) in px.iter().enumerate() {
                                scr.put_lo(sx, y0 + top + i as i32, c);
                            }
                        }
                    }
                } else {
                    scr.draw_patch_lo(160, 170, &p);
                }
            }
        }
    }

    /// F_Drawer
    pub fn drawer(&self, game: &Game, gfx: &Gfx, scr: &mut Screen) {
        if self.finalestage == 2 {
            self.cast_drawer(game, gfx, scr);
            return;
        }
        if self.finalestage == 0 {
            self.text_write(game, gfx, scr);
            return;
        }
        match game.gameepisode {
            1 => Self::draw_full(gfx, scr, if game.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" }),
            2 => Self::draw_full(gfx, scr, "VICTORY2"),
            3 => self.bunny_scroll(gfx, scr),
            4 => Self::draw_full(gfx, scr, "ENDPIC"),
            _ => Self::draw_full(gfx, scr, "CREDIT"),
        }
    }
}
