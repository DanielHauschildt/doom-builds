//! Chapter 10 §6 — finale.
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::input::{EvType, Event};
use crate::ui::patch_width;
use crate::video::{SCREENHEIGHT, SCREENWIDTH};

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;

/// The cast of Doom II (§6.3): text key and object type.
const CASTORDER: [(&str, usize); 17] = [
    ("cast zombieman", MT_ZOMBIEMAN), ("cast shotgun guy", MT_SHOTGUNGUY), ("cast chaingunner", MT_CHAINGUNNER),
    ("cast imp", MT_IMP), ("cast demon", MT_DEMON), ("cast lost soul", MT_LOSTSOUL), ("cast cacodemon", MT_CACODEMON),
    ("cast hell knight", MT_HELLKNIGHT), ("cast baron", MT_BARON), ("cast arachnotron", MT_ARACHNOTRON),
    ("cast pain elemental", MT_PAINELEMENTAL), ("cast revenant", MT_REVENANT), ("cast mancubus", MT_MANCUBUS),
    ("cast arch-vile", MT_ARCHVILE), ("cast spider mastermind", MT_SPIDERMASTERMIND), ("cast cyberdemon", MT_CYBERDEMON),
    ("cast player", MT_PLAYER),
];

#[derive(Default)]
pub struct State {
    /// 0 text, 1 end picture, 2 cast.
    pub stage: i32,
    /// Finale clock.
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub castnum: usize,
    pub casttics: i32,
    pub caststate: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: bool,
    pub castattacking: bool,
    /// Last `end`n shown in episode 3.
    pub laststage: i32,
}

fn cast_sound(st: i32) -> usize {
    match st {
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
    }
}

impl Game {
    fn bg_name(&self, patch_key: &str, default: &str) -> String {
        match self.texts.map.get(patch_key) {
            Some(s) if !s.is_empty() => s.clone(),
            _ => default.to_string(),
        }
    }

    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        self.st_level_end();
        let (key, flat, bgkey): (String, &str, &str) = if self.gamemode == GameMode::Commercial {
            self.start_music_by_name("read_m", true);
            let pre = match self.gamemission {
                GameMission::Plutonia => "finale Plutonia ",
                GameMission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let (m, f, b) = match self.gamemap {
                6 => ("MAP06", "SLIME16", "BGFLAT06"),
                11 => ("MAP11", "RROCK14", "BGFLAT11"),
                20 => ("MAP20", "RROCK07", "BGFLAT20"),
                30 => ("MAP30", "RROCK17", "BGFLAT30"),
                15 => ("MAP15", "RROCK13", "BGFLAT15"),
                31 => ("MAP31", "RROCK19", "BGFLAT31"),
                _ => ("", "", ""),
            };
            (if m.is_empty() { String::new() } else { format!("{}{}", pre, m) }, f, b)
        } else {
            self.start_music_by_name("victor", true);
            match self.gameepisode {
                1 => ("finale E1".into(), "FLOOR4_8", "BGFLATE1"),
                2 => ("finale E2".into(), "SFLR6_1", "BGFLATE2"),
                3 => ("finale E3".into(), "MFLR8_4", "BGFLATE3"),
                4 => ("finale E4".into(), "MFLR8_3", "BGFLATE4"),
                _ => (String::new(), "", ""),
            }
        };
        let text = if key.is_empty() { String::new() } else { self.text(&key) };
        let flat = if bgkey.is_empty() { flat.to_string() } else { self.bg_name(bgkey, flat) };
        let f = &mut self.ui.finale;
        f.text = text;
        f.flat = flat;
        f.stage = 0;
        f.count = 0;
    }

    fn f_start_cast(&mut self) {
        self.ui.wipegamestate = None;
        let t = CASTORDER[0].1;
        let see = self.mobjinfo[t].seestate;
        let f = &mut self.ui.finale;
        f.castnum = 0;
        f.caststate = see;
        f.casttics = self.states[see as usize].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.start_music_by_name("evil", true);
    }

