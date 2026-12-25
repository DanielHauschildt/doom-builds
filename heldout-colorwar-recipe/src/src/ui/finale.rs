//! Finale pictures (chapter 10 §6): text, end pictures, bunny scroll, cast.
use super::gfx::*;
use crate::game::finale::CAST_ORDER;
use crate::game::*;

pub fn draw(cv: &mut Canvas, g: &Game, font: &Font) {
    let f = &g.finale;
    match f.stage {
        0 => {
            if let Some(i) = g.wad.check_num(&f.flat) {
                cv.flat_tile(g.wad.lump(i), 0, 0, 320, 200);
            }
            let mut count = (f.count - 10) / 3;
            if count < 0 {
                count = 0;
            }
            let mut cx = 10;
            let mut cy = 10;
            for &c in f.text.as_bytes() {
                if count == 0 {
                    break;
                }
                count -= 1;
                if c == b'\n' {
                    cx = 10;
                    cy += 11;
                    continue;
                }
                match font.glyph(g, c) {
                    Some(p) => {
                        let w = patch_w(p);
                        if cx + w > 320 {
                            break;
                        }
                        cv.patch(cx, cy, p);
                        cx += w;
                    }
                    None => cx += 4,
                }
            }
        }
        1 => match g.gameepisode {
            1 => cv.named(g, 0, 0, if g.ultimate { "CREDIT" } else { "HELP2" }),
            2 => cv.named(g, 0, 0, "VICTORY2"),
            3 => bunny(cv, g),
            4 => cv.named(g, 0, 0, "ENDPIC"),
            _ => {}
        },
        _ => cast(cv, g, font),
    }
}

fn bunny(cv: &mut Canvas, g: &Game) {
    let (Some(p1), Some(p2)) = (lump(g, "PFUB2"), lump(g, "PFUB1")) else { return };
    let c = g.finale.count;
    let scrolled = (320 - (c - 230) / 2).clamp(0, 320);
    for x in 0..320 {
        if x + scrolled < 320 {
            cv.patch_col(x, p1, x + scrolled);
        } else {
            cv.patch_col(x, p2, x + scrolled - 320);
        }
    }
    if c < 1130 {
        return;
    }
    if c < 1180 {
        cv.named(g, 108, 68, "END0");
        return;
    }
    let stage = ((c - 1180) / 5).min(6);
    cv.named(g, 108, 68, &format!("END{}", stage));
}

fn cast(cv: &mut Canvas, g: &Game, font: &Font) {
    let f = &g.finale;
    let bg = g.texts.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
    if !cv_named_ok(cv, g, &bg) {
        cv.named(g, 0, 0, "BOSSBACK");
    }
    let name = g.text(CAST_ORDER[f.castnum.min(CAST_ORDER.len() - 1)].1);
    let w = font.width(g, &name);
    font.text(g, cv, 160 - w / 2, 180, &name, 12);
    let st = g.states[f.caststate];
    let a = &g.assets;
    if let Some(sd) = a.sprites.get(st.sprite as usize) {
        if let Some(fr) = sd.frames.get((st.frame & 0x7fff) as usize) {
            let l = fr.lump[0];
            if l >= 0 {
                let p = g.wad.lump(a.firstspritelump + l as usize);
                if fr.flip[0] {
                    cv.patch_flipped(160, 170, p);
                } else {
                    cv.patch(160, 170, p);
                }
            }
        }
    }
}

fn cv_named_ok(cv: &mut Canvas, g: &Game, name: &str) -> bool {
    match lump(g, name) {
        Some(p) => {
            cv.patch(0, 0, p);
            true
        }
        None => false,
    }
}
