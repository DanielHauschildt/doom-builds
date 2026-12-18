// Menus, notes and questions, function keys and help pages (chapter 10 §4).
use crate::frontend::*;
use crate::game::*;
use crate::tables::sfx;
use crate::ui::Ui;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId { Main, Episode, Skill, Options, Sound, Load, Save, Read1, Read2 }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind { Empty, Normal, Slider }

#[derive(Clone, Copy)]
struct Item { kind: Kind, name: &'static str, key: u8, action: Act }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Act { None, NewGame, Options, Load, Save, ReadThis, Quit, Episode(i32), Skill(i32), EndGame, Messages, Detail, ScreenSize, MouseSens, SoundMenu, SfxVol, MusVol, LoadSlot(i32), SaveSlot(i32), ReadThis2, FinishRead }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Routine { None, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

struct MenuDef { items: Vec<Item>, prev: Option<MenuId>, x: i32, y: i32, last_on: usize }

pub struct Menu {
    menus: Vec<MenuDef>,
    cur: MenuId,
    item_on: usize,
    which_skull: usize,
    skull_counter: i32,
    msg: Option<(String, bool, Routine)>,
    msg_last_menu_active: bool,
    epi: i32,
    pending_skill: i32,
    save_strings: [String; 6],
    save_ok: [bool; 6],
    save_entering: bool,
    save_slot: usize,
    save_old: String,
    quicksave_slot: i32,
    pub screenblocks: i32,
    pub detail: i32,
    pub mouse_sens: i32,
    quit_at: Option<std::time::Instant>,
    settings_dirty: bool,
}

fn it(kind: Kind, name: &'static str, key: u8, action: Act) -> Item { Item { kind, name, key, action } }

impl Menu {
    pub fn new(g: &Game) -> Menu {
        use Kind::*;
        let mut main = vec![
            it(Normal, "M_NGAME", b'n', Act::NewGame),
            it(Normal, "M_OPTION", b'o', Act::Options),
            it(Normal, "M_LOADG", b'l', Act::Load),
            it(Normal, "M_SAVEG", b's', Act::Save),
            it(Normal, "M_RDTHIS", b'r', Act::ReadThis),
            it(Normal, "M_QUITG", b'q', Act::Quit),
        ];
        let mut main_y = 64;
        if g.is_commercial() {
            main.remove(4);
            main_y += 8;
        }
        let mut epis = vec![it(Normal, "M_EPI1", b'k', Act::Episode(0)), it(Normal, "M_EPI2", b't', Act::Episode(1)), it(Normal, "M_EPI3", b'i', Act::Episode(2))];
        if g.version >= Version::Ultimate && !g.is_commercial() {
            epis.push(it(Normal, "M_EPI4", b't', Act::Episode(3)));
        }
        let skills = vec![
            it(Normal, "M_JKILL", b'i', Act::Skill(0)),
            it(Normal, "M_ROUGH", b'h', Act::Skill(1)),
            it(Normal, "M_HURT", b'h', Act::Skill(2)),
            it(Normal, "M_ULTRA", b'u', Act::Skill(3)),
            it(Normal, "M_NMARE", b'n', Act::Skill(4)),
        ];
        let options = vec![
            it(Normal, "M_ENDGAM", b'e', Act::EndGame),
            it(Normal, "M_MESSG", b'm', Act::Messages),
            it(Normal, "M_DETAIL", b'g', Act::Detail),
            it(Slider, "M_SCRNSZ", b's', Act::ScreenSize),
            it(Empty, "", 0, Act::None),
            it(Slider, "M_MSENS", b'm', Act::MouseSens),
            it(Empty, "", 0, Act::None),
            it(Normal, "M_SVOL", b's', Act::SoundMenu),
        ];
        let sound = vec![it(Slider, "M_SFXVOL", b's', Act::SfxVol), it(Empty, "", 0, Act::None), it(Slider, "M_MUSVOL", b'm', Act::MusVol), it(Empty, "", 0, Act::None)];
        let load: Vec<Item> = (0..6).map(|i| it(Normal, "", b'1' + i as u8, Act::LoadSlot(i))).collect();
        let save: Vec<Item> = (0..6).map(|i| it(Normal, "", b'1' + i as u8, Act::SaveSlot(i))).collect();
        let read1 = vec![it(Normal, "", 0, Act::ReadThis2)];
        let read2 = vec![it(Normal, "", 0, Act::FinishRead)];
        let skill_prev = if g.is_commercial() { MenuId::Main } else { MenuId::Episode };
        let menus = vec![
            MenuDef { items: main, prev: None, x: 97, y: main_y, last_on: 0 },
            MenuDef { items: epis, prev: Some(MenuId::Main), x: 48, y: 63, last_on: 0 },
            MenuDef { items: skills, prev: Some(skill_prev), x: 48, y: 63, last_on: 2 },
            MenuDef { items: options, prev: Some(MenuId::Main), x: 60, y: 37, last_on: 0 },
            MenuDef { items: sound, prev: Some(MenuId::Options), x: 80, y: 64, last_on: 0 },
            MenuDef { items: load, prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 },
            MenuDef { items: save, prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 },
            MenuDef { items: read1, prev: Some(MenuId::Main), x: 280, y: 185, last_on: 0 },
            MenuDef { items: read2, prev: Some(MenuId::Read1), x: 330, y: 175, last_on: 0 },
        ];
        Menu {
            menus,
            cur: MenuId::Main,
            item_on: 0,
            which_skull: 0,
            skull_counter: 10,
            msg: None,
            msg_last_menu_active: false,
            epi: 0,
            pending_skill: 2,
            save_strings: Default::default(),
            save_ok: [false; 6],
            save_entering: false,
            save_slot: 0,
            save_old: String::new(),
            quicksave_slot: -1,
            screenblocks: 9,
            detail: 0,
            mouse_sens: 5,
            quit_at: None,
            settings_dirty: true,
        }
    }

    fn def(&self, id: MenuId) -> &MenuDef { &self.menus[id as usize] }
    fn defm(&mut self, id: MenuId) -> &mut MenuDef { &mut self.menus[id as usize] }

    fn setup(&mut self, id: MenuId) {
        self.cur = id;
        self.item_on = self.def(id).last_on;
    }

    pub fn start_control_panel(&mut self, g: &mut Game) {
        if g.menuactive {
            return;
        }
        g.menuactive = true;
        self.cur = MenuId::Main;
        self.item_on = self.def(MenuId::Main).last_on;
    }

    fn clear(&mut self, g: &mut Game) { g.menuactive = false; }

    fn start_message(&mut self, g: &mut Game, text: String, needs_input: bool, routine: Routine) {
        self.msg_last_menu_active = g.menuactive;
        self.msg = Some((text, needs_input, routine));
        g.menuactive = true;
    }

    fn snd(g: &mut Game, s: i32) { g.start_sound(SoundOrigin::None, s); }

    pub fn ticker(&mut self) {
        self.skull_counter -= 1;
        if self.skull_counter <= 0 {
            self.which_skull ^= 1;
            self.skull_counter = 8;
        }
    }

    /// Settings that the menu changed and that other parts must see.
    pub fn apply_settings(&mut self, g: &mut Game, ui: &mut Ui) {
        if let Some(t) = self.quit_at {
            if std::time::Instant::now() >= t {
                g.quit = Some(0);
            }
        }
        if self.settings_dirty {
            self.settings_dirty = false;
            ui.setblocks = self.screenblocks;
            ui.setdetail = self.detail;
            ui.setsizeneeded = true;
        }
    }

    fn own_game(g: &Game) -> bool { g.usergame }

    fn read_save_strings(&mut self, g: &Game) {
        for i in 0..6 {
            let path = std::path::Path::new(&g.savedir).join(format!("doomsav{}.dsg", i));
            match std::fs::read(&path) {
                Ok(d) if d.len() >= 24 => {
                    let end = d[..24].iter().position(|&b| b == 0).unwrap_or(24);
                    self.save_strings[i] = String::from_utf8_lossy(&d[..end]).to_string();
                    self.save_ok[i] = true;
                }
                _ => {
                    self.save_strings[i] = "empty slot".to_string();
                    self.save_ok[i] = false;
                }
            }
        }
    }

    fn quit_question(&mut self, g: &mut Game) {
        let n = g.gametic.rem_euclid(8);
        let key = if g.is_commercial() { format!("quit Doom II {}", n) } else { format!("quit Doom I {}", n) };
        let t = format!("{}\n\n{}", g.text(&key), g.text("quit ending"));
        self.start_message(g, t, true, Routine::Quit);
    }

    fn do_action(&mut self, g: &mut Game, ui: &mut Ui, a: Act, dir: i32) {
        match a {
            Act::None => {}
            Act::NewGame => {
                if g.netgame && !g.demoplayback {
                    let t = g.text("note new game in network game");
                    self.start_message(g, t, false, Routine::None);
                } else if g.is_commercial() {
                    self.setup(MenuId::Skill);
                } else {
                    self.setup(MenuId::Episode);
                }
            }
            Act::Options => self.setup(MenuId::Options),
            Act::Load => {
                if g.netgame {
                    let t = g.text("note load in network game");
                    self.start_message(g, t, false, Routine::None);
                } else {
                    self.setup(MenuId::Load);
                    self.read_save_strings(g);
                }
            }
            Act::Save => {
                if !Self::own_game(g) {
                    let t = g.text("note save without game");
                    self.start_message(g, t, false, Routine::None);
                } else if g.gamestate == GameState::Level {
                    self.setup(MenuId::Save);
                    self.read_save_strings(g);
                }
            }
            // §4.6: from Ultimate Doom on there is only the second page
            Act::ReadThis => self.setup(if g.version >= Version::Ultimate { MenuId::Read2 } else { MenuId::Read1 }),
            // Doom II has a single page (the first): Enter goes back to the main menu
            Act::ReadThis2 => self.setup(if g.is_commercial() { MenuId::Main } else { MenuId::Read2 }),
            Act::FinishRead => self.setup(MenuId::Main),
            Act::Quit => self.quit_question(g),
            Act::Episode(e) => {
                if g.gamemode == GameMode::Shareware && e != 0 {
                    let t = g.text("note shareware");
                    self.start_message(g, t, false, Routine::None);
                    self.setup(MenuId::Read1);
                } else {
                    self.epi = e;
                    self.setup(MenuId::Skill);
                }
            }
            Act::Skill(s) => {
                if s == 4 {
                    self.pending_skill = s;
                    let t = g.text("ask nightmare");
                    self.start_message(g, t, true, Routine::Nightmare);
                } else {
                    g.defer_init_new(s, self.epi + 1, 1);
                    self.clear(g);
                }
            }
            Act::EndGame => {
                if !Self::own_game(g) {
                    Self::snd(g, sfx::OOF);
                } else if g.netgame {
                    let t = g.text("note end network game");
                    self.start_message(g, t, false, Routine::None);
                } else {
                    let t = g.text("ask end game");
                    self.start_message(g, t, true, Routine::EndGame);
                }
            }
            Act::Messages => {
                g.hu.show_messages = !g.hu.show_messages;
                let cp = g.consoleplayer;
                g.players[cp].message = Some(if g.hu.show_messages { g.text("messages on") } else { g.text("messages off") });
                g.hu.dontfuckwithme = true;
            }
            Act::Detail => {
                self.detail = 1 - self.detail;
                self.settings_dirty = true;
                let cp = g.consoleplayer;
                g.players[cp].message = Some(if self.detail == 0 { g.text("high detail") } else { g.text("low detail") });
            }
            Act::ScreenSize => {
                if dir == 0 {
                    if self.screenblocks > 3 {
                        self.screenblocks -= 1;
                    }
                } else if self.screenblocks < 11 {
                    self.screenblocks += 1;
                }
                self.settings_dirty = true;
            }
            Act::MouseSens => {
                if dir == 0 {
                    if self.mouse_sens > 0 {
                        self.mouse_sens -= 1;
                    }
                } else if self.mouse_sens < 9 {
                    self.mouse_sens += 1;
                }
            }
            Act::SoundMenu => self.setup(MenuId::Sound),
            Act::SfxVol => {
                if dir == 0 {
                    if g.snd.sfx_volume > 0 {
                        g.snd.sfx_volume -= 1;
                    }
                } else if g.snd.sfx_volume < 15 {
                    g.snd.sfx_volume += 1;
                }
            }
            Act::MusVol => {
                let mut v = g.snd.music_volume;
                if dir == 0 {
                    if v > 0 {
                        v -= 1;
                    }
                } else if v < 15 {
                    v += 1;
                }
                g.set_music_volume(v);
            }
            Act::LoadSlot(i) => {
                if self.save_ok[i as usize] {
                    g.pending_load_slot = i;
                    g.gameaction = GameAction::LoadGame;
                    self.clear(g);
                }
            }
            Act::SaveSlot(i) => {
                self.save_entering = true;
                self.save_slot = i as usize;
                self.save_old = self.save_strings[i as usize].clone();
                if self.save_strings[i as usize] == "empty slot" {
                    self.save_strings[i as usize].clear();
                }
            }
        }
        let _ = ui;
    }

    fn do_save(&mut self, g: &mut Game, slot: usize) {
        g.savegameslot = slot as i32;
        g.savedescription = self.save_strings[slot].clone();
        g.sendsave = true;
        self.clear(g);
        if self.quicksave_slot == -2 {
            self.quicksave_slot = slot as i32;
        }
    }

    fn quick_save(&mut self, g: &mut Game) {
        if !Self::own_game(g) {
            Self::snd(g, sfx::OOF);
            return;
        }
        if g.gamestate != GameState::Level {
            return;
        }
        if self.quicksave_slot < 0 {
            self.start_control_panel(g);
            self.read_save_strings(g);
            self.setup(MenuId::Save);
            self.quicksave_slot = -2;
            return;
        }
        let t = g.text("ask quicksave").replacen("%s", &self.save_strings[self.quicksave_slot as usize], 1);
        self.start_message(g, t, true, Routine::QuickSave);
    }

    fn quick_load(&mut self, g: &mut Game) {
        if g.netgame {
            let t = g.text("note quickload in network game");
            self.start_message(g, t, false, Routine::None);
            return;
        }
        if self.quicksave_slot < 0 {
            let t = g.text("note no quicksave slot");
            self.start_message(g, t, false, Routine::None);
            return;
        }
        let t = g.text("ask quickload").replacen("%s", &self.save_strings[self.quicksave_slot as usize], 1);
        self.start_message(g, t, true, Routine::QuickLoad);
    }

    fn message_answer(&mut self, g: &mut Game, routine: Routine, yes: bool) {
        match routine {
            Routine::None => {}
            Routine::Nightmare => {
                if yes {
                    g.defer_init_new(4, self.epi + 1, 1);
                }
            }
            Routine::EndGame => {
                if yes {
                    self.defm(self.cur).last_on = self.item_on;
                    g.start_title();
                }
            }
            Routine::Quit => {
                if yes {
                    if g.netgame {
                        g.quit = Some(0);
                    } else {
                        const D1: [i32; 8] = [sfx::PLDETH, sfx::DMPAIN, sfx::POPAIN, sfx::SLOP, sfx::TELEPT, sfx::POSIT1, sfx::POSIT3, sfx::SGTATK];
                        const D2: [i32; 8] = [sfx::VILACT, sfx::GETPOW, sfx::BOSCUB, sfx::SLOP, sfx::SKESWG, sfx::KNTDTH, sfx::BSPACT, sfx::SGTATK];
                        let n = ((g.gametic >> 2) & 7) as usize;
                        let s = if g.is_commercial() { D2[n] } else { D1[n] };
                        Self::snd(g, s);
                        self.quit_at = Some(std::time::Instant::now() + std::time::Duration::from_millis(1500));
                    }
                }
            }
            Routine::QuickSave => {
                if yes {
                    let s = self.quicksave_slot as usize;
                    self.do_save(g, s);
                    Self::snd(g, sfx::SWTCHX);
                }
            }
            Routine::QuickLoad => {
                if yes {
                    g.pending_load_slot = self.quicksave_slot;
                    g.gameaction = GameAction::LoadGame;
                    Self::snd(g, sfx::SWTCHX);
                }
            }
        }
    }

    /// M_Responder. Returns true if the report was used up.
    pub fn responder(&mut self, g: &mut Game, ui: &mut Ui, ev: Ev) -> bool {
        let Ev::KeyDown(key) = ev else { return false };
        // typing a description
        if self.save_entering {
            let s = self.save_slot;
            match key {
                KEY_BACKSPACE => {
                    self.save_strings[s].pop();
                }
                KEY_ESCAPE => {
                    self.save_entering = false;
                    self.save_strings[s] = self.save_old.clone();
                }
                KEY_ENTER => {
                    self.save_entering = false;
                    if !self.save_strings[s].is_empty() {
                        self.do_save(g, s);
                    }
                }
                _ => {
                    let c = (key as u8 as char).to_ascii_uppercase();
                    if (0x20..=0x5f).contains(&(c as u32)) && key < 128 && self.save_strings[s].len() < 23 {
                        let w = ui.text_width(g, &self.save_strings[s]);
                        if w < 176 {
                            self.save_strings[s].push(c);
                        }
                    }
                }
            }
            return true;
        }
        // notes and questions
        if let Some((_, needs, routine)) = self.msg.clone() {
            if needs && !(key == ' ' as i32 || key == 'n' as i32 || key == 'y' as i32 || key == KEY_ESCAPE) {
                return false;
            }
            g.menuactive = self.msg_last_menu_active;
            self.msg = None;
            self.message_answer(g, routine, key == 'y' as i32);
            g.menuactive = false;
            Self::snd(g, sfx::SWTCHX);
            return true;
        }
        if !g.menuactive {
            if key == '-' as i32 || key == '=' as i32 {
                if g.automapactive || g.hu.chat_on {
                    return false;
                }
                if key == '-' as i32 {
                    if self.screenblocks > 3 {
                        self.screenblocks -= 1;
                    }
                } else if self.screenblocks < 11 {
                    self.screenblocks += 1;
                }
                self.settings_dirty = true;
                Self::snd(g, sfx::STNMOV);
                return true;
            }
            match key {
                k if k == key_f(1) => {
                    self.start_control_panel(g);
                    if g.version >= Version::Ultimate {
                        self.setup(MenuId::Read2);
                    } else {
                        self.setup(MenuId::Read1);
                    }
                    Self::snd(g, sfx::SWTCHN);
                    return true;
                }
                k if k == key_f(2) => {
                    self.start_control_panel(g);
                    Self::snd(g, sfx::SWTCHN);
                    self.do_action(g, ui, Act::Save, 0);
                    return true;
                }
                k if k == key_f(3) => {
                    self.start_control_panel(g);
                    Self::snd(g, sfx::SWTCHN);
                    self.do_action(g, ui, Act::Load, 0);
                    return true;
                }
                k if k == key_f(4) => {
                    self.start_control_panel(g);
                    self.cur = MenuId::Sound;
                    self.item_on = 0;
                    Self::snd(g, sfx::SWTCHN);
                    return true;
                }
                k if k == key_f(5) => {
                    self.do_action(g, ui, Act::Detail, 0);
                    Self::snd(g, sfx::SWTCHN);
                    return true;
                }
                k if k == key_f(6) => {
                    Self::snd(g, sfx::SWTCHN);
                    self.quick_save(g);
                    return true;
                }
                k if k == key_f(7) => {
                    Self::snd(g, sfx::SWTCHN);
                    self.do_action(g, ui, Act::EndGame, 0);
                    return true;
                }
                k if k == key_f(8) => {
                    self.do_action(g, ui, Act::Messages, 0);
                    Self::snd(g, sfx::SWTCHN);
                    return true;
                }
                k if k == key_f(9) => {
                    Self::snd(g, sfx::SWTCHN);
                    self.quick_load(g);
                    return true;
                }
                k if k == key_f(10) => {
                    Self::snd(g, sfx::SWTCHN);
                    self.quit_question(g);
                    return true;
                }
                k if k == key_f(11) => {
                    ui.gamma = (ui.gamma + 1) % 5;
                    let cp = g.consoleplayer;
                    g.players[cp].message = Some(g.text(&format!("gamma {}", ui.gamma)));
                    ui.cur_palette = 0;
                    return true;
                }
                KEY_ESCAPE => {
                    self.start_control_panel(g);
                    Self::snd(g, sfx::SWTCHN);
                    return true;
                }
                _ => return false,
            }
        }
        // in a menu
        let n = self.def(self.cur).items.len();
        match key {
            KEY_DOWNARROW => {
                loop {
                    self.item_on = if self.item_on + 1 > n - 1 { 0 } else { self.item_on + 1 };
                    Self::snd(g, sfx::PSTOP);
                    if self.def(self.cur).items[self.item_on].kind != Kind::Empty {
                        break;
                    }
                }
                true
            }
            KEY_UPARROW => {
                loop {
                    self.item_on = if self.item_on == 0 { n - 1 } else { self.item_on - 1 };
                    Self::snd(g, sfx::PSTOP);
                    if self.def(self.cur).items[self.item_on].kind != Kind::Empty {
                        break;
                    }
                }
                true
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let item = self.def(self.cur).items[self.item_on];
                if item.kind == Kind::Slider {
                    Self::snd(g, sfx::STNMOV);
                    self.do_action(g, ui, item.action, if key == KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let item = self.def(self.cur).items[self.item_on];
                if item.kind != Kind::Empty {
                    let cur = self.cur;
                    self.defm(cur).last_on = self.item_on;
                    if item.kind == Kind::Slider {
                        self.do_action(g, ui, item.action, 1);
                        Self::snd(g, sfx::STNMOV);
                    } else {
                        if let Act::LoadSlot(i) = item.action {
                            if !self.save_ok[i as usize] {
                                return true;
                            }
                        }
                        self.do_action(g, ui, item.action, 1);
                        Self::snd(g, sfx::PISTOL);
                    }
                }
                true
            }
            KEY_ESCAPE => {
                let cur = self.cur;
                self.defm(cur).last_on = self.item_on;
                self.clear(g);
                Self::snd(g, sfx::SWTCHX);
                true
            }
            KEY_BACKSPACE => {
                let cur = self.cur;
                self.defm(cur).last_on = self.item_on;
                if let Some(p) = self.def(cur).prev {
                    let ultimate_f1 = cur == MenuId::Read2 && (g.version >= Version::Ultimate || g.is_commercial());
                    if !ultimate_f1 {
                        self.cur = p;
                        self.item_on = self.def(p).last_on;
                        Self::snd(g, sfx::SWTCHN);
                    }
                }
                true
            }
            _ => {
                let c = (key & 0xff) as u8;
                let items = &self.def(self.cur).items;
                for i in (self.item_on + 1)..n {
                    if items[i].key == c && c != 0 {
                        self.item_on = i;
                        Self::snd(g, sfx::PSTOP);
                        return true;
                    }
                }
                for i in 0..=self.item_on {
                    if items[i].key == c && c != 0 {
                        self.item_on = i;
                        Self::snd(g, sfx::PSTOP);
                        return true;
                    }
                }
                false
            }
        }
    }

    fn thermo(ui: &mut Ui, g: &Game, x: i32, y: i32, n: i32, v: i32) {
        ui.draw(g, "M_THERML", x, y);
        for k in 0..n {
            ui.draw(g, "M_THERMM", x + 8 + 8 * k, y);
        }
        ui.draw(g, "M_THERMR", x + 8 + 8 * n, y);
        ui.draw(g, "M_THERMO", x + 8 + 8 * v, y);
    }

    fn write_text(ui: &mut Ui, g: &Game, x0: i32, y0: i32, s: &str) {
        let mut cx = x0;
        let mut cy = y0;
        for c in s.chars() {
            if c == '\n' {
                cx = x0;
                cy += 12;
                continue;
            }
            let u = c.to_ascii_uppercase() as u32;
            if !(33..=95).contains(&u) {
                cx += 4;
                continue;
            }
            let n = format!("STCFN{:03}", u);
            let w = ui.width_of(g, &n);
            if cx + w > 320 {
                break;
            }
            ui.draw(g, &n, cx, cy);
            cx += w;
        }
    }

    pub fn drawer(&mut self, ui: &mut Ui, g: &mut Game) {
        if let Some((text, _, _)) = &self.msg {
            let lines: Vec<&str> = text.split('\n').collect();
            let fh = ui.fonth;
            let mut y = 100 - (lines.len() as i32 * fh) / 2;
            for l in lines {
                let x = 160 - ui.text_width(g, l) / 2;
                Self::write_text(ui, g, x, y, l);
                y += fh;
            }
            return;
        }
        if !g.menuactive {
            return;
        }
        let cur = self.cur;
        match cur {
            MenuId::Main => ui.draw(g, "M_DOOM", 94, 2),
            MenuId::Episode => ui.draw(g, "M_EPISOD", 54, 38),
            MenuId::Skill => {
                ui.draw(g, "M_NEWG", 96, 14);
                ui.draw(g, "M_SKILL", 54, 38);
            }
            MenuId::Options => {
                ui.draw(g, "M_OPTTTL", 108, 15);
                ui.draw(g, if self.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" }, 60 + 175, 37 + 16 * 2);
                ui.draw(g, if g.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" }, 60 + 120, 37 + 16);
                Self::thermo(ui, g, 60, 37 + 16 * 6, 10, self.mouse_sens);
                Self::thermo(ui, g, 60, 37 + 16 * 4, 9, self.screenblocks - 3);
            }
            MenuId::Sound => {
                ui.draw(g, "M_SVOL", 60, 38);
                Self::thermo(ui, g, 80, 64 + 16, 16, g.snd.sfx_volume);
                Self::thermo(ui, g, 80, 64 + 16 * 3, 16, g.snd.music_volume);
            }
            MenuId::Load | MenuId::Save => {
                ui.draw(g, if cur == MenuId::Load { "M_LOADG" } else { "M_SAVEG" }, 72, 28);
                for i in 0..6 {
                    let y = 54 + 16 * i as i32;
                    ui.draw(g, "M_LSLEFT", 72, y + 7);
                    for k in 0..24 {
                        ui.draw(g, "M_LSCNTR", 80 + 8 * k, y + 7);
                    }
                    ui.draw(g, "M_LSRGHT", 272, y + 7);
                    let s = self.save_strings[i].clone();
                    Self::write_text(ui, g, 80, y, &s);
                }
                if cur == MenuId::Save && self.save_entering {
                    let s = self.save_strings[self.save_slot].clone();
                    let w = ui.text_width(g, &s);
                    Self::write_text(ui, g, 80 + w, 54 + 16 * self.save_slot as i32, "_");
                }
            }
            MenuId::Read1 | MenuId::Read2 => {
                ui.inhelpscreens = true;
                let (page, sx, sy) = if g.is_commercial() {
                    // Doom II: first page; Final Doom by F1: second page
                    if cur == MenuId::Read1 { ("HELP", 298, 160) } else { ("HELP", 298, 170) }
                } else if g.version >= Version::Ultimate {
                    ("HELP1", 298, 170)
                } else if cur == MenuId::Read1 {
                    ("HELP2", 248, 180)
                } else {
                    ("HELP1", 298, 170)
                };
                ui.draw(g, page, 0, 0);
                let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
                ui.draw(g, skull, sx, sy);
                return;
            }
        }
        let d = self.def(cur);
        let (x, y0) = (d.x, d.y);
        let names: Vec<&'static str> = d.items.iter().map(|i| i.name).collect();
        let mut y = y0;
        for n in names {
            if !n.is_empty() && ui.lump(g, n).is_some() {
                ui.draw(g, n, x, y);
            }
            y += 16;
        }
        let skull = if self.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        ui.draw(g, skull, x - 32, y0 - 5 + self.item_on as i32 * 16);
    }
}
