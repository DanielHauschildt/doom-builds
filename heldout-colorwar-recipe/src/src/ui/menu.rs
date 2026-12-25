//! Menus, function keys, notes and questions, help pages (chapter 10 §4).
use super::gfx::*;
use super::UiRequest;
use crate::game::info::sfx;
use crate::game::sound::Origin;
use crate::game::*;
use crate::input::*;
use crate::settings::Settings;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId {
    Main = 0,
    Episode,
    Skill,
    Options,
    Sound,
    Load,
    Save,
    Read1,
    Read2,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum QAct {
    None,
    Quit,
    EndGame,
    Nightmare,
    QuickSave,
    QuickLoad,
}

struct Item {
    /// -1 empty, 0 can't be chosen, 1 normal, 2 slider
    status: i32,
    name: &'static str,
    key: u8,
}

struct Def {
    items: Vec<Item>,
    x: i32,
    y: i32,
    prev: Option<MenuId>,
}

pub struct Ctx<'a> {
    pub g: &'a mut Game,
    pub s: &'a mut Settings,
    pub req: &'a mut Vec<UiRequest>,
    /// the message given now has priority (§2.2)
    pub prio: &'a mut bool,
    pub automap: bool,
    pub chat: bool,
    pub view: u8,
}

pub struct Menu {
    pub active: bool,
    pub cur: MenuId,
    pub item_on: usize,
    last_on: [usize; 9],
    pub skull: usize,
    skull_count: i32,
    pub msg: Option<(String, bool, QAct)>,
    msg_last_active: bool,
    pub save_enter: bool,
    save_slot: usize,
    save_old: String,
    pub slots: [String; 6],
    slot_ok: [bool; 6],
    quick_slot: i32,
    epi: i32,
    pub quit_timer: i32,
    step: i64,
    mouse_wait: i64,
    button_wait: i64,
    mouse_acc: (i32, i32),
    last_buttons: i32,
}

fn sound(g: &mut Game, s: usize) {
    g.start_sound(Origin::None, s);
}

impl Menu {
    pub fn new() -> Menu {
        let mut last_on = [0; 9];
        last_on[MenuId::Skill as usize] = 2;
        Menu {
            active: false,
            cur: MenuId::Main,
            item_on: 0,
            last_on,
            skull: 0,
            skull_count: 10,
            msg: None,
            msg_last_active: false,
            save_enter: false,
            save_slot: 0,
            save_old: String::new(),
            slots: Default::default(),
            slot_ok: [false; 6],
            quick_slot: -1,
            epi: 0,
            quit_timer: -1,
            step: 0,
            mouse_wait: 0,
            button_wait: 0,
            mouse_acc: (0, 0),
            last_buttons: 0,
        }
    }

    fn def(&self, id: MenuId, g: &Game) -> Def {
        let it = |status, name, key: u8| Item { status, name, key };
        match id {
            MenuId::Main => {
                let mut items = vec![it(1, "M_NGAME", b'n'), it(1, "M_OPTION", b'o'), it(1, "M_LOADG", b'l'), it(1, "M_SAVEG", b's')];
                if !g.commercial {
                    items.push(it(1, "M_RDTHIS", b'r'));
                }
                items.push(it(1, "M_QUITG", b'q'));
                Def { items, x: 97, y: if g.commercial { 72 } else { 64 }, prev: None }
            }
            MenuId::Episode => {
                let mut items = vec![it(1, "M_EPI1", b'k'), it(1, "M_EPI2", b't'), it(1, "M_EPI3", b'i')];
                if g.ultimate {
                    items.push(it(1, "M_EPI4", b't'));
                }
                Def { items, x: 48, y: 63, prev: Some(MenuId::Main) }
            }
            MenuId::Skill => Def {
                items: vec![it(1, "M_JKILL", b'i'), it(1, "M_ROUGH", b'h'), it(1, "M_HURT", b'h'), it(1, "M_ULTRA", b'u'), it(1, "M_NMARE", b'n')],
                x: 48,
                y: 63,
                prev: Some(if g.commercial { MenuId::Main } else { MenuId::Episode }),
            },
            MenuId::Options => Def {
                items: vec![
                    it(1, "M_ENDGAM", b'e'),
                    it(1, "M_MESSG", b'm'),
                    it(1, "M_DETAIL", b'g'),
                    it(2, "M_SCRNSZ", b's'),
                    it(-1, "", 0),
                    it(2, "M_MSENS", b'm'),
                    it(-1, "", 0),
                    it(1, "M_SVOL", b's'),
                ],
                x: 60,
                y: 37,
                prev: Some(MenuId::Main),
            },
            MenuId::Sound => Def { items: vec![it(2, "M_SFXVOL", b's'), it(-1, "", 0), it(2, "M_MUSVOL", b'm'), it(-1, "", 0)], x: 80, y: 64, prev: Some(MenuId::Options) },
            MenuId::Load | MenuId::Save => {
                let items = (0..6).map(|i| it(if id == MenuId::Load && !self.slot_ok[i] { 0 } else { 1 }, "", b'1' + i as u8)).collect();
                Def { items, x: 80, y: 54, prev: Some(MenuId::Main) }
            }
            MenuId::Read1 => {
                let (x, y, prev) = if g.commercial {
                    (330, 165, Some(MenuId::Main))
                } else if g.ultimate {
                    (330, 175, None)
                } else {
                    (280, 185, Some(MenuId::Main))
                };
                Def { items: vec![it(1, "", 0)], x, y, prev }
            }
            MenuId::Read2 => Def { items: vec![it(1, "", 0)], x: 330, y: 175, prev: Some(MenuId::Read1) },
        }
    }

