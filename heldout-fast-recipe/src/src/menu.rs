// Menus (chapter 10 §4). Main, episode, skill menus, notes and questions; options/load/save are shown but have no effect.
use crate::data::*;
use crate::draw::{draw_patch, font_height, lump, pw, text_width};
use crate::game::G;
use crate::input::*;
use crate::render::Rend;
use crate::sound::Origin;

#[derive(Clone, Copy, PartialEq)]
pub enum MenuId {
    Main,
    Episode,
    Skill,
}

#[derive(Clone, Copy, PartialEq)]
enum Ask {
    None,
    Note,
    Nightmare,
    Quit,
}

pub struct MenuState {
    pub cur: MenuId,
    pub item: [i32; 3],
    pub which_skull: i32,
    pub skull_counter: i32,
    pub epi: i32,
    ask: Ask,
    msg: String,
    pub quit_now: bool,
}

impl MenuState {
    pub fn new() -> Self {
        MenuState { cur: MenuId::Main, item: [0, 0, 2], which_skull: 0, skull_counter: 10, epi: 0, ask: Ask::None, msg: String::new(), quit_now: false }
    }
}

struct Def {
    x: i32,
    y: i32,
    items: Vec<(&'static str, u8)>,
}

fn def(g: &G, m: MenuId) -> Def {
    match m {
        MenuId::Main => {
            let mut items = vec![("M_NGAME", b'n'), ("M_OPTION", b'o'), ("M_LOADG", b'l'), ("M_SAVEG", b's')];
            if !g.commercial {
                items.push(("M_RDTHIS", b'r'));
            }
            items.push(("M_QUITG", b'q'));
            Def { x: 97, y: if g.commercial { 72 } else { 64 }, items }
        }
        MenuId::Episode => {
            let mut items = vec![("M_EPI1", b'k'), ("M_EPI2", b't'), ("M_EPI3", b'i')];
            if g.gamemode == crate::defs::GameMode::Retail {
                items.push(("M_EPI4", b't'));
            }
            Def { x: 48, y: 63, items }
        }
        MenuId::Skill => Def {
            x: 48,
            y: 63,
            items: vec![("M_JKILL", b'i'), ("M_ROUGH", b'h'), ("M_HURT", b'h'), ("M_ULTRA", b'u'), ("M_NMARE", b'n')],
        },
    }
}

pub fn ticker(g: &mut G) {
    let m = &mut g.ui.menu;
    m.skull_counter -= 1;
    if m.skull_counter <= 0 {
        m.which_skull ^= 1;
        m.skull_counter = 8;
    }
}

fn sound(g: &mut G, s: i32) {
    g.start_sound(Origin::None, s);
}

pub fn open(g: &mut G) {
    if g.menuactive {
        return;
    }
    g.menuactive = true;
    g.ui.menu.cur = MenuId::Main;
}

fn close(g: &mut G) {
    g.menuactive = false;
}

fn start_message(g: &mut G, text: String, ask: Ask) {
    g.ui.menu.msg = text;
    g.ui.menu.ask = ask;
    g.menuactive = true;
}

/// M_Responder. Returns true if the event was used up.
pub fn responder(g: &mut G, ev: Event) -> bool {
    let Event::KeyDown(k) = ev else { return false };
    let ch = sc_char(k);
    if g.ui.menu.ask != Ask::None {
        let ask = g.ui.menu.ask;
        if ask != Ask::Note && !(ch == b'y' || ch == b'n' || k == K_SPACE || k == K_ESC) {
            return false;
        }
        g.ui.menu.ask = Ask::None;
        if ch == b'y' {
            match ask {
                Ask::Nightmare => {
                    let e = g.ui.menu.epi;
                    g.defered_init_new(4, e + 1, 1);
                }
                Ask::Quit => {
                    g.ui.menu.quit_now = true;
                }
                _ => {}
            }
        }
        close(g);
        sound(g, SFX_SWTCHX);
        return true;
    }
    if !g.menuactive {
        if k == K_ESC {
            open(g);
            sound(g, SFX_SWTCHN);
            return true;
        }
        return false;
    }
    let d = def(g, g.ui.menu.cur);
    let n = d.items.len() as i32;
    let mi = g.ui.menu.cur as usize;
    let cur = g.ui.menu.item[mi].min(n - 1);
    match k {
        K_DOWN => {
            g.ui.menu.item[mi] = (cur + 1) % n;
            sound(g, SFX_PSTOP);
        }
        K_UP => {
            g.ui.menu.item[mi] = (cur + n - 1) % n;
            sound(g, SFX_PSTOP);
        }
        K_ESC => {
            close(g);
            sound(g, SFX_SWTCHX);
        }
        K_BACKSPACE => {
            let prev = match g.ui.menu.cur {
                MenuId::Main => None,
                MenuId::Episode => Some(MenuId::Main),
                MenuId::Skill => Some(if g.commercial { MenuId::Main } else { MenuId::Episode }),
            };
            if let Some(p) = prev {
                g.ui.menu.cur = p;
                sound(g, SFX_SWTCHN);
            }
        }
        K_ENTER => {
            choose(g, d.items[cur as usize].0, cur);
        }
        _ => {
            if ch == 0 {
                return false;
            }
            for off in 1..=n {
                let i = (cur + off) % n;
                if d.items[i as usize].1 == ch {
                    g.ui.menu.item[mi] = i;
                    sound(g, SFX_PSTOP);
                    return true;
                }
            }
            return false;
        }
    }
    true
}

fn choose(g: &mut G, item: &str, idx: i32) {
    match item {
        "M_NGAME" => {
            if g.netgame && !g.demoplayback {
                let t = g.text("note new game in network game");
                start_message(g, t, Ask::Note);
            } else {
                g.ui.menu.cur = if g.commercial { MenuId::Skill } else { MenuId::Episode };
            }
        }
        "M_EPI1" | "M_EPI2" | "M_EPI3" | "M_EPI4" => {
            if g.gamemode == crate::defs::GameMode::Shareware && idx > 0 {
                let t = g.text("note shareware");
                start_message(g, t, Ask::Note);
            } else {
                g.ui.menu.epi = idx;
                g.ui.menu.cur = MenuId::Skill;
            }
        }
        "M_JKILL" | "M_ROUGH" | "M_HURT" | "M_ULTRA" | "M_NMARE" => {
            if idx == 4 {
                let t = g.text("ask nightmare");
                start_message(g, t, Ask::Nightmare);
                return;
            }
            let e = if g.commercial { 1 } else { g.ui.menu.epi + 1 };
            g.defered_init_new(idx, e, 1);
            close(g);
        }
        "M_QUITG" => {
            let n = g.gametic % 8;
            let key = if g.commercial { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
            let t = format!("{}\n\n{}", g.text(&key), g.text("quit ending"));
            start_message(g, t, Ask::Quit);
            return;
        }
        _ => return,
    }
    sound(g, SFX_PISTOL);
}

fn draw_text(r: &mut Rend, g: &G, x0: i32, y0: i32, s: &str) {
    let (mut x, mut y) = (x0, y0);
    for c in s.bytes() {
        if c == b'\n' {
            x = x0;
            y += 12;
            continue;
        }
        let u = c.to_ascii_uppercase();
        if !(b'!'..=b'_').contains(&u) {
            x += 4;
            continue;
        }
        let l = lump(g, &format!("STCFN{:03}", u));
        let w = pw(g, l);
        if x + w > 320 {
            break;
        }
        crate::draw::draw_patch_fb(r, g, x, y, l, false);
        x += w;
    }
}

pub fn drawer(r: &mut Rend, g: &mut G) {
    if g.ui.menu.ask != Ask::None {
        let lines: Vec<String> = g.ui.menu.msg.split('\n').map(|s| s.to_string()).collect();
        let fh = font_height(g);
        let mut y = 100 - (lines.len() as i32 * fh) / 2;
        for l in &lines {
            let x = 160 - text_width(g, l) / 2;
            draw_text(r, g, x, y, l);
            y += fh;
        }
        return;
    }
    if !g.menuactive {
        return;
    }
    let m = g.ui.menu.cur;
    match m {
        MenuId::Main => draw_patch(r, g, 94, 2, "M_DOOM"),
        MenuId::Episode => draw_patch(r, g, 54, 38, "M_EPISOD"),
        MenuId::Skill => {
            draw_patch(r, g, 96, 14, "M_NEWG");
            draw_patch(r, g, 54, 38, "M_SKILL");
        }
    }
    let d = def(g, m);
    for (i, (name, _)) in d.items.iter().enumerate() {
        if g.wad.check_num(name).is_some() {
            draw_patch(r, g, d.x, d.y + 16 * i as i32, name);
        }
    }
    let cur = g.ui.menu.item[m as usize].min(d.items.len() as i32 - 1);
    let skull = if g.ui.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    draw_patch(r, g, d.x - 32, d.y - 5 + cur * 16, skull);
}
