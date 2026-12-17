//! §4 Menus, function keys, notes and questions, help pages, save/load names, sliders.
use super::{Effects, MenuAction, Phase, UiCtx};
use crate::event::*;
use crate::game::*;
use crate::ui::gfx::*;
use crate::video::Video;
use crate::wad::Wad;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    /// help page n (§4.6)
    Read(usize),
}

#[derive(Clone, Copy)]
struct Item {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    status: i32,
    name: &'static str,
    key: u8,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Routine {
    Nightmare,
    EndGame,
    Quit,
    QuickSave,
    QuickLoad,
}

pub struct Menu {
    pub active: bool,
    pub current: MenuId,
    pub item_on: usize,
    last_on: [usize; 10],
    skull_counter: i32,
    which_skull: usize,
    pub message: Option<String>,
    message_needs_input: bool,
    message_routine: Option<Routine>,
    message_last_menu_active: bool,
    pub save_enter: bool,
    save_slot: usize,
    save_old: String,
    pub savestrings: [String; 6],
    load_ok: [bool; 6],
    pub quick_slot: i32,
    epi: i32,
    /// a help page was drawn in the last call of the drawer
    pub inhelpscreens: bool,
    help_by_f1: bool,
    mousewait: i32,
    joywait: i32,
    lastx: i32,
    lasty: i32,
    mousex: i32,
    mousey: i32,
}

fn snd(w: &mut World, name: &str) {
    let n = w.info.sfx_num(name);
    w.start_sound(None, n);
}

fn idx(m: MenuId) -> usize {
    match m {
        MenuId::Main => 0,
        MenuId::Episode => 1,
        MenuId::Skill => 2,
        MenuId::Options => 3,
        MenuId::Sound => 4,
        MenuId::Load => 5,
        MenuId::Save => 6,
        MenuId::Read(n) => 7 + n.min(2),
    }
}

/// Help pages of the version: (graphic, skull x, skull y).
fn help_pages(w: &World) -> Vec<(&'static str, i32, i32)> {
    match w.opts.mode {
        GameMode::Commercial if w.opts.version >= GameVersion::Final => vec![("HELP", 298, 170)],
        GameMode::Commercial => vec![("HELP", 298, 160)],
        GameMode::Retail => vec![("HELP1", 298, 170)],
        _ => vec![("HELP2", 248, 180), ("HELP1", 298, 170)],
    }
}

impl Menu {
    pub fn new() -> Self {
        let mut last_on = [0; 10];
        last_on[2] = 2;
        Menu {
            active: false,
            current: MenuId::Main,
            item_on: 0,
            last_on,
            skull_counter: 10,
            which_skull: 0,
            message: None,
            message_needs_input: false,
            message_routine: None,
            message_last_menu_active: false,
            save_enter: false,
            save_slot: 0,
            save_old: String::new(),
            savestrings: Default::default(),
            load_ok: [false; 6],
            quick_slot: -1,
            epi: 0,
            inhelpscreens: false,
            help_by_f1: false,
            mousewait: 0,
            joywait: 0,
            lastx: 0,
            lasty: 0,
            mousex: 0,
            mousey: 0,
        }
    }

