//! Drawing of the finale (chapter 10 §6).
use super::{draw_named, patch, Font};
use crate::draw::video::{patch_column_ofs, patch_header, Screen, SCREENWIDTH};
use crate::game::sound::sfx;
use crate::game::tables::SPRNAMES;
use crate::game::ui::finale::{FinaleStage, CAST_ORDER};
use crate::game::{Game, GameVersion};

/// Draws column `col` of a picture at screen column x from row 0, ignoring
/// the offsets (F_DrawPatchCol).
fn draw_patch_col(scr: &mut Screen, x: i32, p: &[u8], col: i32) {
    let h = patch_header(p);
    if col < 0 || col >= h.width {
        return;
    }
    let mut o = patch_column_ofs(p, col);
    while o < p.len() && p[o] != 255 {
        let top = p[o] as usize;
        let len = p[o + 1] as usize;
        for k in 0..len {
            let y = top + k;
            if y < 200 {
                if let Some(&c) = p.get(o + 3 + k) {
                    scr.pixels[y * SCREENWIDTH + x as usize] = c;
                }
            }
        }
        o += len + 4;
    }
}

/// Lump of the cast sprite in the view for angle 0, and whether it is mirrored.
fn sprite_lump(g: &Game, sprite: i32, frame: i32) -> Option<(usize, bool)> {
    let name = SPRNAMES.get(sprite as usize)?.as_bytes();
    let start = g.wad.check_num("S_START")?;
    let end = g.wad.check_num("S_END")?;
    let mut found: Option<(usize, bool)> = None;
    for l in start + 1..end {
        let n = &g.wad.lumps[l].name;
        if &n[..4] != name {
            continue;
        }
        let patched = if g.modified_files && g.version != GameVersion::V12 {
            g.wad.check_num(&g.wad.name(l)).unwrap_or(l)
        } else {
            l
        };
        let f = n[4] as i32 - b'A' as i32;
        let r = n[5] as i32 - b'0' as i32;
        if f == frame && (r == 0 || r == 1) {
            found = Some((patched, false));
        }
        if n[6] != 0 {
            let f2 = n[6] as i32 - b'A' as i32;
            let r2 = n[7] as i32 - b'0' as i32;
            if f2 == frame && (r2 == 0 || r2 == 1) {
                found = Some((l, true));
            }
        }
    }
    found
}

fn bunny_scroll(g: &mut Game, scr: &mut Screen) {
    let count = g.ui.f.count;
    let mut scrolled = 320 - (count - 230) / 2;
    scrolled = scrolled.clamp(0, 320);
    {
        let p1 = patch(g, "PFUB2");
        let p2 = patch(g, "PFUB1");
        for x in 0..320 {
            if x + scrolled < 320 {
                draw_patch_col(scr, x, p1, x + scrolled);
            } else {
                draw_patch_col(scr, x, p2, x + scrolled - 320);
            }
        }
    }
    if count < 1130 {
        return;
    }
    let (x, y) = ((320 - 13 * 8) / 2, (200 - 8 * 8) / 2);
    if count < 1180 {
        draw_named(g, scr, x, y, "END0");
        g.ui.f.laststage = 0;
        return;
    }
    let stage = ((count - 1180) / 5).min(6);
    if stage > g.ui.f.laststage {
        g.start_sound(None, sfx("pistol"));
        g.ui.f.laststage = stage;
    }
    draw_named(g, scr, x, y, &format!("END{}", stage));
}

fn cast_drawer(g: &mut Game, font: &Font, scr: &mut Screen) {
    let back = g.info.bg_flat("BGCASTCALL").to_string();
    draw_named(g, scr, 0, 0, &back);
    let name = g.text(CAST_ORDER[g.ui.f.castnum].1);
    let w = font.text_width(g, &name);
    let mut cx = 160 - w / 2;
    for c in name.bytes() {
        match font.glyph(g, c) {
            Some(p) => {
                scr.draw_patch(cx, 180, p);
                cx += patch_header(p).width;
            }
            None => cx += 4,
        }
    }
    let st = g.info.states[g.ui.f.caststate as usize];
    let key = (st.sprite, st.frame & 0x7fff);
    let found = match g.ui.f.sprite_cache.get(&key) {
        Some(v) => *v,
        None => {
            let v = sprite_lump(g, key.0, key.1);
            g.ui.f.sprite_cache.insert(key, v);
            v
        }
    };
    match found {
        Some((l, flip)) => {
            let p = g.wad.lump(l);
            if flip {
                scr.draw_patch_flipped(160, 170, p);
            } else {
                scr.draw_patch(160, 170, p);
            }
        }
        None => crate::fatal(&format!("R_InitSprites: no lump for sprite {} frame {}", key.0, key.1)),
    }
}

/// F_Drawer.
pub fn draw(g: &mut Game, font: &Font, scr: &mut Screen) {
    match g.ui.f.stage {
        FinaleStage::Cast => cast_drawer(g, font, scr),
        FinaleStage::Text => {
            let flat = g.wad.by_name(&g.ui.f.flat);
            scr.tile_flat(flat, 0, 0, 320, 200);
            let count = ((g.ui.f.count - 10) / 3).max(0) as usize;
            font.draw_text(g, scr, 10, 10, &g.ui.f.text, 11, Some(count));
        }
        FinaleStage::ArtScreen => match g.gameepisode {
            1 => {
                let n = if g.version >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" };
                draw_named(g, scr, 0, 0, n);
            }
            2 => draw_named(g, scr, 0, 0, "VICTORY2"),
            3 => bunny_scroll(g, scr),
            4 => draw_named(g, scr, 0, 0, "ENDPIC"),
            _ => {}
        },
    }
}
