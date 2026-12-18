//! Finale: texts, end pictures of Doom 1, the cast of Doom II (chapter 10 §6).
use crate::data::tables::*;
use crate::game::mobj::*;
use crate::event::Event;
use crate::game::{Game, GameAction, GameMode, GameState, Version};
use crate::ui::display::Frontend;
use crate::ui::font;
use crate::video::{patch_size, Screen, SCREENWIDTH};
use crate::wad::rd32;

#[derive(Default)]
pub struct FinaleState {
    /// 0 text, 1 end picture, 2 cast
    pub stage: i32,
    /// the finale clock
    pub count: i32,
    text: String,
    flat: String,
    laststage: i32,
    castnum: usize,
    caststate: usize,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: bool,
    castattacking: bool,
}

const CAST: [(usize, &str); 17] = [
    (MT_POSSESSED, "cast zombieman"), (MT_SHOTGUY, "cast shotgun guy"), (MT_CHAINGUY, "cast chaingunner"), (MT_TROOP, "cast imp"),
    (MT_SERGEANT, "cast demon"), (MT_SKULL, "cast lost soul"), (MT_HEAD, "cast cacodemon"), (MT_KNIGHT, "cast hell knight"),
    (MT_BRUISER, "cast baron"), (MT_BABY, "cast arachnotron"), (MT_PAIN, "cast pain elemental"), (MT_UNDEAD, "cast revenant"),
    (MT_FATSO, "cast mancubus"), (MT_VILE, "cast arch-vile"), (MT_SPIDER, "cast spider mastermind"), (MT_CYBORG, "cast cyberdemon"),
    (MT_PLAYER, "cast player"),
];

const S_PLAY_ATK1: usize = 154;

fn doom2(g: &Game) -> bool { g.gamemode == GameMode::Commercial }

fn music(g: &mut Game, name: &str, looping: bool) {
    let m = crate::sound::music_num(name);
    crate::sound::change_music(g, m, looping);
}

/// The finale starts (chapter 01 §6.2 step 3 for Doom 1, §6.4 for Doom II).
pub fn start_finale(g: &mut Game) {
    g.gameaction = GameAction::Nothing;
    g.gamestate = GameState::Finale;
    g.viewactive = false;
    crate::ui::automap::stop(g);
    g.automapactive = false;
    let (key, flat, patch) = if doom2(g) {
        music(g, "read_m", true);
        match g.map {
            6 => ("finale MAP06", "SLIME16", "BGFLAT06"),
            11 => ("finale MAP11", "RROCK14", "BGFLAT11"),
            20 => ("finale MAP20", "RROCK07", "BGFLAT20"),
            30 => ("finale MAP30", "RROCK17", "BGFLAT30"),
            15 => ("finale MAP15", "RROCK13", "BGFLAT15"),
            31 => ("finale MAP31", "RROCK19", "BGFLAT31"),
            _ => ("finale MAP06", "F_SKY1", ""),
        }
    } else {
        music(g, "victor", true);
        match g.episode {
            1 => ("finale E1", "FLOOR4_8", "BGFLATE1"),
            2 => ("finale E2", "SFLR6_1", "BGFLATE2"),
            3 => ("finale E3", "MFLR8_4", "BGFLATE3"),
            4 => ("finale E4", "MFLR8_3", "BGFLATE4"),
            _ => ("", "FLOOR4_8", ""),
        }
    };
    let text = if key.is_empty() { String::new() } else { g.info.text(key).to_string() };
    let flat = g.info.bgflats.get(patch).cloned().unwrap_or_else(|| flat.to_string());
    let f = &mut g.finale;
    f.text = text;
    f.flat = flat;
    f.stage = 0;
    f.count = 0;
}

fn start_cast(g: &mut Game) {
    g.wipe_request = true;
    let f = &mut g.finale;
    f.castnum = 0;
    f.caststate = g.info.things[CAST[0].0].seestate as usize;
    f.casttics = g.info.states[f.caststate].tics;
    f.castdeath = false;
    f.stage = 2;
    f.castframes = 0;
    f.castonmelee = false;
    f.castattacking = false;
    music(g, "evil", true);
}