    /// (x, y, items, previous menu)
    fn def(&self, w: &World, m: MenuId) -> (i32, i32, Vec<Item>, Option<MenuId>) {
        let it = |status, name, key: u8| Item { status, name, key };
        let commercial = w.opts.mode == GameMode::Commercial;
        match m {
            MenuId::Main => {
                let mut v = vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's')];
                if !commercial {
                    v.push(it(1, "M_RDTHIS", b'r'));
                }
                v.push(it(1, "M_QUITG", b'q'));
                (97, if commercial { 72 } else { 64 }, v, None)
            }
            MenuId::Episode => {
                let mut v = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if w.opts.mode == GameMode::Retail {
                    v.push(it(1, "M_EPI4", b't'));
                }
                (48, 63, v, Some(MenuId::Main))
            }
            MenuId::Skill => (
                48,
                63,
                vec![it(1, "M_JKILL", b'i'), it(1, "M_ROUGH", b'h'), it(1, "M_HURT", b'h'), it(1, "M_ULTRA", b'u'), it(1, "M_NMARE", b'n')],
                Some(if commercial { MenuId::Main } else { MenuId::Episode }),
            ),
            MenuId::Options => (
                60,
                37,
                vec![it(1, "M_ENDGAM", b'e'), it(1, "M_MESSG", b'm'), it(1, "M_DETAIL", b'g'), it(2, "M_SCRNSZ", b's'), it(-1, "", 0), it(2, "M_MSENS", b'm'), it(-1, "", 0), it(1, "M_SVOL", b's')],
                Some(MenuId::Main),
            ),
            MenuId::Sound => (80, 64, vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)], Some(MenuId::Options)),
            MenuId::Load => (80, 54, (0..6).map(|i| it(if self.load_ok[i] { 1 } else { 0 }, "", b'1' + i as u8)).collect(), Some(MenuId::Main)),
            MenuId::Save => (80, 54, (0..6).map(|i| it(1, "", b'1' + i as u8)).collect(), Some(MenuId::Main)),
            MenuId::Read(n) => {
                let pages = help_pages(w);
                let (_, sx, sy) = pages[n.min(pages.len() - 1)];
                let prev = if n > 0 {
                    Some(MenuId::Read(n - 1))
                } else if self.help_by_f1 && (w.opts.mode == GameMode::Retail || w.opts.version >= GameVersion::Final) {
                    None
                } else {
                    Some(MenuId::Main)
                };
                (sx + 32, sy + 5, vec![it(1, "", 0)], prev)
            }
        }
    }

    pub fn start_control_panel(&mut self) {
        if self.active {
            return;
        }
        self.active = true;
        self.current = MenuId::Main;
        self.item_on = self.last_on[0];
    }

    fn setup_next(&mut self, m: MenuId) {
        self.current = m;
        self.item_on = self.last_on[idx(m)];
    }

    fn start_message(&mut self, s: String, r: Option<Routine>, input: bool) {
        self.message_last_menu_active = self.active;
        self.message = Some(s);
        self.message_routine = r;
        self.message_needs_input = input;
        self.active = true;
    }

    fn read_save_strings(&mut self, _w: &World, ctx: &UiCtx) {
        for i in 0..6 {
            let path = ctx.save_dir.join(format!("doomsav{i}.dsg"));
            match std::fs::read(&path) {
                Ok(d) if d.len() >= 24 => {
                    let end = d[..24].iter().position(|&c| c == 0).unwrap_or(24);
                    self.savestrings[i] = String::from_utf8_lossy(&d[..end]).to_string();
                    self.load_ok[i] = true;
                }
                Ok(d) => {
                    let end = d.iter().position(|&c| c == 0).unwrap_or(d.len());
                    self.savestrings[i] = String::from_utf8_lossy(&d[..end]).to_string();
                    self.load_ok[i] = false;
                }
                Err(_) => {
                    self.savestrings[i] = "empty slot".to_string();
                    self.load_ok[i] = false;
                }
            }
        }
    }

    // ---------------- item effects ----------------

    fn new_game(&mut self, w: &mut World, ctx: &UiCtx) {
        if w.opts.netgame && !ctx.demoplayback {
            self.start_message(w.text("note new game in network game"), None, false);
            return;
        }
        self.setup_next(if w.opts.mode == GameMode::Commercial { MenuId::Skill } else { MenuId::Episode });
    }
    fn end_game(&mut self, w: &mut World, ctx: &UiCtx) {
        if !ctx.usergame {
            snd(w, "oof");
            return;
        }
        if w.opts.netgame {
            self.start_message(w.text("note end network game"), None, false);
            return;
        }
        self.start_message(w.text("ask end game"), Some(Routine::EndGame), true);
    }
    pub fn change_messages(&mut self, w: &mut World, ctx: &mut UiCtx, fx: &mut Effects) {
        ctx.settings.show_messages = 1 - ctx.settings.show_messages;
        let t = w.text(if ctx.settings.show_messages == 0 { "messages off" } else { "messages on" });
        w.players[w.opts.consoleplayer].message = Some(t);
        fx.msg_priority = true;
    }
    fn change_detail(&mut self, w: &mut World, ctx: &mut UiCtx, fx: &mut Effects) {
        ctx.settings.detaillevel = 1 - ctx.settings.detaillevel;
        fx.setsize = true;
        let t = w.text(if ctx.settings.detaillevel == 0 { "high detail" } else { "low detail" });
        w.players[w.opts.consoleplayer].message = Some(t);
    }
    fn size_display(&mut self, ctx: &mut UiCtx, fx: &mut Effects, choice: i32) {
        let s = &mut ctx.settings.screenblocks;
        if choice == 0 && *s > 3 {
            *s -= 1;
        } else if choice == 1 && *s < 11 {
            *s += 1;
        }
        fx.setsize = true;
    }
    fn save_game(&mut self, w: &mut World, ctx: &UiCtx) {
        if !ctx.usergame {
            self.start_message(w.text("note save without game"), None, false);
            return;
        }
        if ctx.phase != Phase::Level {
            return;
        }
        self.setup_next(MenuId::Save);
        self.read_save_strings(w, ctx);
    }
    fn load_game(&mut self, w: &mut World, ctx: &UiCtx) {
        if w.opts.netgame {
            self.start_message(w.text("note load in network game"), None, false);
            return;
        }
        self.setup_next(MenuId::Load);
        self.read_save_strings(w, ctx);
    }
    fn quit_doom(&mut self, w: &mut World, ctx: &UiCtx) {
        let n = ctx.gametic.rem_euclid(8);
        let key = if w.opts.mode == GameMode::Commercial { format!("quit Doom II {n}") } else { format!("quit Doom I {n}") };
        let s = format!("{}\n\n{}", w.text(&key), w.text("quit ending"));
        self.start_message(s, Some(Routine::Quit), true);
    }
    fn quick_save(&mut self, w: &mut World, ctx: &UiCtx) {
        if !ctx.usergame {
            snd(w, "oof");
            return;
        }
        if ctx.phase != Phase::Level {
            return;
        }
        if self.quick_slot < 0 {
            self.start_control_panel();
            self.read_save_strings(w, ctx);
            self.setup_next(MenuId::Save);
            self.quick_slot = -2;
            return;
        }
        let s = fmt1(&w.text("ask quicksave"), &self.savestrings[self.quick_slot as usize]);
        self.start_message(s, Some(Routine::QuickSave), true);
    }
    fn quick_load(&mut self, w: &mut World) {
        if w.opts.netgame {
            self.start_message(w.text("note quickload in network game"), None, false);
            return;
        }
        if self.quick_slot < 0 {
            self.start_message(w.text("note no quicksave slot"), None, false);
            return;
        }
        let s = fmt1(&w.text("ask quickload"), &self.savestrings[self.quick_slot as usize]);
        self.start_message(s, Some(Routine::QuickLoad), true);
    }
    fn do_save(&mut self, slot: usize, fx: &mut Effects) {
        fx.actions.push(MenuAction::SaveGame { slot, description: self.savestrings[slot].clone() });
        self.active = false;
        if self.quick_slot == -2 {
            self.quick_slot = slot as i32;
        }
    }

    fn message_answer(&mut self, w: &mut World, ctx: &mut UiCtx, fx: &mut Effects, ch: i32) {
        let y = ch == b'y' as i32;
        match self.message_routine {
            Some(Routine::Nightmare) if y => {
                fx.actions.push(MenuAction::NewGame { skill: 4, episode: self.epi + 1 });
                self.active = false;
            }
            Some(Routine::EndGame) if y => {
                self.last_on[idx(self.current)] = self.item_on;
                self.active = false;
                fx.actions.push(MenuAction::EndGame);
            }
            Some(Routine::Quit) if y => {
                if !w.opts.netgame {
                    let t = (ctx.gametic >> 2) as usize & 7;
                    let names = if w.opts.mode == GameMode::Commercial {
                        ["vilact", "getpow", "boscub", "slop", "skeswg", "kntdth", "bspact", "sgtatk"]
                    } else {
                        ["pldeth", "dmpain", "popain", "slop", "telept", "posit1", "posit3", "sgtatk"]
                    };
                    snd(w, names[t]);
                    fx.actions.push(MenuAction::Quit { delay_ms: 1500 });
                } else {
                    fx.actions.push(MenuAction::Quit { delay_ms: 0 });
                }
            }
            Some(Routine::QuickSave) if y => {
                self.do_save(self.quick_slot as usize, fx);
                snd(w, "swtchx");
            }
            Some(Routine::QuickLoad) if y => {
                fx.actions.push(MenuAction::LoadGame { slot: self.quick_slot as usize });
                self.active = false;
                snd(w, "swtchx");
            }
            _ => {}
        }
    }

    /// The effect of item `choice` of the current menu (`routine(choice)`).
    fn activate(&mut self, w: &mut World, ctx: &mut UiCtx, fx: &mut Effects, choice: usize, slider: i32) {
        match self.current {
            MenuId::Main => {
                let (_, _, items, _) = self.def(w, MenuId::Main);
                match items[choice].name {
                    "M_NGAME" => self.new_game(w, ctx),
                    "M_OPTION" => self.setup_next(MenuId::Options),
                    "M_LOADG" => self.load_game(w, ctx),
                    "M_SAVEG" => self.save_game(w, ctx),
                    "M_RDTHIS" => {
                        self.help_by_f1 = false;
                        self.setup_next(MenuId::Read(0));
                    }
                    _ => self.quit_doom(w, ctx),
                }
            }
            MenuId::Episode => {
                if w.opts.mode == GameMode::Shareware && choice != 0 {
                    self.start_message(w.text("note shareware"), None, false);
                    self.setup_next(MenuId::Read(0));
                    return;
                }
                self.epi = choice as i32;
                if w.opts.mode == GameMode::Registered && choice > 2 {
                    self.epi = 0;
                }
                self.setup_next(MenuId::Skill);
            }
            MenuId::Skill => {
                if choice == 4 {
                    self.start_message(w.text("ask nightmare"), Some(Routine::Nightmare), true);
                    return;
                }
                fx.actions.push(MenuAction::NewGame { skill: choice as i32, episode: self.epi + 1 });
                self.active = false;
            }
            MenuId::Options => match choice {
                0 => self.end_game(w, ctx),
                1 => self.change_messages(w, ctx, fx),
                2 => self.change_detail(w, ctx, fx),
                3 => self.size_display(ctx, fx, slider),
                5 => {
                    let m = &mut ctx.settings.mouse_sensitivity;
                    if slider == 0 && *m > 0 {
                        *m -= 1;
                    } else if slider == 1 && *m < 9 {
                        *m += 1;
                    }
                }
                _ => self.setup_next(MenuId::Sound),
            },
            MenuId::Sound => {
                let (v, music) = if choice == 0 { (&mut ctx.settings.sfx_volume, false) } else { (&mut ctx.settings.music_volume, true) };
                if slider == 0 && *v > 0 {
                    *v -= 1;
                } else if slider == 1 && *v < 15 {
                    *v += 1;
                }
                fx.actions.push(if music { MenuAction::MusicVolume(*v) } else { MenuAction::SfxVolume(*v) });
            }
            MenuId::Load => {
                fx.actions.push(MenuAction::LoadGame { slot: choice });
                self.active = false;
            }
            MenuId::Save => {
                self.save_enter = true;
                self.save_slot = choice;
                self.save_old = self.savestrings[choice].clone();
                if self.savestrings[choice] == "empty slot" {
                    self.savestrings[choice].clear();
                }
            }
            MenuId::Read(n) => {
                if n + 1 < help_pages(w).len() {
                    self.setup_next(MenuId::Read(n + 1));
                } else {
                    self.setup_next(MenuId::Main);
                }
            }
        }
    }

    /// Answer "yes" to the quit question if it is open, else start it (closing the window, §4.5).
    pub fn quit_request(&mut self, w: &mut World, ctx: &mut UiCtx, fx: &mut Effects) {
        if self.message.is_some() && self.message_routine == Some(Routine::Quit) {
            self.message = None;
            self.message_answer(w, ctx, fx, b'y' as i32);
            return;
        }
        self.start_control_panel();
        snd(w, "swtchn");
        self.quit_doom(w, ctx);
    }

    /// M_Responder.
    pub fn responder(&mut self, w: &mut World, ctx: &mut UiCtx, fx: &mut Effects, automap: bool, chat: bool, ev: &Event) -> bool {
        let mut ch = -1;
        match *ev {
            Event::Joystick { buttons, x, y } if self.active => {
                if y < 0 {
                    ch = KEY_UPARROW;
                } else if y > 0 {
                    ch = KEY_DOWNARROW;
                }
                if x < 0 {
                    ch = KEY_LEFTARROW;
                } else if x > 0 {
                    ch = KEY_RIGHTARROW;
                }
                let b = |n: i32| n >= 0 && n < 32 && buttons & (1 << n) != 0;
                if b(ctx.settings.joyb_fire) {
                    ch = KEY_ENTER;
                }
                if b(ctx.settings.joyb_use) {
                    ch = if self.save_enter { KEY_ESCAPE } else { KEY_BACKSPACE };
                }
                if self.message.is_some() && self.message_needs_input {
                    if ch == KEY_ENTER {
                        ch = b'y' as i32;
                    } else if ch == KEY_BACKSPACE {
                        ch = b'n' as i32;
                    }
                }
                let _ = self.joywait;
            }
            Event::Mouse { buttons, dx, dy } if self.active => {
                if self.mousewait >= ctx.time {
                    return false;
                }
                self.mousey += dy;
                if self.mousey < self.lasty - 30 {
                    ch = KEY_DOWNARROW;
                    self.mousewait = ctx.time + 5;
                    self.lasty -= 30;
                    self.mousey = self.lasty;
                } else if self.mousey > self.lasty + 30 {
                    ch = KEY_UPARROW;
                    self.mousewait = ctx.time + 5;
                    self.lasty += 30;
                    self.mousey = self.lasty;
                }
                self.mousex += dx;
                if self.mousex < self.lastx - 30 {
                    ch = KEY_LEFTARROW;
                    self.mousewait = ctx.time + 5;
                    self.lastx -= 30;
                    self.mousex = self.lastx;
                } else if self.mousex > self.lastx + 30 {
                    ch = KEY_RIGHTARROW;
                    self.mousewait = ctx.time + 5;
                    self.lastx += 30;
                    self.mousex = self.lastx;
                }
                if buttons & 1 != 0 {
                    ch = KEY_ENTER;
                    self.mousewait = ctx.time + 15;
                }
                if buttons & 2 != 0 {
                    ch = KEY_BACKSPACE;
                    self.mousewait = ctx.time + 15;
                }
            }
            Event::KeyDown(k) => ch = k,
            _ => {}
        }
        if ch == -1 {
            return false;
        }

        if self.save_enter {
            let s = &mut self.savestrings[self.save_slot];
            match ch {
                KEY_BACKSPACE => {
                    s.pop();
                }
                KEY_ESCAPE => {
                    self.save_enter = false;
                    *s = self.save_old.clone();
                }
                KEY_ENTER => {
                    self.save_enter = false;
                    if !s.is_empty() {
                        self.do_save(self.save_slot, fx);
                    }
                }
                _ => {
                    let c = (ch as u8).to_ascii_uppercase() as i32;
                    if (32..=95).contains(&c) && ch < 128 && s.len() < 23 && text_width(ctx.wad, s.as_bytes()) < 176 {
                        s.push(c as u8 as char);
                    }
                }
            }
            return true;
        }

        if self.message.is_some() {
            if self.message_needs_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            self.active = self.message_last_menu_active;
            self.message = None;
            self.message_answer(w, ctx, fx, ch);
            self.active = false;
            snd(w, "swtchx");
            return true;
        }

        if ctx.devparm && ch == KEY_F1 {
            fx.actions.push(MenuAction::ScreenShot);
            return true;
        }

        if !self.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if automap || chat {
                        return false;
                    }
                    self.size_display(ctx, fx, if ch == KEY_MINUS { 0 } else { 1 });
                    snd(w, "stnmov");
                    return true;
                }
                KEY_F1 => {
                    self.start_control_panel();
                    self.help_by_f1 = true;
                    let n = help_pages(w).len() - 1;
                    self.current = MenuId::Read(n);
                    self.item_on = 0;
                    snd(w, "swtchn");
                    return true;
                }
                KEY_F2 => {
                    self.start_control_panel();
                    snd(w, "swtchn");
                    self.save_game(w, ctx);
                    return true;
                }
                KEY_F3 => {
                    self.start_control_panel();
                    snd(w, "swtchn");
                    self.load_game(w, ctx);
                    return true;
                }
                KEY_F4 => {
                    self.start_control_panel();
                    self.current = MenuId::Sound;
                    self.item_on = 0;
                    snd(w, "swtchn");
                    return true;
                }
                KEY_F5 => {
                    self.change_detail(w, ctx, fx);
                    snd(w, "swtchn");
                    return true;
                }
                KEY_F6 => {
                    snd(w, "swtchn");
                    self.quick_save(w, ctx);
                    return true;
                }
                KEY_F7 => {
                    snd(w, "swtchn");
                    self.end_game(w, ctx);
                    return true;
                }
                KEY_F8 => {
                    self.change_messages(w, ctx, fx);
                    snd(w, "swtchn");
                    return true;
                }
                KEY_F9 => {
                    snd(w, "swtchn");
                    self.quick_load(w);
                    return true;
                }
                KEY_F10 => {
                    snd(w, "swtchn");
                    self.quit_doom(w, ctx);
                    return true;
                }
                KEY_F11 => {
                    ctx.settings.usegamma = (ctx.settings.usegamma + 1) % 5;
                    let t = w.text(&format!("gamma {}", ctx.settings.usegamma));
                    w.players[w.opts.consoleplayer].message = Some(t);
                    fx.palette0 = true;
                    fx.actions.push(MenuAction::Gamma(ctx.settings.usegamma));
                    return true;
                }
                KEY_ESCAPE => {
                    self.start_control_panel();
                    snd(w, "swtchn");
                    return true;
                }
                _ => return false,
            }
        }

        let (_, _, items, prev) = self.def(w, self.current);
        let n = items.len();
        match ch {
            KEY_DOWNARROW => {
                loop {
                    self.item_on = if self.item_on + 1 > n - 1 { 0 } else { self.item_on + 1 };
                    snd(w, "pstop");
                    if items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.item_on = if self.item_on == 0 { n - 1 } else { self.item_on - 1 };
                    snd(w, "pstop");
                    if items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if items[self.item_on].status == 2 {
                    snd(w, "stnmov");
                    self.activate(w, ctx, fx, self.item_on, if ch == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let st = items[self.item_on].status;
                if st > 0 {
                    self.last_on[idx(self.current)] = self.item_on;
                    if st == 2 {
                        self.activate(w, ctx, fx, self.item_on, 1);
                        snd(w, "stnmov");
                    } else {
                        self.activate(w, ctx, fx, self.item_on, 0);
                        snd(w, "pistol");
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.last_on[idx(self.current)] = self.item_on;
                self.active = false;
                snd(w, "swtchx");
                true
            }
            KEY_BACKSPACE => {
                self.last_on[idx(self.current)] = self.item_on;
                if let Some(p) = prev {
                    self.current = p;
                    self.item_on = self.last_on[idx(p)];
                    snd(w, "swtchn");
                }
                true
            }
            _ => {
                let order = (self.item_on + 1..n).chain(0..=self.item_on);
                for i in order {
                    if items[i].key as i32 == ch && ch != 0 {
                        self.item_on = i;
                        snd(w, "pstop");
                        return true;
                    }
                }
                false
            }
        }
    }

    /// M_Ticker: the skull.
    pub fn ticker(&mut self) {
        self.skull_counter -= 1;
        if self.skull_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_counter = 8;
        }
    }

    fn thermo(v: &mut Video, wad: &Wad, x: i32, y: i32, width: i32, dot: i32) {
        let mut xx = x;
        draw_name(v, wad, xx, y, "M_THERML");
        xx += 8;
        for _ in 0..width {
            draw_name(v, wad, xx, y, "M_THERMM");
            xx += 8;
        }
        draw_name(v, wad, xx, y, "M_THERMR");
        draw_name(v, wad, x + 8 + dot * 8, y, "M_THERMO");
    }

    /// M_Drawer.
    pub fn drawer(&mut self, w: &World, ctx: &UiCtx, v: &mut Video) {
        let wad = ctx.wad;
        self.inhelpscreens = false;
        if let Some(m) = &self.message {
            let fh = font_height(wad);
            let lines: Vec<&str> = m.split('\n').collect();
            let mut nl = lines.len();
            if m.ends_with('\n') {
                nl -= 1;
            }
            let height = fh * (m.matches('\n').count() as i32 + 1);
            let mut y = 100 - height / 2;
            for l in lines.iter().take(nl) {
                let x = 160 - text_width(wad, l.as_bytes()) / 2;
                write_text(v, wad, x, y, l.as_bytes());
                y += fh;
            }
            return;
        }
        if !self.active {
            return;
        }
        let (x, y, items, _) = self.def(w, self.current);
        let s = &ctx.settings;
        match self.current {
            MenuId::Main => draw_name(v, wad, 94, 2, "M_DOOM"),
            MenuId::Episode => draw_name(v, wad, 54, 38, "M_EPISOD"),
            MenuId::Skill => {
                draw_name(v, wad, 96, 14, "M_NEWG");
                draw_name(v, wad, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                draw_name(v, wad, 108, 15, "M_OPTTTL");
                draw_name(v, wad, x + 175, y + 32, if s.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                draw_name(v, wad, x + 120, y + 16, if s.show_messages != 0 { "M_MSGON" } else { "M_MSGOFF" });
                Self::thermo(v, wad, x, y + 16 * 6, 10, s.mouse_sensitivity);
                Self::thermo(v, wad, x, y + 16 * 4, 9, s.screenblocks - 3);
            }
            MenuId::Sound => {
                draw_name(v, wad, 60, 38, "M_SVOL");
                Self::thermo(v, wad, x, y + 16, 16, s.sfx_volume);
                Self::thermo(v, wad, x, y + 16 * 3, 16, s.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                draw_name(v, wad, 72, 28, if self.current == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let yy = y + 16 * i as i32;
                    draw_name(v, wad, x - 8, yy + 7, "M_LSLEFT");
                    for k in 0..24 {
                        draw_name(v, wad, x + 8 * k, yy + 7, "M_LSCNTR");
                    }
                    draw_name(v, wad, x + 8 * 24, yy + 7, "M_LSRGHT");
                    write_text(v, wad, x, yy, self.savestrings[i].as_bytes());
                }
                if self.current == MenuId::Save && self.save_enter {
                    let i = text_width(wad, self.savestrings[self.save_slot].as_bytes());
                    write_text(v, wad, x + i, y + 16 * self.save_slot as i32, b"_");
                }
            }
            MenuId::Read(n) => {
                self.inhelpscreens = true;
                let pages = help_pages(w);
                draw_name(v, wad, 0, 0, pages[n.min(pages.len() - 1)].0);
            }
        }
        let mut yy = y;
        for it in &items {
            if !it.name.is_empty() {
                if let Some(p) = pic_opt(wad, it.name) {
                    draw(v, x, yy, p);
                }
            }
            yy += 16;
        }
        draw_name(v, wad, x - 32, y - 5 + self.item_on as i32 * 16, if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" });
    }
}
