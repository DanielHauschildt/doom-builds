//! Drawing the finale (chapter 10 §6) and the title pages. The logic is in game/finale.rs.

use super::gfx::{self, Font};
use crate::draw::video;
use crate::game::data::SPRITE_NAMES;
use crate::game::finale::CAST_ORDER;
use crate::game::wad::name_str;
use crate::game::*;

fn text_write(game: &Game, font: &Font, screen: &mut [u8]) {
    // background flat in tiles of 64x64
    if let Some(l) = game.wad.check_num(&game.finale.flat) {
        let src = game.wad.lump(l);
        if src.len() >= 4096 {
            for y in 0..200 {
                for x in 0..320 {
                    screen[y * 320 + x] = src[((y & 63) << 6) + (x & 63)];
                }
            }
        }
    } else {
        fatal(&format!("W_GetNumForName: {} not found!", game.finale.flat));
    }
    let count = ((game.finale.count - 10) / 3).max(0);
    let (mut cx, mut cy) = (10, 10);
    for c in game.finale.text.bytes().take(count as usize) {
        if c == b'\n' {
            cx = 10;
            cy += 11;
            continue;
        }
        match font.glyph(c) {
            None => cx += 4,
            Some(l) => {
                let p = game.wad.lump(l);
                let w = video::patch_info(p).width;
                if cx + w > 320 {
                    break;
                }
                video::draw_patch(screen, cx, cy, p, false);
                cx += w;
            }
        }
    }
}

/// One column of a graphic at screen column x, from the top, offsets ignored.
fn draw_patch_col(screen: &mut [u8], x: i32, p: &[u8], col: i32) {
    let pi = video::patch_info(p);
    if col < 0 || col >= pi.width {
        return;
    }
    video::patch_column(p, col, |row, c| {
        if (0..200).contains(&row) {
            screen[row as usize * 320 + x as usize] = c;
        }
    });
}

fn bunny_scroll(game: &mut Game, screen: &mut [u8]) {
    let count = game.finale.count;
    let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
    {
        let p1 = gfx::lump(game, "PFUB2").unwrap_or_else(|| fatal("W_GetNumForName: PFUB2 not found!"));
        let p2 = gfx::lump(game, "PFUB1").unwrap_or_else(|| fatal("W_GetNumForName: PFUB1 not found!"));
        for x in 0..320 {
            if x + scrolled < 320 {
                draw_patch_col(screen, x, p1, x + scrolled);
            } else {
                draw_patch_col(screen, x, p2, x + scrolled - 320);
            }
        }
    }
    if count < 1130 {
        return;
    }
    if count < 1180 {
        gfx::draw(screen, game, 108, 68, "END0");
        game.finale.laststage = 0;
        return;
    }
    let stage = ((count - 1180) / 5).min(6);
    if stage > game.finale.laststage {
        game.start_sound(SoundOrigin::None, sfx::PISTOL);
        game.finale.laststage = stage;
    }
    gfx::draw(screen, game, 108, 68, &format!("END{}", stage));
}

/// The lump of a sprite frame for the view at angle 0 (or all directions), and whether it is mirrored.
fn sprite_lump(game: &Game, sprite: i32, frame: i32) -> Option<(usize, bool)> {
    let name = SPRITE_NAMES.get(sprite as usize)?;
    let fc = b'A' + (frame & 0x7fff) as u8;
    let first = game.tex.firstspritelump;
    let mut found = None;
    for l in first..first + game.tex.numspritelumps {
        let n = &game.wad.lumps[l].name;
        if &n[..4] != name.as_bytes() {
            continue;
        }
        if n[4] == fc && (n[5] == b'0' || n[5] == b'1') {
            found = Some((l, false));
        }
        if n[6] == fc && (n[7] == b'0' || n[7] == b'1') {
            found = Some((l, true));
        }
    }
    let _ = name_str;
    found
}

fn cast_drawer(game: &Game, font: &Font, screen: &mut [u8]) {
    let back = game.info.bg_names.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
    gfx::draw(screen, game, 0, 0, &back);
    let name = game.text(CAST_ORDER[game.finale.castnum].1);
    let w = font.width(game, &name);
    font.write_menu_text(screen, game, 160 - w / 2, 180, &name, 12, None);
    let st = game.info.states[game.finale.caststate as usize];
    if let Some((l, flip)) = sprite_lump(game, st.sprite, st.frame) {
        video::draw_patch(screen, 160, 170, game.wad.lump(l), flip);
    }
}

/// F_Drawer.
pub fn drawer(game: &mut Game, font: &Font, screen: &mut [u8]) {
    match game.finale.stage {
        2 => cast_drawer(game, font, screen),
        0 => text_write(game, font, screen),
        _ => match game.gameepisode {
            1 => {
                let n = if game.gamemode == GameMode::Retail || game.gameversion >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" };
                gfx::draw(screen, game, 0, 0, n);
            }
            2 => gfx::draw(screen, game, 0, 0, "VICTORY2"),
            3 => bunny_scroll(game, screen),
            4 => gfx::draw(screen, game, 0, 0, "ENDPIC"),
            _ => {}
        },
    }
}

/// D_PageDrawer.
pub fn page_drawer(game: &Game, screen: &mut [u8]) {
    let n = game.gl.pagename.clone();
    gfx::draw(screen, game, 0, 0, &n);
}
