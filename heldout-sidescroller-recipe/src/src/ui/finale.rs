//! Finale: text, end pictures and the cast (chapter 10 §6).
use super::draw::*;
use super::Event;
use crate::data::sound_num;
use crate::game::*;
use crate::render::{Frame, SW};

#[derive(Clone, Default, Debug)]
pub struct FinState {
    /// 0 text, 1 end picture, 2 cast
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub laststage: i32,
    pub castnum: usize,
    pub caststate: usize,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: i32,
    pub castattacking: bool,
}

/// Types of the cast in order, with the key of the name text.
const CAST: [(usize, &str); 17] = [
    (1, "cast zombieman"), (2, "cast shotgun guy"), (10, "cast chaingunner"), (11, "cast imp"), (12, "cast demon"),
    (18, "cast lost soul"), (14, "cast cacodemon"), (17, "cast hell knight"), (15, "cast baron"), (20, "cast arachnotron"),
    (22, "cast pain elemental"), (5, "cast revenant"), (8, "cast mancubus"), (3, "cast arch-vile"), (19, "cast spider mastermind"),
    (21, "cast cyberdemon"), (0, "cast player"),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.automap_close_finale();
        let (tkey, flat, bg) = if self.mode == Mode::Commercial {
            self.change_music(Game::music_num("read_m"), true);
            match (self.gamemap, self.secretexit) {
                (6, _) => ("MAP06", "SLIME16", "BGFLAT06"),
                (11, _) => ("MAP11", "RROCK14", "BGFLAT11"),
                (20, _) => ("MAP20", "RROCK07", "BGFLAT20"),
                (30, _) => ("MAP30", "RROCK17", "BGFLAT30"),
                (15, true) => ("MAP15", "RROCK13", "BGFLAT15"),
                (31, true) => ("MAP31", "RROCK19", "BGFLAT31"),
                _ => ("MAP06", "SLIME16", "BGFLAT06"),
            }
        } else {
            self.change_music(Game::music_num("victor"), true);
            match self.gameepisode {
                1 => ("E1", "FLOOR4_8", "BGFLATE1"),
                2 => ("E2", "SFLR6_1", "BGFLATE2"),
                3 => ("E3", "MFLR8_4", "BGFLATE3"),
                4 => ("E4", "MFLR8_3", "BGFLATE4"),
                _ => ("E1", "FLOOR4_8", "BGFLATE1"),
            }
        };
        let fin = &mut self.ui.fin;
        fin.text = self.texts.get(&format!("finale {}", tkey)).cloned().unwrap_or_default();
        fin.flat = self.texts.get(&format!("bg {}", bg)).cloned().unwrap_or_else(|| flat.to_string());
        fin.stage = 0;
        fin.count = 0;
    }

    fn automap_close_finale(&mut self) { self.ui.automap.active = false; }

    pub fn f_ticker(&mut self) {
        if self.mode == Mode::Commercial && self.ui.fin.count > 50 {
            if (0..4).any(|i| self.players[i].cmd.buttons != 0) {
                if self.gamemap == 30 { self.start_cast(); } else { self.gameaction = GameAction::WorldDone; }
            }
        }
        self.ui.fin.count += 1;
        if self.ui.fin.stage == 2 { self.cast_ticker(); return; }
        if self.mode == Mode::Commercial { return; }
        let fin = &self.ui.fin;
        if fin.stage == 0 && fin.count > fin.text.len() as i32 * 3 + 250 {
            self.ui.fin.count = 0;
            self.ui.fin.stage = 1;
            self.ui.wipe_pending = true;
            if self.gameepisode == 3 { self.change_music(Game::music_num("bunny"), false); }
        }
    }

    fn start_cast(&mut self) {
        self.ui.wipe_pending = true;
        let fin = &mut self.ui.fin;
        fin.castnum = 0;
        fin.caststate = self.mobjinfo[CAST[0].0].seestate as usize;
        fin.casttics = self.states[fin.caststate].tics;
        fin.castdeath = false;
        fin.stage = 2;
        fin.castframes = 0;
        fin.castonmelee = 0;
        fin.castattacking = false;
        self.change_music(Game::music_num("evil"), true);
    }

    fn cast_ticker(&mut self) {
        self.ui.fin.casttics -= 1;
        if self.ui.fin.casttics > 0 { return; }
        let cur = self.ui.fin.caststate;
        let mut stop_attack = false;
        if self.states[cur].tics == -1 || self.states[cur].next == 0 {
            let fin = &mut self.ui.fin;
            fin.castnum = (fin.castnum + 1) % CAST.len();
            fin.castdeath = false;
            let info = &self.mobjinfo[CAST[self.ui.fin.castnum].0];
            let (ss, see) = (info.seesound, info.seestate);
            if ss != 0 { self.start_sound(None, ss); }
            self.ui.fin.caststate = see as usize;
            self.ui.fin.castframes = 0;
        } else if cur == 154 {
            stop_attack = true;
        } else {
            let st = self.states[cur].next as usize;
            self.ui.fin.caststate = st;
            self.ui.fin.castframes += 1;
            let s = match st {
                154 => "dshtgn", 185 => "pistol", 218 => "shotgn", 256 => "vilatk", 336 => "skeswg", 338 => "skepch", 340 => "skeatk",
                377 | 380 | 383 => "firsht", 417 | 418 | 419 => "shotgn", 454 => "claw", 486 => "sgtatk", 505 | 538 | 567 => "firsht",
                590 => "sklatk", 616 | 617 => "shotgn", 648 => "plasma", 685 | 687 | 689 => "rlaunc", 710 => "sklatk", _ => "",
            };
            if !s.is_empty() { self.start_sound(None, sound_num(s)); }
        }
        let info = self.mobjinfo[CAST[self.ui.fin.castnum].0].clone();
        if !stop_attack {
            let fin = &mut self.ui.fin;
            if fin.castframes == 12 {
                fin.castattacking = true;
                fin.caststate = if fin.castonmelee != 0 { info.meleestate as usize } else { info.missilestate as usize };
                fin.castonmelee ^= 1;
                if fin.caststate == 0 {
                    fin.caststate = if fin.castonmelee != 0 { info.meleestate as usize } else { info.missilestate as usize };
                }
            }
        }
        let fin = &mut self.ui.fin;
        if stop_attack || (fin.castattacking && (fin.castframes == 24 || fin.caststate == info.seestate as usize)) {
            fin.castattacking = false;
            fin.castframes = 0;
            fin.caststate = info.seestate as usize;
        }
        fin.casttics = self.states[fin.caststate].tics;
        if fin.casttics == -1 { fin.casttics = 15; }
    }

    pub fn finale_responder(&mut self, ev: Event) -> bool {
        if self.ui.fin.stage != 2 { return false; }
        let Event::KeyDown(_) = ev else { return false };
        if self.ui.fin.castdeath { return true; }
        let info = self.mobjinfo[CAST[self.ui.fin.castnum].0].clone();
        let fin = &mut self.ui.fin;
        fin.castdeath = true;
        fin.caststate = info.deathstate as usize;
        fin.casttics = self.states[fin.caststate].tics;
        fin.castframes = 0;
        fin.castattacking = false;
        if info.deathsound != 0 { self.start_sound(None, info.deathsound); }
        true
    }
}

