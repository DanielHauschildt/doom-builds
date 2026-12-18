//! Menus, function keys, notes and questions, help pages (chapter 10 §4).
use crate::data::tables::*;
use crate::event::Event;
use crate::game::{Game, GameAction, GameMode, GameState, Version};
use crate::input::sc;
use crate::ui::display::Frontend;
use crate::ui::font;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId { #[default] Main, Episode, Skill, Options, Sound, Load, Save, Read1, Read2 }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Question { Nightmare, EndGame, Quit, QuickSave, QuickLoad }

#[derive(Clone)]
struct Message { text: String, question: Option<Question> }

/// An item: graphic name (empty: none), letter, status (-1 empty, 0 can't be chosen, 1 normal, 2 slider).
struct Item { name: &'static str, key: u8, status: i8 }

const fn it(name: &'static str, key: u8, status: i8) -> Item { Item { name, key, status } }

pub struct MenuState {
    pub current: MenuId,
    pub item_on: i32,
    last_on: [i32; 9],
    skull_counter: i32,
    which_skull: usize,
    epi: i32,
    message: Option<Message>,
    save_strings: [String; 6],
    load_ok: [bool; 6],
    save_enter: bool,
    save_slot: usize,
    save_old: String,
    quick_save_slot: i32,
    /// help page opened by F1 in Ultimate Doom: Backspace does nothing
    read_noback: bool,
    /// time steps seen by the menu (its clock for the mouse wait)
    time: i32,
    mouse_wait: i32,
    mousex: i32,
    mousey: i32,
    lastx: i32,
    lasty: i32,
    /// Set when the menu gives the local player a message with priority (§2.2); the message code
    /// (hud) uses and clears it.
    pub message_priority: bool,
    /// After "yes" to quitting: how long the platform should keep playing sounds before it ends
    /// the program (1500 ms, 0 in a network game). `g.quit_request` is set at the same time.
    pub quit_delay_ms: u32,
}

impl Default for MenuState {
    fn default() -> Self {
        let mut last_on = [0; 9];
        last_on[MenuId::Skill as usize] = 2;
        MenuState {
            current: MenuId::Main, item_on: 0, last_on, skull_counter: 10, which_skull: 0, epi: 0, message: None,
            save_strings: Default::default(), load_ok: [false; 6], save_enter: false, save_slot: 0, save_old: String::new(),
            quick_save_slot: -1, read_noback: false, time: 0, mouse_wait: 0, mousex: 0, mousey: 0, lastx: 0, lasty: 0,
            message_priority: false, quit_delay_ms: 0,
        }
    }
}

fn doom2(g: &Game) -> bool { g.gamemode == GameMode::Commercial }
fn ultimate(g: &Game) -> bool { g.version >= Version::Ultimate && !doom2(g) }

fn items(g: &Game, id: MenuId) -> Vec<Item> {
    match id {
        MenuId::Main => {
            let mut v = vec![it("M_NGAME", b'n', 1), it("M_OPTION", b'o', 1), it("M_LOADG", b'l', 1), it("M_SAVEG", b's', 1)];
            if !doom2(g) { v.push(it("M_RDTHIS", b'r', 1)); }
            v.push(it("M_QUITG", b'q', 1));
            v
        }
        MenuId::Episode => {
            let mut v = vec![it("M_EPI1", b'k', 1), it("M_EPI2", b't', 1), it("M_EPI3", b'i', 1)];
            if g.version >= Version::Ultimate { v.push(it("M_EPI4", b't', 1)); }
            v
        }
        MenuId::Skill => vec![it("M_JKILL", b'i', 1), it("M_ROUGH", b'h', 1), it("M_HURT", b'h', 1), it("M_ULTRA", b'u', 1), it("M_NMARE", b'n', 1)],
        MenuId::Options => vec![
            it("M_ENDGAM", b'e', 1), it("M_MESSG", b'm', 1), it("M_DETAIL", b'g', 1), it("M_SCRNSZ", b's', 2),
            it("", 0, -1), it("M_MSENS", b'm', 2), it("", 0, -1), it("M_SVOL", b's', 1),
        ],
        MenuId::Sound => vec![it("M_SFXVOL", b's', 2), it("", 0, -1), it("M_MUSVOL", b'm', 2), it("", 0, -1)],
        MenuId::Load => (0..6).map(|i| it("", b'1' + i as u8, if g.menu.load_ok[i] { 1 } else { 0 })).collect(),
        MenuId::Save => (0..6).map(|i| it("", b'1' + i as u8, 1)).collect(),
        MenuId::Read1 | MenuId::Read2 => vec![it("", 0, 1)],
    }
}

/// x, y of the first item.
fn pos(g: &Game, id: MenuId) -> (i32, i32) {
    match id {
        MenuId::Main => (97, if doom2(g) { 72 } else { 64 }),
        MenuId::Episode | MenuId::Skill => (48, 63),
        MenuId::Options => (60, 37),
        MenuId::Sound => (80, 64),
        MenuId::Load | MenuId::Save => (80, 54),
        MenuId::Read1 => if doom2(g) { (330, 165) } else if ultimate(g) { (330, 175) } else { (280, 185) },
        MenuId::Read2 => (330, 175),
    }
}

fn prev_menu(g: &Game, id: MenuId) -> Option<MenuId> {
    match id {
        MenuId::Main => None,
        MenuId::Episode | MenuId::Options | MenuId::Load | MenuId::Save => Some(MenuId::Main),
        MenuId::Skill => Some(if doom2(g) { MenuId::Main } else { MenuId::Episode }),
        MenuId::Sound => Some(MenuId::Options),
        MenuId::Read1 => if g.menu.read_noback { None } else { Some(MenuId::Main) },
        MenuId::Read2 => Some(MenuId::Read1),
    }
}

fn sound(g: &mut Game, sfx: i32) { g.start_sound(None, sfx); }

fn setup_next(g: &mut Game, id: MenuId) {
    g.menu.current = id;
    g.menu.item_on = g.menu.last_on[id as usize];
}

fn clear_menus(g: &mut Game) { g.menuactive = false; }

fn start_message(g: &mut Game, text: String, question: Option<Question>) {
    g.menu.message = Some(Message { text, question });
    g.menuactive = true;
}

fn note(g: &mut Game, key: &str) { let t = g.info.text(key).to_string(); start_message(g, t, None); }

/// The text `empty slot`, not changed by a patch.
fn empty_slot() -> String {
    TEXTS.iter().find(|t| t.0 == "empty slot").map(|t| t.1.to_string()).unwrap_or_else(|| "empty slot".into())
}

fn read_save_strings(g: &mut Game) {
    for i in 0..6 {
        match g.save_description(i as i32) {
            Some(d) => { g.menu.save_strings[i] = d; g.menu.load_ok[i] = true; }
            None => { g.menu.save_strings[i] = empty_slot(); g.menu.load_ok[i] = false; }
        }
    }
}

fn player_message(g: &mut Game, key: &str) {
    let t = g.info.text(key).to_string();
    let p = g.consoleplayer;
    g.set_message(p, &t);
}

/// Opens the main menu with its stored item (§4.2). Nothing changes if it is open.
pub fn start_control_panel(g: &mut Game, _f: &mut Frontend) {
    if g.menuactive { return; }
    g.menuactive = true;
    setup_next(g, MenuId::Main);
}

/// Once per time step (chapter 01 §3.5): the skull animation. Not during a melt.
pub fn ticker(g: &mut Game) {
    g.menu.time += 1;
    g.menu.skull_counter -= 1;
    if g.menu.skull_counter <= 0 {
        g.menu.which_skull ^= 1;
        g.menu.skull_counter = 8;
    }
}

// ---------------------------------------------------------------- item effects (§4.3)

fn new_game(g: &mut Game) {
    if g.netgame && !g.demoplayback { note(g, "note new game in network game"); return; }
    setup_next(g, if doom2(g) { MenuId::Skill } else { MenuId::Episode });
}

fn choose_episode(g: &mut Game, choice: i32) {
    if g.gamemode == GameMode::Shareware && choice != 0 {
        note(g, "note shareware");
        setup_next(g, MenuId::Read1);
        return;
    }
    g.menu.epi = choice;
    setup_next(g, MenuId::Skill);
}

fn choose_skill(g: &mut Game, choice: i32) {
    if choice == 4 {
        let t = g.info.text("ask nightmare").to_string();
        start_message(g, t, Some(Question::Nightmare));
        return;
    }
    let e = if doom2(g) { 1 } else { g.menu.epi + 1 };
    g.defered_init_new(choice, e, 1);
    clear_menus(g);
}

fn end_game(g: &mut Game) {
    if !g.usergame { sound(g, SFX_OOF); return; }
    if g.netgame { note(g, "note end network game"); return; }
    let t = g.info.text("ask end game").to_string();
    start_message(g, t, Some(Question::EndGame));
}

fn change_messages(g: &mut Game, f: &mut Frontend) {
    f.settings.show_messages = 1 - f.settings.show_messages.clamp(0, 1);
    f.settings_dirty = true;
    player_message(g, if f.settings.show_messages == 0 { "messages off" } else { "messages on" });
    g.menu.message_priority = true;
}

fn change_detail(g: &mut Game, f: &mut Frontend) {
    f.settings.detaillevel = 1 - f.settings.detaillevel.clamp(0, 1);
    f.settings_dirty = true;
    f.setsizeneeded = true;
    player_message(g, if f.settings.detaillevel == 0 { "high detail" } else { "low detail" });
}

fn size_display(f: &mut Frontend, choice: i32) {
    let sb = &mut f.settings.screenblocks;
    if choice == 0 { if *sb > 3 { *sb -= 1; } } else if *sb < 11 { *sb += 1; }
    f.settings_dirty = true;
    f.setsizeneeded = true;
}

fn load_game_menu(g: &mut Game) {
    if g.netgame { note(g, "note load in network game"); return; }
    setup_next(g, MenuId::Load);
    read_save_strings(g);
}

fn save_game_menu(g: &mut Game) {
    if !g.usergame { note(g, "note save without game"); return; }
    if g.gamestate != GameState::Level { return; }
    setup_next(g, MenuId::Save);
    read_save_strings(g);
}

fn quit(g: &mut Game) {
    let base = if doom2(g) { "quit Doom II" } else { "quit Doom I" };
    let n = g.gametic.rem_euclid(8);
    let t = format!("{}\n\n{}", g.info.text(&format!("{} {}", base, n)), g.info.text("quit ending"));
    start_message(g, t, Some(Question::Quit));
}

fn do_save(g: &mut Game, slot: usize) {
    let d = g.menu.save_strings[slot].clone();
    g.request_save(slot as i32, &d);
    clear_menus(g);
    if g.menu.quick_save_slot == -2 { g.menu.quick_save_slot = slot as i32; }
}

fn load_select(g: &mut Game, slot: usize) {
    g.load_game(slot as i32);
    clear_menus(g);
}

fn quick_save(g: &mut Game) {
    if !g.usergame { sound(g, SFX_OOF); return; }
    if g.gamestate != GameState::Level { return; }
    if g.menu.quick_save_slot < 0 {
        g.menuactive = true;
        g.menu.current = MenuId::Main;
        read_save_strings(g);
        setup_next(g, MenuId::Save);
        g.menu.quick_save_slot = -2;
        return;
    }
    let s = g.menu.save_strings[g.menu.quick_save_slot as usize].clone();
    let t = g.info.text("ask quicksave").replacen("%s", &s, 1);
    start_message(g, t, Some(Question::QuickSave));
}

fn quick_load(g: &mut Game) {
    if g.netgame { note(g, "note quickload in network game"); return; }
    if g.menu.quick_save_slot < 0 { note(g, "note no quicksave slot"); return; }
    let s = g.menu.save_strings[g.menu.quick_save_slot as usize].clone();
    let t = g.info.text("ask quickload").replacen("%s", &s, 1);
    start_message(g, t, Some(Question::QuickLoad));
}

fn quit_sound(g: &mut Game) {
    const D1: [i32; 8] = [SFX_PLDETH, SFX_DMPAIN, SFX_POPAIN, SFX_SLOP, SFX_TELEPT, SFX_POSIT1, SFX_POSIT3, SFX_SGTATK];
    const D2: [i32; 8] = [SFX_VILACT, SFX_GETPOW, SFX_BOSCUB, SFX_SLOP, SFX_SKESWG, SFX_KNTDTH, SFX_BSPACT, SFX_SGTATK];
    let i = ((g.gametic >> 2) & 7) as usize;
    sound(g, if doom2(g) { D2[i] } else { D1[i] });
}

/// The answer to a question; returns false if the program ends (no closing sound).
fn answer(g: &mut Game, q: Question, yes: bool) -> bool {
    if !yes { return true; }
    match q {
        Question::Nightmare => {
            let e = if doom2(g) { 1 } else { g.menu.epi + 1 };
            g.defered_init_new(4, e, 1);
            clear_menus(g);
        }
        Question::EndGame => {
            let c = g.menu.current as usize;
            g.menu.last_on[c] = g.menu.item_on;
            clear_menus(g);
            g.start_title();
        }
        Question::Quit => {
            if !g.netgame { quit_sound(g); g.menu.quit_delay_ms = 1500; } else { g.menu.quit_delay_ms = 0; }
            g.quit_request = Some(String::new());
            return false;
        }
        Question::QuickSave => {
            let s = g.menu.quick_save_slot as usize;
            do_save(g, s);
            sound(g, SFX_SWTCHX);
        }
        Question::QuickLoad => {
            let s = g.menu.quick_save_slot as usize;
            load_select(g, s);
            sound(g, SFX_SWTCHX);
        }
    }
    true
}

/// The effect of choosing item `i` of the current menu; `choice` is 0/1 for sliders.
fn activate(g: &mut Game, f: &mut Frontend, i: i32, choice: i32) {
    match g.menu.current {
        MenuId::Main => {
            let mut i = i;
            if doom2(g) && i >= 4 { i += 1; }
            match i {
                0 => new_game(g),
                1 => setup_next(g, MenuId::Options),
                2 => load_game_menu(g),
                3 => save_game_menu(g),
                4 => { g.menu.read_noback = false; setup_next(g, MenuId::Read1); }
                _ => quit(g),
            }
        }
        MenuId::Episode => choose_episode(g, i),
        MenuId::Skill => choose_skill(g, i),
        MenuId::Options => match i {
            0 => end_game(g),
            1 => change_messages(g, f),
            2 => change_detail(g, f),
            3 => size_display(f, choice),
            5 => {
                let s = &mut f.settings.mouse_sensitivity;
                if choice == 0 { if *s > 0 { *s -= 1; } } else if *s < 9 { *s += 1; }
                f.settings_dirty = true;
            }
            7 => setup_next(g, MenuId::Sound),
            _ => {}
        },
        MenuId::Sound => {
            let v = if i == 0 { &mut f.settings.sfx_volume } else { &mut f.settings.music_volume };
            if choice == 0 { if *v > 0 { *v -= 1; } } else if *v < 15 { *v += 1; }
            g.sound.sfx_volume = f.settings.sfx_volume;
            g.sound.music_volume = f.settings.music_volume;
            f.settings_dirty = true;
        }
        MenuId::Load => load_select(g, i as usize),
        MenuId::Save => {
            let m = &mut g.menu;
            let slot = i as usize;
            m.save_enter = true;
            m.save_slot = slot;
            m.save_old = m.save_strings[slot].clone();
            if m.save_strings[slot] == empty_slot() { m.save_strings[slot].clear(); }
        }
        MenuId::Read1 => {
            if !doom2(g) && !ultimate(g) { setup_next(g, MenuId::Read2); } else { setup_next(g, MenuId::Main); }
        }
        MenuId::Read2 => setup_next(g, MenuId::Main),
    }
}

// ---------------------------------------------------------------- reports (§4.2)

const NOKEY: (u8, u8) = (0, 0);

/// Translates a report into a key (scan code, character); None if it doesn't count.
fn translate(g: &mut Game, f: &Frontend, ev: &Event) -> Option<(u8, u8)> {
    match *ev {
        Event::KeyDown(s, c) => Some((s, c)),
        Event::KeyUp(..) => None,
        Event::Mouse(b, dx, dy) => {
            if !g.menuactive { return None; }
            let m = &mut g.menu;
            if m.time <= m.mouse_wait { return None; }
            let mut k = NOKEY;
            m.mousey += dy;
            if m.mousey < m.lasty - 30 { k = (sc::DOWN, 0); m.mouse_wait = m.time + 5; m.lasty -= 30; m.mousey = m.lasty; }
            else if m.mousey > m.lasty + 30 { k = (sc::UP, 0); m.mouse_wait = m.time + 5; m.lasty += 30; m.mousey = m.lasty; }
            m.mousex += dx;
            if m.mousex < m.lastx - 30 { k = (sc::LEFT, 0); m.mouse_wait = m.time + 5; m.lastx -= 30; m.mousex = m.lastx; }
            else if m.mousex > m.lastx + 30 { k = (sc::RIGHT, 0); m.mouse_wait = m.time + 5; m.lastx += 30; m.mousex = m.lastx; }
            if b & 1 != 0 { k = (sc::ENTER, 13); m.mouse_wait = m.time + 15; }
            if b & 2 != 0 { k = (sc::BACKSPACE, 8); m.mouse_wait = m.time + 15; }
            if k == NOKEY { None } else { Some(k) }
        }
        Event::Joystick(b, x, y) => {
            if !g.menuactive { return None; }
            let mut k = NOKEY;
            if y < 0 { k = (sc::UP, 0); } else if y > 0 { k = (sc::DOWN, 0); }
            if x < 0 { k = (sc::LEFT, 0); } else if x > 0 { k = (sc::RIGHT, 0); }
            let bit = |n: i32| (0..8).contains(&n) && b & (1 << n) != 0;
            let question = g.menu.message.as_ref().map(|m| m.question.is_some()).unwrap_or(false);
            if bit(f.settings.joyb_fire) { k = if question { (0, b'y') } else { (sc::ENTER, 13) }; }
            if bit(f.settings.joyb_use) {
                k = if question { (0, b'n') } else if g.menu.save_enter { (sc::ESCAPE, 27) } else { (sc::BACKSPACE, 8) };
            }
            if k == NOKEY { None } else { Some(k) }
        }
    }
}

/// Chat open in a level: the message code doesn't tell us; `-` and `=` are then passed on by it anyway
/// only with the automap check here.
fn chat_open(g: &Game) -> bool { g.hud.chat_on }

pub fn responder(g: &mut Game, f: &mut Frontend, ev: &Event) -> bool {
    let Some((s, ch)) = translate(g, f, ev) else { return false };
    let lower = ch.to_ascii_lowercase();

    // typing a description
    if g.menu.save_enter {
        let m = &mut g.menu;
        let slot = m.save_slot;
        match s {
            sc::BACKSPACE => { m.save_strings[slot].pop(); }
            sc::ESCAPE => { m.save_enter = false; m.save_strings[slot] = m.save_old.clone(); }
            sc::ENTER => {
                m.save_enter = false;
                if !m.save_strings[slot].is_empty() { do_save(g, slot); }
            }
            _ => {
                let c = ch.to_ascii_uppercase();
                if (32..=95).contains(&c) && g.menu.save_strings[slot].len() < 23 {
                    let w = font::text_width(g, g.menu.save_strings[slot].as_bytes());
                    if w < 176 { g.menu.save_strings[slot].push(c as char); }
                }
            }
        }
        return true;
    }

    // notes and questions (§4.5)
    if let Some(msg) = g.menu.message.clone() {
        if msg.question.is_some() && !(lower == b' ' || lower == b'n' || lower == b'y' || s == sc::ESCAPE) { return false; }
        g.menu.message = None;
        let mut snd = true;
        if let Some(q) = msg.question { snd = answer(g, q, lower == b'y' && s != sc::ESCAPE); }
        g.menuactive = false;
        if snd { sound(g, SFX_SWTCHX); }
        return true;
    }

    if f.devparm && s == sc::F1 {
        g.gameaction = GameAction::Screenshot;
        return true;
    }

    // function keys (§4.4)
    if !g.menuactive {
        match s {
            sc::MINUS | sc::KP_MINUS | sc::EQUALS => {
                if g.automapactive || chat_open(g) { return false; }
                size_display(f, if s == sc::EQUALS { 1 } else { 0 });
                sound(g, SFX_STNMOV);
                return true;
            }
            sc::F1 => {
                start_control_panel(g, f);
                g.menu.read_noback = ultimate(g);
                g.menu.current = MenuId::Read1;
                g.menu.item_on = 0;
                sound(g, SFX_SWTCHN);
                return true;
            }
            60 => { start_control_panel(g, f); sound(g, SFX_SWTCHN); save_game_menu(g); return true; }
            61 => { start_control_panel(g, f); sound(g, SFX_SWTCHN); load_game_menu(g); return true; }
            62 => {
                start_control_panel(g, f);
                g.menu.current = MenuId::Sound;
                g.menu.item_on = 0;
                sound(g, SFX_SWTCHN);
                return true;
            }
            63 => { change_detail(g, f); sound(g, SFX_SWTCHN); return true; }
            64 => { sound(g, SFX_SWTCHN); quick_save(g); return true; }
            65 => { sound(g, SFX_SWTCHN); end_game(g); return true; }
            66 => { change_messages(g, f); sound(g, SFX_SWTCHN); return true; }
            67 => { sound(g, SFX_SWTCHN); quick_load(g); return true; }
            sc::F10 => { sound(g, SFX_SWTCHN); quit(g); return true; }
            sc::F11 => {
                f.settings.usegamma = (f.settings.usegamma + 1) % 5;
                if f.settings.usegamma < 0 { f.settings.usegamma = 0; }
                f.settings_dirty = true;
                let k = format!("gamma {}", f.settings.usegamma);
                player_message(g, &k);
                f.palette = 0;
                return true;
            }
            _ => {}
        }
        if s == sc::ESCAPE {
            start_control_panel(g, f);
            sound(g, SFX_SWTCHN);
            return true;
        }
        return false;
    }

    // keys in a menu
    let list = items(g, g.menu.current);
    let n = list.len() as i32;
    let cur = g.menu.item_on.clamp(0, n - 1);
    let cid = g.menu.current as usize;
    match s {
        sc::DOWN | sc::UP => {
            let mut i = cur;
            loop {
                i = if s == sc::DOWN { if i + 1 > n - 1 { 0 } else { i + 1 } } else if i == 0 { n - 1 } else { i - 1 };
                sound(g, SFX_PSTOP);
                if list[i as usize].status != -1 { break; }
            }
            g.menu.item_on = i;
            true
        }
        sc::LEFT | sc::RIGHT => {
            if list[cur as usize].status == 2 {
                sound(g, SFX_STNMOV);
                activate(g, f, cur, if s == sc::RIGHT { 1 } else { 0 });
            }
            true
        }
        sc::ENTER => {
            let st = list[cur as usize].status;
            if st > 0 {
                g.menu.last_on[cid] = cur;
                if st == 2 {
                    activate(g, f, cur, 1);
                    sound(g, SFX_STNMOV);
                } else {
                    activate(g, f, cur, 0);
                    sound(g, SFX_PISTOL);
                }
            }
            true
        }
        sc::ESCAPE => {
            g.menu.last_on[cid] = cur;
            clear_menus(g);
            sound(g, SFX_SWTCHX);
            true
        }
        sc::BACKSPACE => {
            g.menu.last_on[cid] = cur;
            if let Some(p) = prev_menu(g, g.menu.current) {
                setup_next(g, p);
                sound(g, SFX_SWTCHN);
            }
            true
        }
        _ => {
            if lower == 0 { return false; }
            let order = ((cur + 1)..n).chain(0..=cur);
            for i in order {
                if list[i as usize].key == lower {
                    g.menu.item_on = i;
                    sound(g, SFX_PSTOP);
                    return true;
                }
            }
            false
        }
    }
}

/// Closing the program window (§4.5): like quit; if the question to quit is already there, it counts as yes.
pub fn window_close(g: &mut Game, f: &mut Frontend) {
    if let Some(Message { question: Some(Question::Quit), .. }) = g.menu.message {
        g.menu.message = None;
        answer(g, Question::Quit, true);
        g.menuactive = false;
        return;
    }
    if g.menu.message.is_some() || g.menu.save_enter { g.menu.message = None; g.menu.save_enter = false; }
    let _ = f;
    quit(g);
}

// ---------------------------------------------------------------- drawing

fn draw_thermo(g: &Game, f: &mut Frontend, x: i32, y: i32, n: i32, v: i32) {
    let scr = &mut f.screen;
    font::draw(g, scr, x, y, "M_THERML");
    for k in 0..n { font::draw(g, scr, x + 8 + 8 * k, y, "M_THERMM"); }
    font::draw(g, scr, x + 8 + 8 * n, y, "M_THERMR");
    font::draw(g, scr, x + 8 + 8 * v, y, "M_THERMO");
}

fn draw_save_load(g: &Game, f: &mut Frontend, save: bool) {
    let (x, y0) = (80, 54);
    font::draw(g, &mut f.screen, 72, 28, if save { "M_SAVEG" } else { "M_LOADG" });
    for i in 0..6 {
        let y = y0 + 16 * i;
        font::draw(g, &mut f.screen, x - 8, y + 7, "M_LSLEFT");
        for k in 0..24 { font::draw(g, &mut f.screen, x + 8 * k, y + 7, "M_LSCNTR"); }
        font::draw(g, &mut f.screen, x + 8 * 24, y + 7, "M_LSRGHT");
        font::write_text(g, &mut f.screen, x, y, g.menu.save_strings[i as usize].as_bytes());
    }
    if save && g.menu.save_enter {
        let s = g.menu.save_slot;
        let w = font::text_width(g, g.menu.save_strings[s].as_bytes());
        font::write_text(g, &mut f.screen, x + w, y0 + 16 * s as i32, b"_");
    }
}

/// Draws the menu or a note/question (§4.1, §4.5, §4.6), on top of everything.
pub fn drawer(g: &mut Game, f: &mut Frontend) {
    f.inhelpscreens = false;
    if let Some(msg) = &g.menu.message {
        let fh = font::font_height(g);
        let text = msg.text.as_bytes();
        let lines: Vec<&[u8]> = text.split(|&c| c == b'\n').collect();
        let mut y = 100 - (lines.len() as i32 * fh) / 2;
        // a trailing line break counts for the height but draws no line
        let nl = if text.last() == Some(&b'\n') { lines.len() - 1 } else { lines.len() };
        for l in &lines[..nl] {
            let x = 160 - font::text_width(g, l) / 2;
            font::write_text(g, &mut f.screen, x, y, l);
            y += fh;
        }
        return;
    }
    if !g.menuactive { return; }
    let id = g.menu.current;
    // what belongs to the menu as a whole
    match id {
        MenuId::Main => font::draw(g, &mut f.screen, 94, 2, "M_DOOM"),
        MenuId::Episode => font::draw(g, &mut f.screen, 54, 38, "M_EPISOD"),
        MenuId::Skill => { font::draw(g, &mut f.screen, 96, 14, "M_NEWG"); font::draw(g, &mut f.screen, 54, 38, "M_SKILL"); }
        MenuId::Options => {
            font::draw(g, &mut f.screen, 108, 15, "M_OPTTTL");
            font::draw(g, &mut f.screen, 60 + 175, 37 + 16 * 2, if f.settings.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" });
            font::draw(g, &mut f.screen, 60 + 120, 37 + 16, if f.settings.show_messages == 0 { "M_MSGOFF" } else { "M_MSGON" });
            let sb = (f.settings.screenblocks - 3).clamp(0, 8);
            draw_thermo(g, f, 60, 37 + 16 * 4, 9, sb);
            let ms = f.settings.mouse_sensitivity.clamp(0, 9);
            draw_thermo(g, f, 60, 37 + 16 * 6, 10, ms);
        }
        MenuId::Sound => {
            font::draw(g, &mut f.screen, 60, 38, "M_SVOL");
            let (sv, mv) = (f.settings.sfx_volume.clamp(0, 15), f.settings.music_volume.clamp(0, 15));
            draw_thermo(g, f, 80, 64 + 16, 16, sv);
            draw_thermo(g, f, 80, 64 + 16 * 3, 16, mv);
        }
        MenuId::Load => draw_save_load(g, f, false),
        MenuId::Save => draw_save_load(g, f, true),
        MenuId::Read1 | MenuId::Read2 => {
            f.inhelpscreens = true;
            let page = if id == MenuId::Read2 { "HELP1" } else if doom2(g) { "HELP" } else if ultimate(g) { "HELP1" } else { "HELP2" };
            font::draw(g, &mut f.screen, 0, 0, page);
        }
    }
    let (x, y) = pos(g, id);
    for (i, item) in items(g, id).iter().enumerate() {
        if item.name.is_empty() || g.wad.check(item.name).is_none() { continue; }
        font::draw(g, &mut f.screen, x, y + 16 * i as i32, item.name);
    }
    let skull = if g.menu.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
    font::draw(g, &mut f.screen, x - 32, y - 5 + g.menu.item_on * 16, skull);
}
