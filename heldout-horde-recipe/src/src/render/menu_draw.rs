//! Drawing of menus, help pages, message line and chat line (chapter 10 §2, §4). OWNER: UI-A agent.
use crate::game::Game;
use crate::render::video::{Font, Patch, Screen, SCREENWIDTH};
use crate::ui::menu::MenuId;

/// Draws a graphic by name if the game file has it.
fn draw_opt(g: &Game, scr: &mut Screen, x: i32, y: i32, name: &str) {
    if let Some(d) = g.wad.get(name) {
        let d = d.to_vec();
        scr.draw_patch(x, y, &d);
    }
}

/// Menu text (chapter 10 §4.1): a line break goes back to x and 12 pixels down.
fn write_text(scr: &mut Screen, font: &Font, x: i32, y: i32, s: &str) {
    let (mut cx, mut cy) = (x, y);
    for b in s.bytes() {
        if b == b'\n' {
            cx = x;
            cy += 12;
            continue;
        }
        let c = b.to_ascii_uppercase();
        if !(33..=95).contains(&c) {
            cx += 4;
            continue;
        }
        match &font.chars[(c - 33) as usize] {
            Some(d) => {
                let w = Patch::new(d).width();
                if cx + w > SCREENWIDTH as i32 {
                    break;
                }
                scr.draw_patch(cx, cy, d);
                cx += w;
            }
            None => cx += 4,
        }
    }
}

fn draw_slider(g: &Game, scr: &mut Screen, x: i32, y: i32, n: i32, v: i32) {
    scr.draw_named(&g.wad, x, y, "M_THERML");
    let mut xx = x + 8;
    for _ in 0..n {
        scr.draw_named(&g.wad, xx, y, "M_THERMM");
        xx += 8;
    }
    scr.draw_named(&g.wad, xx, y, "M_THERMR");
    scr.draw_named(&g.wad, x + 8 + 8 * v, y, "M_THERMO");
}

/// Menu or question on top of everything (chapter 10 §0.4 step 8).
pub fn draw_menus(g: &Game, scr: &mut Screen, font: &Font) {
    let m = &g.ui.menu;
    if let Some(msg) = &m.message {
        let lines: Vec<&str> = msg.text.split('\n').collect();
        let mut y = 100 - (lines.len() as i32 * font.height) / 2;
        for l in lines {
            let x = 160 - g.menu_text_width(l) / 2;
            write_text(scr, font, x, y, l);
            y += font.height;
        }
        return;
    }
    if !m.active {
        return;
    }
    let def = g.menu_def(m.current);
    match m.current {
        MenuId::Main => scr.draw_named(&g.wad, 94, 2, "M_DOOM"),
        MenuId::Episode => scr.draw_named(&g.wad, 54, 38, "M_EPISOD"),
        MenuId::Skill => {
            scr.draw_named(&g.wad, 96, 14, "M_NEWG");
            scr.draw_named(&g.wad, 54, 38, "M_SKILL");
        }
        MenuId::Options => {
            scr.draw_named(&g.wad, 108, 15, "M_OPTTTL");
            let det = if g.ui.cfg.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" };
            scr.draw_named(&g.wad, 235, 69, det);
            let msg = if g.ui.cfg.show_messages { "M_MSGON" } else { "M_MSGOFF" };
            scr.draw_named(&g.wad, 180, 53, msg);
            draw_slider(g, scr, 60, 101, 9, g.ui.cfg.screenblocks - 3);
            draw_slider(g, scr, 60, 133, 10, g.ui.cfg.mouse_sensitivity);
        }
        MenuId::Sound => {
            scr.draw_named(&g.wad, 60, 38, "M_SVOL");
            draw_slider(g, scr, 80, 80, 16, g.ui.cfg.sfx_volume);
            draw_slider(g, scr, 80, 112, 16, g.ui.cfg.music_volume);
        }
        MenuId::Load | MenuId::Save => {
            let title = if m.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" };
            scr.draw_named(&g.wad, 72, 28, title);
            for i in 0..6 {
                let y = 54 + 16 * i;
                scr.draw_named(&g.wad, 72, y + 7, "M_LSLEFT");
                for k in 0..24 {
                    scr.draw_named(&g.wad, 80 + 8 * k, y + 7, "M_LSCNTR");
                }
                scr.draw_named(&g.wad, 272, y + 7, "M_LSRGHT");
                write_text(scr, font, 80, y, &m.savegamestrings[i as usize]);
            }
            if m.current == MenuId::Save && m.save_string_enter {
                let s = &m.savegamestrings[m.save_slot as usize];
                let w = g.menu_text_width(s);
                write_text(scr, font, 80 + w, 54 + 16 * m.save_slot, "_");
            }
        }
        MenuId::Read1 | MenuId::Read2 => {
            let (name, _, _) = g.help_page(m.current);
            scr.draw_named(&g.wad, 0, 0, name);
        }
    }
    for (i, item) in def.items.iter().enumerate() {
        if !item.name.is_empty() {
            draw_opt(g, scr, def.x, def.y + 16 * i as i32, &format!("M_{}", item.name.to_ascii_uppercase()));
        }
    }
    let skull = if m.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    scr.draw_named(&g.wad, def.x - 32, def.y - 5 + m.item_on * 16, skull);
}

/// A line of chapter 10 §2.1: at most 80 characters; stops before a character that would go beyond 320,
/// and after a step of 4 that reaches 320. Returns the x after the text, or None if it stopped.
fn draw_line(scr: &mut Screen, font: &Font, y: i32, s: &str) -> Option<i32> {
    let mut x = 0;
    for b in s.bytes().take(80) {
        let c = b.to_ascii_uppercase();
        let glyph = if (33..=95).contains(&c) { font.chars[(c - 33) as usize].as_ref() } else { None };
        match glyph {
            Some(d) => {
                let w = Patch::new(d).width();
                if x + w > SCREENWIDTH as i32 {
                    return None;
                }
                let _ = scr.draw_patch_checked(x, y, d, false);
                x += w;
            }
            None => {
                x += 4;
                if x >= SCREENWIDTH as i32 {
                    return None;
                }
            }
        }
    }
    Some(x)
}

/// Message line and chat line, and the map title with the automap open (chapter 10 §2.1).
pub fn draw_messages(g: &Game, scr: &mut Screen, font: &Font) {
    let h = &g.ui.hud;
    if h.message_on {
        draw_line(scr, font, 0, &h.message_text);
    }
    if h.chat_on {
        let y = font.height + 1;
        let x = draw_line(scr, font, y, &h.chat_line).unwrap_or(SCREENWIDTH as i32);
        if let Some(d) = font.chars[(b'_' - 33) as usize].as_ref() {
            if x + Patch::new(d).width() <= SCREENWIDTH as i32 {
                let _ = scr.draw_patch_checked(x, y, d, false);
            }
        }
    }
    if g.ui_automap_active() {
        draw_line(scr, font, 167 - font.height, &h.map_title);
    }
}

/// Rows (y, height) of the message and chat lines, for chapter 10 §0.5.
pub fn message_rows(_g: &Game, font: &Font) -> Vec<(i32, i32)> {
    vec![(0, font.height + 1), (font.height + 1, font.height + 1)]
}