    fn setup(&mut self, id: MenuId) {
        self.cur = id;
        self.item_on = self.last_on[id as usize];
    }
    pub fn clear(&mut self, g: &mut Game) {
        self.active = false;
        g.menu_active = false;
    }
    pub fn open(&mut self, g: &mut Game) {
        if self.active {
            return;
        }
        self.active = true;
        g.menu_active = true;
        self.setup(MenuId::Main);
    }
    fn start_msg(&mut self, g: &mut Game, text: String, input: bool, act: QAct) {
        self.msg_last_active = self.active;
        self.msg = Some((text, input, act));
        self.active = true;
        g.menu_active = true;
    }
    fn read_slots(&mut self, g: &Game) {
        for i in 0..6 {
            match crate::game::save::read_description(&g.savedir, i as i32) {
                Some(d) => {
                    self.slots[i] = d;
                    self.slot_ok[i] = true;
                }
                None => {
                    self.slots[i] = "empty slot".into();
                    self.slot_ok[i] = false;
                }
            }
        }
    }

    /// Once per time step (skull animation, quit delay).
    pub fn ticker(&mut self, melting: bool, req: &mut Vec<UiRequest>) {
        self.step += 1;
        if !melting {
            self.skull_count -= 1;
            if self.skull_count <= 0 {
                self.skull ^= 1;
                self.skull_count = 8;
            }
        }
        if self.quit_timer > 0 {
            self.quit_timer -= 1;
            if self.quit_timer == 0 {
                req.push(UiRequest::Quit);
            }
        }
    }

    // ---------------------------------------------------------------- item effects