fn cast_sound(st: usize) -> i32 {
    match st {
        154 => SFX_DSHTGN,
        185 => SFX_PISTOL,
        218 => SFX_SHOTGN,
        256 => SFX_VILATK,
        336 => SFX_SKESWG,
        338 => SFX_SKEPCH,
        340 => SFX_SKEATK,
        377 | 380 | 383 => SFX_FIRSHT,
        417..=419 => SFX_SHOTGN,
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

fn cast_ticker(g: &mut Game) {
    g.finale.casttics -= 1;
    if g.finale.casttics > 0 { return; }
    let cur = g.finale.caststate;
    let (ctics, cnext) = (g.info.states[cur].tics, g.info.states[cur].next);
    let mut stop_attack = false;
    if ctics == -1 || cnext == 0 {
        let f = &mut g.finale;
        f.castnum = (f.castnum + 1) % CAST.len();
        f.castdeath = false;
        let t = CAST[f.castnum].0;
        let see = g.info.things[t].seesound;
        if see != 0 { g.start_sound(None, see); }
        g.finale.caststate = g.info.things[t].seestate as usize;
        g.finale.castframes = 0;
    } else if cur == S_PLAY_ATK1 {
        stop_attack = true;
    } else {
        let st = cnext as usize;
        g.finale.caststate = st;
        g.finale.castframes += 1;
        let s = cast_sound(st);
        if s != 0 { g.start_sound(None, s); }
    }
    let t = CAST[g.finale.castnum].0;
    let (see, melee, missile) = (g.info.things[t].seestate as usize, g.info.things[t].meleestate as usize, g.info.things[t].missilestate as usize);
    let f = &mut g.finale;
    if !stop_attack {
        if f.castframes == 12 {
            f.castattacking = true;
            f.caststate = if f.castonmelee { melee } else { missile };
            f.castonmelee = !f.castonmelee;
            if f.caststate == 0 { f.caststate = if f.castonmelee { melee } else { missile }; }
        }
    }
    if stop_attack || (f.castattacking && (f.castframes == 24 || f.caststate == see)) {
        f.castattacking = false;
        f.castframes = 0;
        f.caststate = see;
    }
    f.casttics = g.info.states[f.caststate].tics;
    if f.casttics == -1 { f.casttics = 15; }
}

/// One tic (§6.1).
pub fn ticker(g: &mut Game) {
    if doom2(g) && g.finale.count > 50 {
        if (0..4).any(|i| g.players[i].cmd.buttons != 0) {
            if g.map == 30 { start_cast(g); } else { g.gameaction = GameAction::WorldDone; }
        }
    }
    g.finale.count += 1;
    if g.finale.stage == 2 { cast_ticker(g); return; }
    if doom2(g) { return; }
    if g.finale.stage == 0 && g.finale.count > g.finale.text.len() as i32 * 3 + 250 {
        g.finale.count = 0;
        g.finale.stage = 1;
        g.wipe_request = true;
        if g.episode == 3 { music(g, "bunny", false); }
    }
}

/// Keys during the cast (§6.3).
pub fn responder(g: &mut Game, ev: &Event) -> bool {
    if g.finale.stage != 2 { return false; }
    if !matches!(ev, Event::KeyDown(..)) { return false; }
    if g.finale.castdeath { return true; }
    let t = CAST[g.finale.castnum].0;
    let f = &mut g.finale;
    f.castdeath = true;
    f.caststate = g.info.things[t].deathstate as usize;
    f.casttics = g.info.states[f.caststate].tics;
    f.castframes = 0;
    f.castattacking = false;
    let ds = g.info.things[t].deathsound;
    if ds != 0 { g.start_sound(None, ds); }
    true
}

// ---------------------------------------------------------------- drawing

fn text_write(g: &Game, scr: &mut Screen) {
    let fl = g.wad.lump(&g.finale.flat);
    for y in 0..200usize {
        for x in 0..320usize {
            scr.pixels[y * SCREENWIDTH + x] = fl.get(((y & 63) << 6) + (x & 63)).copied().unwrap_or(0);
        }
    }
    let (mut cx, mut cy) = (10, 10);
    let count = ((g.finale.count - 10) / 3).max(0) as usize;
    for &c in g.finale.text.as_bytes().iter().take(count) {
        if c == b'\n' { cx = 10; cy += 11; continue; }
        match font::font_lump(g, c) {
            None => cx += 4,
            Some(l) => {
                let w = font::lump_width(g, l);
                if cx + w > 320 { break; }
                scr.draw_patch(cx, cy, g.wad.data(l));
                cx += w;
            }
        }
    }
}

/// Draws column `col` of a picture at screen column x, offsets ignored.
fn draw_patch_col(scr: &mut Screen, x: usize, p: &[u8], col: i32) {
    let w = patch_size(p).0;
    if col < 0 || col >= w { return; }
    let mut ofs = rd32(p, 8 + 4 * col as usize) as usize;
    while let Some(&top) = p.get(ofs) {
        if top == 0xff { break; }
        let len = p[ofs + 1] as usize;
        for i in 0..len {
            let y = top as usize + i;
            if y < 200 { scr.pixels[y * SCREENWIDTH + x] = p[ofs + 3 + i]; }
        }
        ofs += len + 4;
    }
}

fn bunny_scroll(g: &mut Game, scr: &mut Screen) {
    let p1 = g.wad.lump("PFUB2");
    let p2 = g.wad.lump("PFUB1");
    let count = g.finale.count;
    let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
    for x in 0..320 {
        if x + scrolled < 320 { draw_patch_col(scr, x as usize, p1, x + scrolled); }
        else { draw_patch_col(scr, x as usize, p2, x + scrolled - 320); }
    }
    if count < 1130 { return; }
    let (ex, ey) = ((320 - 13 * 8) / 2, (200 - 8 * 8) / 2);
    if count < 1180 {
        font::draw(g, scr, ex, ey, "END0");
        g.finale.laststage = 0;
        return;
    }
    let stage = ((count - 1180) / 5).min(6);
    if stage > g.finale.laststage {
        g.start_sound(None, SFX_PISTOL);
        g.finale.laststage = stage;
    }
    font::draw(g, scr, ex, ey, &format!("END{}", stage));
}

/// Finds the sprite lump for rotation 0 of a sprite frame; returns (lump, flipped).
fn sprite_lump(g: &Game, sprite: i32, frame: i32) -> Option<(usize, bool)> {
    let name = SPRITE_NAMES.get(sprite as usize)?.as_bytes();
    let fc = b'A' + (frame & 0x7fff) as u8;
    let t = &g.tex;
    let (first, last) = (t.firstspritelump, t.lastspritelump);
    for i in (first..=last.min(g.wad.lumps.len().saturating_sub(1))).rev() {
        let n = &g.wad.lumps[i].name;
        if !n[..4].eq_ignore_ascii_case(name) { continue; }
        if n[4].to_ascii_uppercase() == fc && (n[5] == b'0' || n[5] == b'1') { return Some((i, false)); }
        if n[6].to_ascii_uppercase() == fc && (n[7] == b'0' || n[7] == b'1') { return Some((i, true)); }
    }
    None
}

fn cast_drawer(g: &Game, scr: &mut Screen) {
    let back = g.info.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".into());
    font::draw(g, scr, 0, 0, &back);
    let name = g.info.text(CAST[g.finale.castnum].1).as_bytes();
    let w = font::text_width(g, name);
    let mut cx = 160 - w / 2;
    for &c in name {
        match font::font_lump(g, c) {
            None => cx += 4,
            Some(l) => { scr.draw_patch(cx, 180, g.wad.data(l)); cx += font::lump_width(g, l); }
        }
    }
    let st = &g.info.states[g.finale.caststate];
    match sprite_lump(g, st.sprite, st.frame) {
        Some((l, flip)) => if flip { scr.draw_patch_flipped(160, 170, g.wad.data(l)) } else { scr.draw_patch(160, 170, g.wad.data(l)) },
        None => crate::fatal(&format!("cast: no picture for sprite {} frame {}", st.sprite, st.frame & 0x7fff)),
    }
}

pub fn drawer(g: &mut Game, f: &mut Frontend) {
    let scr = &mut f.screen;
    match g.finale.stage {
        2 => cast_drawer(g, scr),
        0 => text_write(g, scr),
        _ => match g.episode {
            1 => { let n = if g.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }; font::draw(g, scr, 0, 0, n); }
            2 => font::draw(g, scr, 0, 0, "VICTORY2"),
            3 => bunny_scroll(g, scr),
            4 => font::draw(g, scr, 0, 0, "ENDPIC"),
            _ => {}
        },
    }
}