    pub fn f_ticker(&mut self) {
        if self.gamemode == GameMode::Commercial && self.ui.finale.count > 50 {
            if (0..MAXPLAYERS).any(|i| self.players[i].cmd.buttons != 0) {
                if self.gamemap == 30 { self.f_start_cast(); } else { self.gameaction = GameAction::WorldDone; }
            }
        }
        self.ui.finale.count += 1;
        if self.ui.finale.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.gamemode == GameMode::Commercial { return; }
        let f = &self.ui.finale;
        if f.stage == 0 && f.count > f.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            self.ui.finale.count = 0;
            self.ui.finale.stage = 1;
            self.ui.wipegamestate = None;
            if self.gameepisode == 3 { self.start_music_by_name("bunny", false); }
        }
    }

    fn f_cast_ticker(&mut self) {
        self.ui.finale.casttics -= 1;
        if self.ui.finale.casttics > 0 { return; }
        let cur = self.states[self.ui.finale.caststate as usize];
        let mut stopattack = false;
        if cur.tics == -1 || cur.next == S_NULL {
            let f = &mut self.ui.finale;
            f.castnum += 1;
            f.castdeath = false;
            if f.castnum >= CASTORDER.len() { f.castnum = 0; }
            let info = self.mobjinfo[CASTORDER[self.ui.finale.castnum].1];
            if info.seesound != 0 { self.start_sound(SoundOrigin::None, info.seesound); }
            self.ui.finale.caststate = info.seestate;
            self.ui.finale.castframes = 0;
        } else if self.ui.finale.caststate == S_PLAY_ATK1 {
            stopattack = true;
        } else {
            let st = cur.next;
            self.ui.finale.caststate = st;
            self.ui.finale.castframes += 1;
            let sfx = cast_sound(st);
            if sfx != 0 { self.start_sound(SoundOrigin::None, sfx); }
        }
        let info = self.mobjinfo[CASTORDER[self.ui.finale.castnum].1];
        let f = &mut self.ui.finale;
        if !stopattack {
            if f.castframes == 12 {
                f.castattacking = true;
                f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                f.castonmelee = !f.castonmelee;
                if f.caststate == S_NULL {
                    f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                }
            }
        }
        if stopattack || (f.castattacking && (f.castframes == 24 || f.caststate == info.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.states[f.caststate as usize].tics;
        if f.casttics == -1 { f.casttics = 15; }
    }

    pub fn f_responder(&mut self, ev: &Event) -> bool {
        if self.ui.finale.stage != 2 { return false; }
        if ev.ty != EvType::KeyDown { return false; }
        if self.ui.finale.castdeath { return true; }
        let info = self.mobjinfo[CASTORDER[self.ui.finale.castnum].1];
        let f = &mut self.ui.finale;
        f.castdeath = true;
        f.caststate = info.deathstate;
        f.casttics = self.states[info.deathstate as usize].tics;
        f.castframes = 0;
        f.castattacking = false;
        if info.deathsound != 0 { self.start_sound(SoundOrigin::None, info.deathsound); }
        true
    }

    // ---------------- drawing ----------------

    fn f_text_write(&mut self) {
        let flat = self.wad.lump_name(&self.ui.finale.flat);
        let scr = &mut self.video.screen;
        for y in 0..SCREENHEIGHT {
            for x in 0..SCREENWIDTH {
                scr[y * SCREENWIDTH + x] = flat.get(((y & 63) << 6) + (x & 63)).copied().unwrap_or(0);
            }
        }
        let mut cx = 10;
        let mut cy = 10;
        let text = self.ui.finale.text.clone();
        let mut count = (self.ui.finale.count - 10) / TEXTSPEED;
        if count < 0 { count = 0; }
        for c in text.bytes() {
            if count == 0 { break; }
            count -= 1;
            if c == b'\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let Some(l) = self.font_lump(c) else { cx += 4; continue; };
            let w = patch_width(&self.wad.lump(l));
            if cx + w > SCREENWIDTH as i32 { break; }
            self.draw_patch_lump(cx, cy, l, false);
            cx += w;
        }
    }

    /// Draws column `col` of a picture at screen column x, from row 0, offsets ignored.
    fn f_draw_patch_col(&mut self, x: usize, p: &[u8], col: i32) {
        let o = 8 + col as usize * 4;
        if o + 4 > p.len() { return; }
        let mut q = u32::from_le_bytes([p[o], p[o + 1], p[o + 2], p[o + 3]]) as usize;
        while q < p.len() && p[q] != 0xff {
            let top = p[q] as usize;
            let len = p[q + 1] as usize;
            for i in 0..len {
                let y = top + i;
                if y < SCREENHEIGHT { self.video.screen[y * SCREENWIDTH + x] = p.get(q + 3 + i).copied().unwrap_or(0); }
            }
            q += len + 4;
        }
    }

    fn f_bunny_scroll(&mut self) {
        let p1 = self.wad.lump_name("PFUB2");
        let p2 = self.wad.lump_name("PFUB1");
        let count = self.ui.finale.count;
        let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
        for x in 0..SCREENWIDTH as i32 {
            if x + scrolled < 320 { self.f_draw_patch_col(x as usize, &p1, x + scrolled); }
            else { self.f_draw_patch_col(x as usize, &p2, x + scrolled - 320); }
        }
        if count < 1130 { return; }
        let (px, py) = ((320 - 13 * 8) / 2, (200 - 8 * 8) / 2);
        if count < 1180 {
            self.draw_patch_name(px, py, "END0");
            self.ui.finale.laststage = 0;
            return;
        }
        let stage = ((count - 1180) / 5).min(6);
        if stage > self.ui.finale.laststage {
            self.start_sound(SoundOrigin::None, SFX_PISTOL);
            self.ui.finale.laststage = stage;
        }
        self.draw_patch_name(px, py, &format!("END{}", stage));
    }

    /// Lump of the sprite picture for angle 0 (or all directions); returns (lump, mirrored).
    fn f_sprite_lump(&self, sprite: i32, frame: i32) -> Option<(usize, bool)> {
        let name = SPRNAMES.get(sprite as usize)?.as_bytes();
        let fch = b'A' + (frame & 0x7fff) as u8;
        let td = &self.td;
        for l in td.firstspritelump..=td.lastspritelump.min(self.wad.lumps.len() - 1) {
            let n = &self.wad.lumps[l].name;
            if &n[0..4] != name { continue; }
            if n[4] == fch && (n[5] == b'0' || n[5] == b'1') { return Some((l, false)); }
            if n[6] == fch && (n[7] == b'0' || n[7] == b'1') { return Some((l, true)); }
        }
        None
    }

    fn f_cast_drawer(&mut self) {
        let bg = self.bg_name("BGCASTCALL", "BOSSBACK");
        self.draw_patch_name(0, 0, &bg);
        let name = self.text(CASTORDER[self.ui.finale.castnum].0);
        let width = self.text_width(&name);
        let mut cx = 160 - width / 2;
        for c in name.bytes() {
            match self.font_lump(c) {
                Some(l) => {
                    let w = patch_width(&self.wad.lump(l));
                    self.draw_patch_lump(cx, 180, l, false);
                    cx += w;
                }
                None => cx += 4,
            }
        }
        let st = self.states[self.ui.finale.caststate as usize];
        match self.f_sprite_lump(st.sprite, st.frame) {
            Some((l, flip)) => self.draw_patch_lump(160, 170, l, flip),
            None => crate::wad::fatal(&format!("R_InstallSprites: no frame for sprite {}", st.sprite)),
        }
    }

    pub fn f_drawer(&mut self) {
        match self.ui.finale.stage {
            2 => self.f_cast_drawer(),
            0 => self.f_text_write(),
            _ => match self.gameepisode {
                1 => {
                    let n = if self.gameversion >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" };
                    self.draw_patch_name(0, 0, n);
                }
                2 => self.draw_patch_name(0, 0, "VICTORY2"),
                3 => self.f_bunny_scroll(),
                4 => self.draw_patch_name(0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }
}
