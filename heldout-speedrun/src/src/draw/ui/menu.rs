//! Drawing of menus, notes and questions (chapter 10 §4).
use super::{draw_named, Font};
use crate::draw::video::Screen;
use crate::game::ui::menu::MenuId;
use crate::game::{Game, GameMode};

fn thermo(g: &Game, scr: &mut Screen, x: i32, y: i32, n: i32, v: i32) {
    draw_named(g, scr, x, y, "M_THERML");
    let mut xx = x + 8;
    for _ in 0..n {
        draw_named(g, scr, xx, y, "M_THERMM");
        xx += 8;
    }
    draw_named(g, scr, xx, y, "M_THERMR");
    draw_named(g, scr, x + 8 + v * 8, y, "M_THERMO");
}

fn save_load_border(g: &Game, scr: &mut Screen, x: i32, y: i32) {
    draw_named(g, scr, x - 8, y + 7, "M_LSLEFT");
    let mut x = x;
    for _ in 0..24 {
        draw_named(g, scr, x, y + 7, "M_LSCNTR");
        x += 8;
    }
    draw_named(g, scr, x, y + 7, "M_LSRGHT");
}

/// M_Drawer. Returns true if a help page was drawn (for the status bar's
/// complete drawing after it, chapter 10 §1.2).
pub fn draw(g: &Game, font: &Font, scr: &mut Screen) -> bool {
    let m = &g.ui.menu;
    if m.message_to_print {
        let s = m.message_string.as_bytes();
        let lines = 1 + s.iter().filter(|&&c| c == b'\n').count() as i32;
        let mut y = 100 - lines * font.height / 2;
        let mut start = 0;
        while start < s.len() {
            let (line, next) = match s[start..].iter().position(|&c| c == b'\n') {
                Some(i) => (&s[start..start + i], start + i + 1),
                None => (&s[start..], s.len()),
            };
            start = next;
            let line = String::from_utf8_lossy(line).to_string();
            let x = 160 - font.text_width(g, &line) / 2;
            font.draw_text(g, scr, x, y, &line, 12, None);
            y += font.height;
        }
        return false;
    }
    if !m.active || m.defs.is_empty() {
        return false;
    }
    let def = m.cur();
    let mut help = false;
    match m.current {
        MenuId::Main => draw_named(g, scr, 94, 2, "M_DOOM"),
        MenuId::Episode => draw_named(g, scr, 54, 38, "M_EPISOD"),
        MenuId::Skill => {
            draw_named(g, scr, 96, 14, "M_NEWG");
            draw_named(g, scr, 54, 38, "M_SKILL");
        }
        MenuId::Options => {
            draw_named(g, scr, 108, 15, "M_OPTTTL");
            let detail = if g.cfg.detaillevel != 0 { "M_GDLOW" } else { "M_GDHIGH" };
            draw_named(g, scr, def.x + 175, def.y + 16 * 2, detail);
            let msg = if g.cfg.show_messages != 0 { "M_MSGON" } else { "M_MSGOFF" };
            draw_named(g, scr, def.x + 120, def.y + 16, msg);
            thermo(g, scr, def.x, def.y + 16 * 4, 9, g.cfg.screenblocks - 3);
            thermo(g, scr, def.x, def.y + 16 * 6, 10, g.cfg.mouse_sensitivity);
        }
        MenuId::Sound => {
            draw_named(g, scr, 60, 38, "M_SVOL");
            thermo(g, scr, def.x, def.y + 16, 16, g.cfg.sfx_volume);
            thermo(g, scr, def.x, def.y + 16 * 3, 16, g.cfg.music_volume);
        }
        MenuId::Load | MenuId::Save => {
            let title = if m.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" };
            draw_named(g, scr, 72, 28, title);
            for i in 0..6 {
                let y = def.y + 16 * i as i32;
                save_load_border(g, scr, def.x, y);
                font.draw_text(g, scr, def.x, y, &m.savegamestrings[i], 12, None);
            }
            if m.current == MenuId::Save && m.save_string_enter {
                let w = font.text_width(g, &m.savegamestrings[m.save_slot]);
                font.draw_text(g, scr, def.x + w, def.y + 16 * m.save_slot as i32, "_", 12, None);
            }
        }
        MenuId::Help1 => {
            help = true;
            let name = if g.mode == GameMode::Commercial { "HELP" } else { "HELP2" };
            draw_named(g, scr, 0, 0, name);
        }
        MenuId::Help2 => {
            help = true;
            let name = if g.mode == GameMode::Commercial { "HELP" } else { "HELP1" };
            draw_named(g, scr, 0, 0, name);
        }
    }
    // the items
    let mut y = def.y;
    for it in &def.items {
        if !it.name.is_empty() {
            if let Some(l) = g.wad.check_num(it.name) {
                if l > 0 {
                    scr.draw_patch(def.x, y, g.wad.lump(l));
                }
            }
        }
        y += 16;
    }
    // the skull
    let skull = if m.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    draw_named(g, scr, def.x - 32, def.y - 5 + m.item_on as i32 * 16, skull);
    help
}