/// Text with line breaks (§6.1).
fn text_write(g: &Game, f: &mut Frame) {
    let fin = &g.ui.fin;
    let num = g.res.flat_num(&fin.flat);
    if let Some(px) = g.res.flat_pixels(num) {
        for y in 0..200usize { for x in 0..320usize {
            let v = px[(y & 63) * 64 + (x & 63)];
            let o = y * 2 * SW + x * 2;
            f.px[o] = v; f.px[o + 1] = v; f.px[o + SW] = v; f.px[o + SW + 1] = v;
        }}
    }
    let mut count = (fin.count - 10) / 3;
    if count < 0 { count = 0; }
    let (mut cx, mut cy) = (10, 10);
    for ch in fin.text.chars() {
        if count == 0 { break; }
        count -= 1;
        if ch == '\n' { cx = 10; cy += 11; continue; }
        let c = ch.to_ascii_uppercase() as i32;
        if !(33..=95).contains(&c) { cx += 4; continue; }
        let Some(p) = g.res.pic(&format!("STCFN{:03}", c)) else { cx += 4; continue };
        if cx + p.w > 320 { break; }
        patch(f, cx, cy, &p, false);
        cx += p.w;
    }
}

fn bunny(g: &Game, f: &mut Frame) -> Option<i32> {
    let fin = &g.ui.fin;
    let (p1, p2) = (g.res.pic("PFUB2")?, g.res.pic("PFUB1")?);
    let scrolled = (320 - (fin.count - 230) / 2).clamp(0, 320);
    for x in 0..320 {
        let (p, col) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
        if col >= p.w { continue; }
        for y in 0..p.h.min(200) {
            let v = p.at(col, y);
            if v < 0 { continue; }
            let o = (y as usize * 2) * SW + x as usize * 2;
            let v = v as u8;
            f.px[o] = v; f.px[o + 1] = v; f.px[o + SW] = v; f.px[o + SW + 1] = v;
        }
    }
    if fin.count < 1130 { return None; }
    if fin.count < 1180 { patch_name(g, f, (320 - 13 * 8) / 2, (200 - 8 * 8) / 2, "END0"); return Some(0); }
    let stage = ((fin.count - 1180) / 5).min(6);
    patch_name(g, f, 108, 68, &format!("END{}", stage));
    Some(stage)
}

pub fn draw_finale(g: &mut Game, f: &mut Frame) {
    match g.ui.fin.stage {
        0 => text_write(g, f),
        1 => match g.gameepisode {
            1 => patch_name(g, f, 0, 0, if g.version == Version::Ultimate { "CREDIT" } else { "HELP2" }),
            2 => patch_name(g, f, 0, 0, "VICTORY2"),
            3 => {
                let st = bunny(g, f);
                match st {
                    None => {}
                    Some(0) if g.ui.fin.count < 1180 => g.ui.fin.laststage = 0,
                    Some(s) => if s > g.ui.fin.laststage { g.start_sound(None, sound_num("pistol")); g.ui.fin.laststage = s; },
                }
            }
            4 => patch_name(g, f, 0, 0, "ENDPIC"),
            _ => {}
        },
        _ => {
            let bg = g.texts.get("bg BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
            patch_name(g, f, 0, 0, &bg);
            let name = g.text(CAST[g.ui.fin.castnum].1);
            let w = super::stbar::text_width(g, &name);
            super::stbar::hu_text(g, f, 160 - w / 2, 180, &name);
            let st = &g.states[g.ui.fin.caststate];
            let frames = &g.res.sprites[st.sprite as usize];
            if let Some(fr) = frames.get((st.frame & 0x7fff) as usize) {
                let lump = fr.lump[0];
                if lump >= 0 {
                    let p = g.res.sprite_pic(lump as usize);
                    patch(f, 160, 170, &p, fr.flip[0]);
                }
            }
        }
    }
}
