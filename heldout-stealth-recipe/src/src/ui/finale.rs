//! Finale: text screens, end pictures of Doom 1, the cast of Doom II (chapter 10 §6).
use crate::event::Event;
use crate::game::{Game, GameAction, GameState, GameVersion, MAXPLAYERS};
use crate::tables::*;
use crate::ui::gfx2::{self, draw, lump, lump_opt, sound, string_width, write_text};
use crate::video::{draw_patch, draw_patch_flipped, Video, SCREENWIDTH, SCREENHEIGHT};
use crate::wad::rd_i32;

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;

/// The cast in order (10 §6.3): type and text key.
static CAST: [(usize, &str); 17] = [
    (MT_ZOMBIEMAN, "cast zombieman"), (MT_SHOTGUN_GUY, "cast shotgun guy"), (MT_CHAINGUNNER, "cast chaingunner"),
    (MT_IMP, "cast imp"), (MT_DEMON, "cast demon"), (MT_LOST_SOUL, "cast lost soul"), (MT_CACODEMON, "cast cacodemon"),
    (MT_HELL_KNIGHT, "cast hell knight"), (MT_BARON, "cast baron"), (MT_ARACHNOTRON, "cast arachnotron"),
    (MT_PAIN_ELEMENTAL, "cast pain elemental"), (MT_REVENANT, "cast revenant"), (MT_MANCUBUS, "cast mancubus"),
    (MT_ARCH_VILE, "cast arch-vile"), (MT_SPIDER_MASTERMIND, "cast spider mastermind"), (MT_CYBERDEMON, "cast cyberdemon"),
    (MT_PLAYER, "cast player"),
];
const S_PLAY_ATK1: i32 = 154;

pub struct Finale {
    /// 0 text, 1 end picture (Doom 1), 2 cast
    stage: i32,
    /// finale clock
    count: i32,
    text: String,
    flat: String,
    episode: i32,
    commercial: bool,
    wipe: bool,
    // cast
    castnum: usize,
    caststate: i32,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: bool,
    castattacking: bool,
    // bunny
    laststage: i32,
}

impl Default for Finale { fn default() -> Self { Self::new() } }

impl Finale {
    pub fn new() -> Finale {
        Finale { stage: 0, count: 0, text: String::new(), flat: String::new(), episode: 1, commercial: false, wipe: false, castnum: 0,
            caststate: 0, casttics: 0, castdeath: false, castframes: 0, castonmelee: false, castattacking: false, laststage: 0 }
    }

    /// The finale begins (10 §6.1): call when game.ui_events has StartFinale (or when the game enters GameState::Finale).
    /// The engine must also close the automap.
    pub fn start(&mut self, game: &mut Game) {
        game.gameaction = GameAction::Nothing;
        game.gamestate = GameState::Finale;
        game.viewactive = false;
        self.commercial = game.commercial();
        self.episode = game.gameepisode;
        let (textkey, flat, patch) = if self.commercial {
            game.sound.change_music(gfx2::music_num("read_m"), true);
            match game.gamemap {
                6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
                11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
                20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
                30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
                15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
                31 => ("finale MAP31", "RROCK19", "BGFLAT31"),
                _ => ("", "", ""),
            }
        } else {
            game.sound.change_music(gfx2::music_num("victor"), true);
            match game.gameepisode {
                1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4", "MFLR8_3", "BGFLATE4"),
                _ => ("", "", ""),
            }
        };
        self.text = if textkey.is_empty() { String::new() } else { game.info.text(textkey).to_string() };
        self.flat = game.info.bg_overrides.get(patch).cloned().unwrap_or_else(|| flat.to_string());
        self.stage = 0;
        self.count = 0;
    }

    /// True once after the finale asked for a screen melt (end picture replaces the text, the cast begins).
    pub fn take_wipe(&mut self) -> bool { std::mem::replace(&mut self.wipe, false) }