    fn new_game(&mut self, c: &mut Ctx) {
        if c.g.netgame && !c.g.demo.playback {
            self.start_msg(c.g, c.g.text("note new game in network game"), false, QAct::None);
            return;
        }
        self.setup(if c.g.commercial { MenuId::Skill } else { MenuId::Episode });
    }
    fn load_game(&mut self, c: &mut Ctx) {
        if c.g.netgame {
            self.start_msg(c.g, c.g.text("note load in network game"), false, QAct::None);
            return;
        }
        self.read_slots(c.g);
        self.setup(MenuId::Load);
    }
    fn save_game(&mut self, c: &mut Ctx) {
        if !c.g.usergame {
            self.start_msg(c.g, c.g.text("note save without game"), false, QAct::None);
            return;
        }
        if c.g.gamestate != GameState::Level {
            return;
        }
        self.read_slots(c.g);
        self.setup(MenuId::Save);
    }
    fn quit(&mut self, c: &mut Ctx) {
        let i = c.g.gametic.rem_euclid(8);
        let k = if c.g.commercial { format!("quit Doom II {}", i) } else { format!("quit Doom I {}", i) };
        let t = format!("{}\n\n{}", c.g.text(&k), c.g.text("quit ending"));
        self.start_msg(c.g, t, true, QAct::Quit);
    }
    fn end_game(&mut self, c: &mut Ctx) {
        if !c.g.usergame {
            sound(c.g, sfx::OOF);
            return;
        }
        if c.g.netgame {
            self.start_msg(c.g, c.g.text("note end network game"), false, QAct::None);
            return;
        }
        self.start_msg(c.g, c.g.text("ask end game"), true, QAct::EndGame);
    }
    fn change_messages(&mut self, c: &mut Ctx) {
        c.s.show_messages = 1 - c.s.show_messages;
        let cp = c.g.consoleplayer;
        c.g.players[cp].message = Some(c.g.text(if c.s.show_messages != 0 { "messages on" } else { "messages off" }));
        *c.prio = true;
    }
    fn change_detail(&mut self, c: &mut Ctx) {
        c.s.detaillevel = 1 - c.s.detaillevel;
        let cp = c.g.consoleplayer;
        c.g.players[cp].message = Some(c.g.text(if c.s.detaillevel == 0 { "high detail" } else { "low detail" }));
    }
    fn size_display(&mut self, c: &mut Ctx, more: bool) {
        if more {
            if c.s.screenblocks < 11 {
                c.s.screenblocks += 1;
            }
        } else if c.s.screenblocks > 3 {
            c.s.screenblocks -= 1;
        }
    }
    fn do_save(&mut self, c: &mut Ctx, slot: usize) {
        c.g.savegame_slot = slot as i32;
        c.g.savedescription = self.slots[slot].clone();
        c.g.gameaction = GameAction::SaveGame;
        self.clear(c.g);
        if self.quick_slot == -2 {
            self.quick_slot = slot as i32;
        }
    }
    fn load_select(&mut self, c: &mut Ctx, slot: usize) {
        c.g.loadgame_slot = slot as i32;
        c.g.gameaction = GameAction::LoadGame;
        self.clear(c.g);
    }
    fn quick_save(&mut self, c: &mut Ctx) {
        if !c.g.usergame {
            sound(c.g, sfx::OOF);
            return;
        }
        if c.g.gamestate != GameState::Level {
            return;
        }
        if self.quick_slot < 0 {
            self.open(c.g);
            self.read_slots(c.g);
            self.setup(MenuId::Save);
            self.quick_slot = -2;
            return;
        }
        let t = c.g.text("ask quicksave").replacen("%s", &self.slots[self.quick_slot as usize], 1);
        self.start_msg(c.g, t, true, QAct::QuickSave);
    }
    fn quick_load(&mut self, c: &mut Ctx) {
        if c.g.netgame {
            self.start_msg(c.g, c.g.text("note quickload in network game"), false, QAct::None);
            return;
        }
        if self.quick_slot < 0 {
            self.start_msg(c.g, c.g.text("note no quicksave slot"), false, QAct::None);
            return;
        }
        let t = c.g.text("ask quickload").replacen("%s", &self.slots[self.quick_slot as usize], 1);
        self.start_msg(c.g, t, true, QAct::QuickLoad);
    }

    /// The effect of an item. `more` is for sliders.
    fn routine(&mut self, c: &mut Ctx, choice: usize, more: bool) {
        match self.cur {
            MenuId::Main => {
                let n = if c.g.commercial && choice >= 4 { choice + 1 } else { choice };
                match n {
                    0 => self.new_game(c),
                    1 => self.setup(MenuId::Options),
                    2 => self.load_game(c),
                    3 => self.save_game(c),
                    4 => {
                        self.cur = MenuId::Read1;
                        self.item_on = 0;
                    }
                    _ => self.quit(c),
                }
            }
            MenuId::Episode => {
                if c.g.gamemode == GameMode::Shareware && choice > 0 {
                    self.start_msg(c.g, c.g.text("note shareware"), false, QAct::None);
                    self.cur = MenuId::Read1;
                    self.item_on = 0;
                    return;
                }
                self.epi = choice as i32;
                self.setup(MenuId::Skill);
            }
            MenuId::Skill => {
                if choice == 4 {
                    self.start_msg(c.g, c.g.text("ask nightmare"), true, QAct::Nightmare);
                    return;
                }
                c.g.defer_init_new(choice as i32, self.epi + 1, 1);
                self.clear(c.g);
            }
            MenuId::Options => match choice {
                0 => self.end_game(c),
                1 => self.change_messages(c),
                2 => self.change_detail(c),
                3 => self.size_display(c, more),
                5 => {
                    if more {
                        if c.s.mouse_sensitivity < 9 {
                            c.s.mouse_sensitivity += 1;
                        }
                    } else if c.s.mouse_sensitivity > 0 {
                        c.s.mouse_sensitivity -= 1;
                    }
                }
                7 => self.setup(MenuId::Sound),
                _ => {}
            },
            MenuId::Sound => {
                let v = if choice == 0 { &mut c.g.sound.sfx_volume } else { &mut c.g.sound.music_volume };
                if more {
                    if *v < 15 {
                        *v += 1;
                    }
                } else if *v > 0 {
                    *v -= 1;
                }
                c.s.sfx_volume = c.g.sound.sfx_volume;
                c.s.music_volume = c.g.sound.music_volume;
            }
            MenuId::Load => self.load_select(c, choice),
            MenuId::Save => {
                self.save_enter = true;
                self.save_slot = choice;
                self.save_old = self.slots[choice].clone();
                if self.slots[choice] == "empty slot" {
                    self.slots[choice].clear();
                }
            }
            MenuId::Read1 => {
                if !c.g.commercial && !c.g.ultimate {
                    self.cur = MenuId::Read2;
                    self.item_on = 0;
                } else {
                    self.setup(MenuId::Main);
                }
            }
            MenuId::Read2 => self.setup(MenuId::Main),
        }
    }

    fn answer(&mut self, c: &mut Ctx, act: QAct, key: i32) {
        let yes = key == b'y' as i32;
        match act {
            QAct::Quit if yes => {
                if c.g.netgame {
                    c.req.push(UiRequest::Quit);
                } else {
                    const D1: [usize; 8] = [sfx::PLDETH, sfx::DMPAIN, sfx::POPAIN, sfx::SLOP, sfx::TELEPT, sfx::POSIT1, sfx::POSIT3, sfx::SGTATK];
                    const D2: [usize; 8] = [sfx::VILACT, sfx::GETPOW, sfx::BOSCUB, sfx::SLOP, sfx::SKESWG, sfx::KNTDTH, sfx::BSPACT, sfx::SGTATK];
                    let i = ((c.g.gametic >> 2) & 7) as usize;
                    let s = if c.g.commercial { D2[i] } else { D1[i] };
                    sound(c.g, s);
                    self.quit_timer = 53;
                }
            }
            QAct::EndGame if yes => {
                self.last_on[self.cur as usize] = self.item_on;
                self.clear(c.g);
                c.g.start_title();
            }
            QAct::Nightmare if yes => {
                c.g.defer_init_new(4, self.epi + 1, 1);
                self.clear(c.g);
            }
            QAct::QuickSave if yes => {
                let s = self.quick_slot as usize;
                self.do_save(c, s);
                sound(c.g, sfx::SWTCHX);
            }
            QAct::QuickLoad if yes => {
                let s = self.quick_slot as usize;
                self.load_select(c, s);
                sound(c.g, sfx::SWTCHX);
            }
            _ => {}
        }
    }

    /// Mouse reports in the menu turn into keys (§4.2).
    pub fn mouse_key(&mut self, buttons: i32, dx: i32, dy: i32) -> Option<i32> {
        if !self.active {
            return None;
        }
        let mut key = None;
        if self.step > self.mouse_wait + 5 {
            self.mouse_acc.0 += dx;
            self.mouse_acc.1 += dy;
            if self.mouse_acc.1 > 30 {
                key = Some(KEY_UPARROW);
                self.mouse_acc.1 = 0;
                self.mouse_wait = self.step;
            } else if self.mouse_acc.1 < -30 {
                key = Some(KEY_DOWNARROW);
                self.mouse_acc.1 = 0;
                self.mouse_wait = self.step;
            }
            if self.mouse_acc.0 > 30 {
                key = Some(KEY_RIGHTARROW);
                self.mouse_acc.0 = 0;
                self.mouse_wait = self.step;
            } else if self.mouse_acc.0 < -30 {
                key = Some(KEY_LEFTARROW);
                self.mouse_acc.0 = 0;
                self.mouse_wait = self.step;
            }
        }
        let newb = buttons & !self.last_buttons;
        self.last_buttons = buttons;
        if self.step > self.button_wait + 15 {
            if newb & 1 != 0 {
                key = Some(KEY_ENTER);
                self.button_wait = self.step;
            }
            if newb & 2 != 0 {
                key = Some(KEY_BACKSPACE);
                self.button_wait = self.step;
            }
        }
        key
    }