    fn start_cast(&mut self, game: &mut Game) {
        self.wipe = true;
        self.castnum = 0;
        self.caststate = game.info.mobjinfo[CAST[0].0].seestate;
        self.casttics = game.info.states[self.caststate as usize].tics;
        self.castdeath = false;
        self.stage = 2;
        self.castframes = 0;
        self.castonmelee = false;
        self.castattacking = false;
        game.sound.change_music(gfx2::music_num("evil"), true);
    }

    /// One tic (10 §6.1).
    pub fn ticker(&mut self, game: &mut Game) {
        if self.commercial && self.count > 50 {
            if (0..MAXPLAYERS).any(|i| game.players[i].cmd.buttons != 0) {
                if game.gamemap == 30 { self.start_cast(game); } else { game.gameaction = GameAction::WorldDone; }
            }
        }
        self.count += 1;
        if self.stage == 2 { self.cast_ticker(game); return; }
        if self.commercial { return; }
        if self.stage == 0 && self.count > self.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            self.count = 0;
            self.stage = 1;
            self.wipe = true;
            if self.episode == 3 { game.sound.change_music(gfx2::music_num("bunny"), false); }
        }
    }

    fn cast_ticker(&mut self, game: &mut Game) {
        self.casttics -= 1;
        if self.casttics > 0 { return; }
        let st = game.info.states[self.caststate as usize].clone();
        let mut stop_attack = false;
        if st.tics == -1 || st.next == 0 {
            // next character
            self.castnum = (self.castnum + 1) % CAST.len();
            self.castdeath = false;
            let info = &game.info.mobjinfo[CAST[self.castnum].0];
            let (see, seesound) = (info.seestate, info.seesound);
            if seesound != 0 { sound(game, seesound); }
            self.caststate = see;
            self.castframes = 0;
        } else if self.caststate == S_PLAY_ATK1 {
            stop_attack = true;
        } else {
            let next = st.next;
            self.caststate = next;
            self.castframes += 1;
            let sfx = match next {
                154 => SFX_DSHTGN,
                185 => SFX_PISTOL,
                218 => SFX_SHOTGN,
                256 => SFX_VILATK,
                336 => SFX_SKESWG,
                338 => SFX_SKEPCH,
                340 => SFX_SKEATK,
                377 | 380 | 383 => SFX_FIRSHT,
                417 | 418 | 419 => SFX_SHOTGN,
                454 => SFX_CLAW,
                486 => SFX_SGTATK,
                505 | 538 | 567 => SFX_FIRSHT,
                590 => SFX_SKLATK,
                616 | 617 => SFX_SHOTGN,
                648 => SFX_PLASMA,
                685 | 687 | 689 => SFX_RLAUNC,
                710 => SFX_SKLATK,
                _ => 0,
            };
            if sfx != 0 { sound(game, sfx); }
        }
        let info = &game.info.mobjinfo[CAST[self.castnum].0];
        if !stop_attack && self.castframes == 12 {
            self.castattacking = true;
            self.caststate = if self.castonmelee { info.meleestate } else { info.missilestate };
            self.castonmelee = !self.castonmelee;
            if self.caststate == 0 {
                self.caststate = if self.castonmelee { info.meleestate } else { info.missilestate };
            }
        }
        if stop_attack || (self.castattacking && (self.castframes == 24 || self.caststate == info.seestate)) {
            self.castattacking = false;
            self.castframes = 0;
            self.caststate = info.seestate;
        }
        self.casttics = game.info.states[self.caststate as usize].tics;
        if self.casttics == -1 { self.casttics = 15; }
    }

    /// Input reports in the finale (01 §2.2 step 5): during the cast a key going down is used up and kills the character.
    pub fn responder(&mut self, game: &mut Game, ev: &Event) -> bool {
        if self.stage != 2 { return false; }
        if !matches!(ev, Event::KeyDown(_)) { return false; }
        if self.castdeath { return true; }
        self.castdeath = true;
        let info = &game.info.mobjinfo[CAST[self.castnum].0];
        let (death, deathsound) = (info.deathstate, info.deathsound);
        self.caststate = death;
        self.casttics = game.info.states[death as usize].tics;
        self.castframes = 0;
        self.castattacking = false;
        if deathsound != 0 { sound(game, deathsound); }
        true
    }

    /// Draw the finale picture into screen 0. Takes &mut Game because the bunny scroll plays `pistol` while drawing (10 §6.2).
    pub fn drawer(&mut self, game: &mut Game, video: &mut Video) {
        let wad = game.wad.clone();
        let wad = &*wad;
        let scr = &mut video.screens[0][..];
        match self.stage {
            2 => {
                let bg = game.info.bg_overrides.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
                draw(scr, wad, 0, 0, &bg);
                let name = game.info.text(CAST[self.castnum].1);
                write_text(scr, wad, 160 - string_width(wad, name) / 2, 180, name, 0, None);
                let st = &game.info.states[self.caststate as usize];
                if let Some((l, flip)) = gfx2::sprite_lump(game, st.sprite, st.frame) {
                    let p = wad.data(l);
                    if flip { draw_patch_flipped(scr, 160, 170, p); } else { draw_patch(scr, 160, 170, p); }
                }
            }
            0 => {
                // tiled flat
                if let Some(f) = lump_opt(wad, &self.flat) {
                    if f.len() >= 4096 {
                        for y in 0..SCREENHEIGHT {
                            for x in 0..SCREENWIDTH { scr[y * SCREENWIDTH + x] = f[((y & 63) << 6) + (x & 63)]; }
                        }
                    }
                }
                let count = ((self.count - 10) / TEXTSPEED).max(0) as usize;
                write_text(scr, wad, 10, 10, &self.text, 11, Some(count));
            }
            _ => {
                let ultimate = game.version == GameVersion::Ultimate;
                match self.episode {
                    1 => draw(scr, wad, 0, 0, if ultimate { "CREDIT" } else { "HELP2" }),
                    2 => draw(scr, wad, 0, 0, "VICTORY2"),
                    3 => self.bunny_scroll(game, video),
                    4 => draw(scr, wad, 0, 0, "ENDPIC"),
                    _ => {}
                }
            }
        }
    }

    fn bunny_scroll(&mut self, game: &mut Game, video: &mut Video) {
        let wad = game.wad.clone();
        let wad = &*wad;
        let scr = &mut video.screens[0][..];
        let p1 = lump(wad, "PFUB2");
        let p2 = lump(wad, "PFUB1");
        let scrolled = (320 - (self.count - 230) / 2).clamp(0, 320);
        for x in 0..SCREENWIDTH as i32 {
            if x + scrolled < 320 { draw_patch_col(scr, x, p1, x + scrolled); } else { draw_patch_col(scr, x, p2, x + scrolled - 320); }
        }
        if self.count < 1130 { return; }
        if self.count < 1180 {
            draw(scr, wad, 108, 68, "END0");
            self.laststage = 0;
            return;
        }
        let stage = ((self.count - 1180) / 5).min(6);
        if stage > self.laststage {
            sound(game, SFX_PISTOL);
            self.laststage = stage;
        }
        draw(scr, wad, 108, 68, &format!("END{}", stage));
    }
}

/// One column `col` of a picture at screen column x, from row 0, ignoring its offsets.
fn draw_patch_col(scr: &mut [u8], x: i32, patch: &[u8], col: i32) {
    let w = gfx2::width(patch);
    if col < 0 || col >= w || x < 0 || x >= SCREENWIDTH as i32 { return; }
    let mut p = rd_i32(patch, 8 + col as usize * 4) as usize;
    while p < patch.len() && patch[p] != 0xff {
        let top = patch[p] as usize;
        let len = patch[p + 1] as usize;
        for i in 0..len {
            let y = top + i;
            if y >= SCREENHEIGHT { break; }
            if let Some(&c) = patch.get(p + 3 + i) { scr[y * SCREENWIDTH + x as usize] = c; }
        }
        p += len + 4;
    }
}