    /// The menu's part of the responder (chapter 01 §2.2 step 1).
    pub fn responder(&mut self, c: &mut Ctx, ch: i32) -> bool {
        // typing a description
        if self.save_enter {
            let s = self.save_slot;
            match ch {
                KEY_BACKSPACE => {
                    self.slots[s].pop();
                }
                KEY_ESCAPE => {
                    self.save_enter = false;
                    self.slots[s] = self.save_old.clone();
                }
                KEY_ENTER => {
                    self.save_enter = false;
                    if !self.slots[s].is_empty() {
                        self.do_save(c, s);
                    }
                }
                _ => {
                    let up = (ch as u8).to_ascii_uppercase();
                    if (0..128).contains(&ch) && (32..=95).contains(&up) {
                        let f = super::gfx::Font::load(c.g);
                        if self.slots[s].len() < 23 && f.width(c.g, &self.slots[s]) < 176 {
                            self.slots[s].push(up as char);
                        }
                    }
                }
            }
            return true;
        }
        // a note or question
        if let Some((_, input, act)) = self.msg.clone() {
            if input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            self.active = self.msg_last_active;
            self.msg = None;
            self.answer(c, act, ch);
            self.clear(c.g);
            if self.quit_timer < 0 {
                sound(c.g, sfx::SWTCHX);
            }
            return true;
        }
        if !self.active {
            match ch {
                KEY_MINUS | KEY_EQUALS => {
                    if c.automap || c.chat {
                        return false;
                    }
                    if c.view >= 2 && c.g.gamestate == GameState::Level {
                        c.req.push(if ch == KEY_MINUS { UiRequest::ZoomOut } else { UiRequest::ZoomIn });
                        return true;
                    }
                    self.size_display(c, ch == KEY_EQUALS);
                    sound(c.g, sfx::STNMOV);
                    return true;
                }
                KEY_F1 => {
                    self.open(c.g);
                    self.cur = MenuId::Read1;
                    self.item_on = 0;
                    sound(c.g, sfx::SWTCHN);
                    return true;
                }
                KEY_F2 => {
                    self.open(c.g);
                    sound(c.g, sfx::SWTCHN);
                    self.save_game(c);
                    return true;
                }
                KEY_F3 => {
                    self.open(c.g);
                    sound(c.g, sfx::SWTCHN);
                    self.load_game(c);
                    return true;
                }
                KEY_F4 => {
                    self.open(c.g);
                    self.cur = MenuId::Sound;
                    self.item_on = 0;
                    sound(c.g, sfx::SWTCHN);
                    return true;
                }
                KEY_F5 => {
                    self.change_detail(c);
                    sound(c.g, sfx::SWTCHN);
                    return true;
                }
                KEY_F6 => {
                    sound(c.g, sfx::SWTCHN);
                    self.quick_save(c);
                    return true;
                }
                KEY_F7 => {
                    sound(c.g, sfx::SWTCHN);
                    self.end_game(c);
                    return true;
                }
                KEY_F8 => {
                    self.change_messages(c);
                    sound(c.g, sfx::SWTCHN);
                    return true;
                }
                KEY_F9 => {
                    sound(c.g, sfx::SWTCHN);
                    self.quick_load(c);
                    return true;
                }
                KEY_F10 => {
                    sound(c.g, sfx::SWTCHN);
                    self.quit(c);
                    return true;
                }
                KEY_F11 => {
                    c.s.usegamma = (c.s.usegamma + 1) % 5;
                    let cp = c.g.consoleplayer;
                    c.g.players[cp].message = Some(c.g.text(&format!("gamma {}", c.s.usegamma)));
                    return true;
                }
                KEY_ESCAPE => {
                    self.open(c.g);
                    sound(c.g, sfx::SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }
        let d = self.def(self.cur, c.g);
        let n = d.items.len();
        match ch {
            KEY_DOWNARROW => {
                loop {
                    self.item_on = if self.item_on + 1 > n - 1 { 0 } else { self.item_on + 1 };
                    sound(c.g, sfx::PSTOP);
                    if d.items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.item_on = if self.item_on == 0 { n - 1 } else { self.item_on - 1 };
                    sound(c.g, sfx::PSTOP);
                    if d.items[self.item_on].status != -1 {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                if d.items[self.item_on].status == 2 {
                    sound(c.g, sfx::STNMOV);
                    let i = self.item_on;
                    self.routine(c, i, ch == KEY_RIGHTARROW);
                }
                true
            }
            KEY_ENTER => {
                let st = d.items[self.item_on].status;
                if st > 0 {
                    self.last_on[self.cur as usize] = self.item_on;
                    let i = self.item_on;
                    if st == 2 {
                        self.routine(c, i, true);
                        sound(c.g, sfx::STNMOV);
                    } else {
                        self.routine(c, i, false);
                        sound(c.g, sfx::PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                self.last_on[self.cur as usize] = self.item_on;
                self.clear(c.g);
                sound(c.g, sfx::SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                self.last_on[self.cur as usize] = self.item_on;
                if let Some(p) = d.prev {
                    self.setup(p);
                    sound(c.g, sfx::SWTCHN);
                }
                true
            }
            _ => {
                let k = ch as u8;
                if !(0..256).contains(&ch) {
                    return false;
                }
                for i in (self.item_on + 1..n).chain(0..=self.item_on) {
                    if d.items[i].key == k && d.items[i].key != 0 {
                        self.item_on = i;
                        sound(c.g, sfx::PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    // ---------------------------------------------------------------- drawing

    fn slider(cv: &mut Canvas, g: &Game, x: i32, y: i32, n: i32, v: i32) {
        cv.named(g, x, y, "M_THERML");
        for k in 0..n {
            cv.named(g, x + 8 + 8 * k, y, "M_THERMM");
        }
        cv.named(g, x + 8 + 8 * n, y, "M_THERMR");
        cv.named(g, x + 8 + 8 * v, y, "M_THERMO");
    }

    pub fn draw(&self, cv: &mut Canvas, g: &Game, s: &Settings, font: &Font) {
        if let Some((text, _, _)) = &self.msg {
            let lines: Vec<&str> = text.split('\n').collect();
            let mut y = 100 - (lines.len() as i32 * font.height) / 2;
            for l in lines {
                let x = 160 - font.width(g, l) / 2;
                font.text(g, cv, x, y, l, 12);
                y += font.height;
            }
            return;
        }
        if !self.active {
            return;
        }
        let d = self.def(self.cur, g);
        match self.cur {
            MenuId::Main => cv.named(g, 94, 2, "M_DOOM"),
            MenuId::Episode => cv.named(g, 54, 38, "M_EPISOD"),
            MenuId::Skill => {
                cv.named(g, 96, 14, "M_NEWG");
                cv.named(g, 54, 38, "M_SKILL");
            }
            MenuId::Options => {
                cv.named(g, 108, 15, "M_OPTTTL");
                cv.named(g, 180, 53, if s.show_messages != 0 { "M_MSGON" } else { "M_MSGOFF" });
                cv.named(g, 235, 69, if s.detaillevel == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                Self::slider(cv, g, 60, 101, 9, s.screenblocks - 3);
                Self::slider(cv, g, 60, 133, 10, s.mouse_sensitivity);
            }
            MenuId::Sound => {
                cv.named(g, 60, 38, "M_SVOL");
                Self::slider(cv, g, 80, 80, 16, g.sound.sfx_volume);
                Self::slider(cv, g, 80, 112, 16, g.sound.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                cv.named(g, 72, 28, if self.cur == MenuId::Load { "M_LOADG" } else { "M_SAVEG" });
                for i in 0..6 {
                    let y = 54 + 16 * i;
                    cv.named(g, 72, y + 7, "M_LSLEFT");
                    for k in 0..24 {
                        cv.named(g, 80 + 8 * k, y + 7, "M_LSCNTR");
                    }
                    cv.named(g, 272, y + 7, "M_LSRGHT");
                    font.text(g, cv, 80, y, &self.slots[i as usize], 12);
                }
                if self.save_enter {
                    let s = self.save_slot;
                    let w = font.width(g, &self.slots[s]);
                    font.text(g, cv, 80 + w, 54 + 16 * s as i32, "_", 12);
                }
            }
            MenuId::Read1 => {
                let page = if g.commercial {
                    "HELP"
                } else if g.ultimate {
                    "HELP1"
                } else {
                    "HELP2"
                };
                cv.named(g, 0, 0, page);
            }
            MenuId::Read2 => cv.named(g, 0, 0, "HELP1"),
        }
        for (i, it) in d.items.iter().enumerate() {
            if !it.name.is_empty() {
                cv.named(g, d.x, d.y + 16 * i as i32, it.name);
            }
        }
        let sk = if self.skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        cv.named(g, d.x - 32, d.y - 5 + 16 * self.item_on as i32, sk);
    }
}
