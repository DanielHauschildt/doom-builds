// Menus (m_menu.c), spec ch10 §10.4
use crate::defs::*;
use crate::game::*;
use crate::info::*;

pub const KEY_ENTER: i32 = 13;
pub const KEY_ESCAPE: i32 = 27;
pub const KEY_BACKSPACE: i32 = 127;
pub const KEY_F1: i32 = 0x80 + 0x3b;
pub const KEY_F2: i32 = 0x80 + 0x3c;
pub const KEY_F3: i32 = 0x80 + 0x3d;
pub const KEY_F4: i32 = 0x80 + 0x3e;
pub const KEY_F5: i32 = 0x80 + 0x3f;
pub const KEY_F6: i32 = 0x80 + 0x40;
pub const KEY_F7: i32 = 0x80 + 0x41;
pub const KEY_F8: i32 = 0x80 + 0x42;
pub const KEY_F9: i32 = 0x80 + 0x43;
pub const KEY_F10: i32 = 0x80 + 0x44;
pub const KEY_F11: i32 = 0x80 + 0x57;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuId { Main, Episode, NewGame, Options, Sound, Read1, Read2, Load, Save }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MAction { None, NewGame, Options, LoadGame, SaveGame, ReadThis, ReadThis2, FinishReadThis, Quit, Episode, Skill,
    EndGame, Messages, Detail, ScreenSize, Sensitivity, SoundMenu, SfxVol, MusicVol, LoadSelect, SaveSelect }

#[derive(Clone, Debug)]
pub struct MenuItem { pub status: i32, pub name: &'static str, pub action: MAction, pub key: u8 }

#[derive(Clone, Debug)]
pub struct Menu { pub items: Vec<MenuItem>, pub prev: Option<MenuId>, pub x: i32, pub y: i32, pub last_on: usize }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MsgRoutine { None, Nightmare, EndGame, Quit, QuickSave, QuickLoad }

#[derive(Clone, Debug)]
pub struct MenuState {
    pub menus: Vec<(MenuId, Menu)>,
    pub current: MenuId,
    pub item_on: usize,
    pub which_skull: usize,
    pub skull_anim_counter: i32,
    pub message_to_print: bool,
    pub message_string: String,
    pub message_routine: MsgRoutine,
    pub message_needs_input: bool,
    pub message_last_menu_active: bool,
    pub epi: i32,
    pub screen_size: i32,
    pub screenblocks: i32,
    pub detail_level: i32,
    pub mouse_sensitivity: i32,
    pub sfx_volume: i32,
    pub music_volume: i32,
    pub usegamma: i32,
    pub setsize_request: bool,
    pub quit_requested: bool,
    pub inhelpscreens: bool,
    pub save_strings: [String; 6],
}

fn it(status: i32, name: &'static str, action: MAction, key: u8) -> MenuItem { MenuItem { status, name, action, key } }

impl MenuState {
    pub fn new(mode: GameMode, screenblocks: i32, detail: i32) -> MenuState {
        let mut main = Menu { items: vec![
            it(1, "M_NGAME", MAction::NewGame, b'n'), it(1, "M_OPTION", MAction::Options, b'o'),
            it(1, "M_LOADG", MAction::LoadGame, b'l'), it(1, "M_SAVEG", MAction::SaveGame, b's'),
            it(1, "M_RDTHIS", MAction::ReadThis, b'r'), it(1, "M_QUITG", MAction::Quit, b'q')], prev: None, x: 97, y: 64, last_on: 0 };
        let mut epi = Menu { items: vec![
            it(1, "M_EPI1", MAction::Episode, b'k'), it(1, "M_EPI2", MAction::Episode, b't'),
            it(1, "M_EPI3", MAction::Episode, b'i'), it(1, "M_EPI4", MAction::Episode, b't')], prev: Some(MenuId::Main), x: 48, y: 63, last_on: 0 };
        let mut newg = Menu { items: vec![
            it(1, "M_JKILL", MAction::Skill, b'i'), it(1, "M_ROUGH", MAction::Skill, b'h'), it(1, "M_HURT", MAction::Skill, b'h'),
            it(1, "M_ULTRA", MAction::Skill, b'u'), it(1, "M_NMARE", MAction::Skill, b'n')], prev: Some(MenuId::Episode), x: 48, y: 63, last_on: 2 };
        let opts = Menu { items: vec![
            it(1, "M_ENDGAM", MAction::EndGame, b'e'), it(1, "M_MESSG", MAction::Messages, b'm'), it(1, "M_DETAIL", MAction::Detail, b'g'),
            it(2, "M_SCRNSZ", MAction::ScreenSize, b's'), it(-1, "", MAction::None, 0), it(2, "M_MSENS", MAction::Sensitivity, b'm'),
            it(-1, "", MAction::None, 0), it(1, "M_SVOL", MAction::SoundMenu, b's')], prev: Some(MenuId::Main), x: 60, y: 37, last_on: 0 };
        let snd = Menu { items: vec![
            it(2, "M_SFXVOL", MAction::SfxVol, b's'), it(-1, "", MAction::None, 0), it(2, "M_MUSVOL", MAction::MusicVol, b'm'),
            it(-1, "", MAction::None, 0)], prev: Some(MenuId::Options), x: 80, y: 64, last_on: 0 };
        let mut read1 = Menu { items: vec![it(1, "", MAction::ReadThis2, 0)], prev: Some(MenuId::Main), x: 280, y: 185, last_on: 0 };
        let read2 = Menu { items: vec![it(1, "", MAction::FinishReadThis, 0)], prev: Some(MenuId::Read1), x: 330, y: 175, last_on: 0 };
        let load = Menu { items: (0..6).map(|i| it(1, "", MAction::LoadSelect, b'1' + i)).collect(), prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 };
        let save = Menu { items: (0..6).map(|i| it(1, "", MAction::SaveSelect, b'1' + i)).collect(), prev: Some(MenuId::Main), x: 80, y: 54, last_on: 0 };
        if mode == GameMode::Commercial {
            main.items[4] = main.items[5].clone();
            main.items.truncate(5);
            main.y = 72;
            newg.prev = Some(MenuId::Main);
            read1.x = 330; read1.y = 165;
            read1.items[0].action = MAction::FinishReadThis;
        }
        if mode == GameMode::Shareware || mode == GameMode::Registered { epi.items.truncate(3); }
        MenuState {
            menus: vec![(MenuId::Main, main), (MenuId::Episode, epi), (MenuId::NewGame, newg), (MenuId::Options, opts), (MenuId::Sound, snd),
                        (MenuId::Read1, read1), (MenuId::Read2, read2), (MenuId::Load, load), (MenuId::Save, save)],
            current: MenuId::Main, item_on: 0, which_skull: 0, skull_anim_counter: 10,
            message_to_print: false, message_string: String::new(), message_routine: MsgRoutine::None, message_needs_input: false,
            message_last_menu_active: false, epi: 0, screen_size: screenblocks - 3, screenblocks, detail_level: detail,
            mouse_sensitivity: 5, sfx_volume: 8, music_volume: 8, usegamma: 0, setsize_request: false, quit_requested: false,
            inhelpscreens: false, save_strings: Default::default(),
        }
    }
    pub fn menu(&self, id: MenuId) -> &Menu { &self.menus.iter().find(|m| m.0 == id).unwrap().1 }
    pub fn menu_mut(&mut self, id: MenuId) -> &mut Menu { &mut self.menus.iter_mut().find(|m| m.0 == id).unwrap().1 }
}

const ENDMSG: [&str; 21] = [
    "", "please don't leave, there's more\ndemons to toast!", "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.", "you're trying to say you like dos\nbetter than me, right?",
    "don't leave yet -- there's a\ndemon around that corner!", "ya know, next time you come in here\ni'm gonna toast ya.",
    "go ahead and leave. see if i care.you want to quit?\nthen, thou hast lost an eighth!",
    "don't go now, there's a \ndimensional shambler waiting\nat the dos prompt!", "get outta here and go back\nto your boring programs.",
    "if i were your boss, i'd \n deathmatch ya in a minute!", "look, bud. you leave now\nand you forfeit your body count!",
    "just leave. when you come\nback, i'll be waiting with a bat.",
    "you're lucky i don't smack\nyou for thinking about leaving.fuck you, pussy!\nget the fuck out!",
    "you quit and i'll jizz\nin your cystholes!", "if you leave, i'll make\nthe lord drink my jizz.",
    "hey, ron! can we say\n'fuck' in the game?", "i'd leave: this is just\nmore monsters and levels.\nwhat a load.",
    "suck it down, asshole!\nyou're a fucking wimp!", "don't quit now! we're \nstill spending your money!",
    "THIS IS NO MESSAGE!\nPage intentionally left blank.",
];

impl Game {
    fn ms(&mut self, sfx: i32) { self.start_sound(SoundOrigin::None, sfx); }

    pub fn m_start_message(&mut self, s: String, routine: MsgRoutine, needs_input: bool) {
        self.mn.message_last_menu_active = self.menuactive;
        self.mn.message_to_print = true;
        self.mn.message_string = s;
        self.mn.message_routine = routine;
        self.mn.message_needs_input = needs_input;
        self.menuactive = true;
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive { return; }
        self.menuactive = true;
        self.mn.current = MenuId::Main;
        self.mn.item_on = self.mn.menu(MenuId::Main).last_on;
    }

    fn m_setup_next_menu(&mut self, m: MenuId) {
        self.mn.current = m;
        self.mn.item_on = self.mn.menu(m).last_on;
    }

    pub fn m_ticker(&mut self) {
        self.mn.skull_anim_counter -= 1;
        if self.mn.skull_anim_counter <= 0 {
            self.mn.which_skull ^= 1;
            self.mn.skull_anim_counter = 8;
        }
    }

    fn m_size_display(&mut self, choice: i32) {
        match choice {
            0 => if self.mn.screen_size > 0 { self.mn.screenblocks -= 1; self.mn.screen_size -= 1; },
            _ => if self.mn.screen_size < 8 { self.mn.screenblocks += 1; self.mn.screen_size += 1; },
        }
        self.mn.setsize_request = true;
    }

    fn m_change_messages(&mut self) {
        self.hu.show_messages = !self.hu.show_messages;
        let pn = self.consoleplayer;
        self.players[pn].message = Some(self.text(if self.hu.show_messages { "MSGON" } else { "MSGOFF" }));
        self.hu.message_dontfuckwithme = true;
    }

    fn m_change_detail(&mut self) {
        self.mn.detail_level = 1 - self.mn.detail_level;
        self.mn.setsize_request = true;
        let pn = self.consoleplayer;
        self.players[pn].message = Some(self.text(if self.mn.detail_level == 0 { "DETAILHI" } else { "DETAILLO" }));
    }

    fn m_end_game(&mut self) {
        if !self.usergame { self.ms(sfx_oof); return; }
        if self.netgame { let s = self.text("NETEND"); self.m_start_message(s, MsgRoutine::None, false); return; }
        let s = self.text("ENDGAME");
        self.m_start_message(s, MsgRoutine::EndGame, true);
    }

    fn m_quit_doom(&mut self) {
        let t = ENDMSG[((self.gametic % 20) + 1) as usize];
        let s = format!("{}\n\n{}", t, self.text("DOSY"));
        self.m_start_message(s, MsgRoutine::Quit, true);
    }

    fn m_load_game(&mut self) {
        if self.netgame { let s = self.text("LOADNET"); self.m_start_message(s, MsgRoutine::None, false); return; }
        self.m_read_save_strings();
        self.m_setup_next_menu(MenuId::Load);
    }

    fn m_save_game(&mut self) {
        if !self.usergame { let s = self.text("SAVEDEAD"); self.m_start_message(s, MsgRoutine::None, false); return; }
        if self.gamestate != GameState::Level { return; }
        self.m_read_save_strings();
        self.m_setup_next_menu(MenuId::Save);
    }

    fn m_read_save_strings(&mut self) {
        // savegames are not supported by this engine: every slot is empty
        for i in 0..6 {
            self.mn.save_strings[i] = self.text("EMPTYSTRING");
            self.mn.menu_mut(MenuId::Load).items[i].status = 0;
        }
    }

    fn m_item(&mut self, action: MAction, choice: i32) {
        match action {
            MAction::NewGame => {
                if self.netgame && !self.demoplayback { let s = self.text("NEWGAME"); self.m_start_message(s, MsgRoutine::None, false); return; }
                if self.gamemode == GameMode::Commercial { self.m_setup_next_menu(MenuId::NewGame); } else { self.m_setup_next_menu(MenuId::Episode); }
            }
            MAction::Options => self.m_setup_next_menu(MenuId::Options),
            MAction::LoadGame => self.m_load_game(),
            MAction::SaveGame => self.m_save_game(),
            MAction::ReadThis => self.m_setup_next_menu(MenuId::Read1),
            MAction::ReadThis2 => self.m_setup_next_menu(MenuId::Read2),
            MAction::FinishReadThis => self.m_setup_next_menu(MenuId::Main),
            MAction::Quit => self.m_quit_doom(),
            MAction::Episode => {
                let mut c = choice;
                if self.gamemode == GameMode::Shareware && c != 0 {
                    let s = self.text("SWSTRING");
                    self.m_start_message(s, MsgRoutine::None, false);
                    self.m_setup_next_menu(MenuId::Read1);
                    return;
                }
                if self.gamemode == GameMode::Registered && c > 2 { c = 0; }
                self.mn.epi = c;
                self.m_setup_next_menu(MenuId::NewGame);
            }
            MAction::Skill => {
                if choice == 4 {
                    let s = self.text("NIGHTMARE");
                    self.m_start_message(s, MsgRoutine::Nightmare, true);
                    return;
                }
                let e = self.mn.epi + 1;
                self.g_defered_init_new(choice, e, 1);
                self.menuactive = false;
            }
            MAction::EndGame => self.m_end_game(),
            MAction::Messages => self.m_change_messages(),
            MAction::Detail => self.m_change_detail(),
            MAction::ScreenSize => self.m_size_display(choice),
            MAction::Sensitivity => {
                if choice == 0 { if self.mn.mouse_sensitivity > 0 { self.mn.mouse_sensitivity -= 1; } }
                else if self.mn.mouse_sensitivity < 9 { self.mn.mouse_sensitivity += 1; }
            }
            MAction::SoundMenu => self.m_setup_next_menu(MenuId::Sound),
            MAction::SfxVol => {
                if choice == 0 { if self.mn.sfx_volume > 0 { self.mn.sfx_volume -= 1; } }
                else if self.mn.sfx_volume < 15 { self.mn.sfx_volume += 1; }
                self.sound.sfx_volume = self.mn.sfx_volume * 8;
            }
            MAction::MusicVol => {
                if choice == 0 { if self.mn.music_volume > 0 { self.mn.music_volume -= 1; } }
                else if self.mn.music_volume < 15 { self.mn.music_volume += 1; }
            }
            MAction::LoadSelect => { self.menuactive = false; }
            MAction::SaveSelect => { self.menuactive = false; }
            MAction::None => {}
        }
    }

    fn m_message_response(&mut self, r: MsgRoutine, ch: i32) {
        match r {
            MsgRoutine::Nightmare => if ch == b'y' as i32 {
                let e = self.mn.epi + 1;
                self.g_defered_init_new(SK_NIGHTMARE, e, 1);
                self.menuactive = false;
            },
            MsgRoutine::EndGame => if ch == b'y' as i32 {
                let cur = self.mn.current;
                let io = self.mn.item_on;
                self.mn.menu_mut(cur).last_on = io;
                self.menuactive = false;
                self.d_start_title();
            },
            MsgRoutine::Quit => if ch == b'y' as i32 {
                if !self.netgame {
                    let q1 = [sfx_pldeth, sfx_dmpain, sfx_popain, sfx_slop, sfx_telept, sfx_posit1, sfx_posit3, sfx_sgtatk];
                    let q2 = [sfx_vilact, sfx_getpow, sfx_boscub, sfx_slop, sfx_skeswg, sfx_kntdth, sfx_bspact, sfx_sgtatk];
                    let i = ((self.gametic >> 2) & 7) as usize;
                    let s = if self.gamemode == GameMode::Commercial { q2[i] } else { q1[i] };
                    self.ms(s);
                }
                self.mn.quit_requested = true;
            },
            _ => {}
        }
    }

    /// M_Responder for a keydown (ch = key code). Returns true if eaten.
    pub fn m_responder(&mut self, ch: i32) -> bool {
        if ch < 0 { return false; }
        if self.mn.message_to_print {
            if self.mn.message_needs_input && !(ch == b' ' as i32 || ch == b'n' as i32 || ch == b'y' as i32 || ch == KEY_ESCAPE) {
                return false;
            }
            self.menuactive = self.mn.message_last_menu_active;
            self.mn.message_to_print = false;
            let r = self.mn.message_routine;
            self.m_message_response(r, ch);
            self.menuactive = false;
            self.ms(sfx_swtchx);
            return true;
        }
        if !self.menuactive {
            match ch {
                0x2d => { if self.automapactive || self.hu.chat_on { return false; } self.m_size_display(0); self.ms(sfx_stnmov); return true; }
                0x3d => { if self.automapactive || self.hu.chat_on { return false; } self.m_size_display(1); self.ms(sfx_stnmov); return true; }
                KEY_F1 => {
                    self.m_start_control_panel();
                    self.mn.current = if self.gamemode == GameMode::Retail { MenuId::Read2 } else { MenuId::Read1 };
                    self.mn.item_on = 0;
                    self.ms(sfx_swtchn);
                    return true;
                }
                KEY_F2 => { self.m_start_control_panel(); self.ms(sfx_swtchn); self.m_save_game(); return true; }
                KEY_F3 => { self.m_start_control_panel(); self.ms(sfx_swtchn); self.m_load_game(); return true; }
                KEY_F4 => { self.m_start_control_panel(); self.mn.current = MenuId::Sound; self.mn.item_on = 0; self.ms(sfx_swtchn); return true; }
                KEY_F5 => { self.m_change_detail(); self.ms(sfx_swtchn); return true; }
                KEY_F6 | KEY_F9 => {
                    self.ms(sfx_swtchn);
                    let s = self.text("QSAVESPOT");
                    if self.netgame && ch == KEY_F9 { let s = self.text("QLOADNET"); self.m_start_message(s, MsgRoutine::None, false); }
                    else if ch == KEY_F9 { self.m_start_message(s, MsgRoutine::None, false); }
                    else if !self.usergame { self.ms(sfx_oof); }
                    return true;
                }
                KEY_F7 => { self.ms(sfx_swtchn); self.m_end_game(); return true; }
                KEY_F8 => { self.m_change_messages(); self.ms(sfx_swtchn); return true; }
                KEY_F10 => { self.ms(sfx_swtchn); self.m_quit_doom(); return true; }
                KEY_F11 => {
                    self.mn.usegamma = (self.mn.usegamma + 1) % 5;
                    let pn = self.consoleplayer;
                    self.players[pn].message = Some(self.text(&format!("GAMMALVL{}", self.mn.usegamma)));
                    self.st.hw_palette = 0;
                    return true;
                }
                KEY_ESCAPE => { self.m_start_control_panel(); self.ms(sfx_swtchn); return true; }
                _ => return false,
            }
        }
        let cur = self.mn.current;
        let n = self.mn.menu(cur).items.len();
        match ch {
            crate::am::KEY_DOWNARROW => {
                loop {
                    self.mn.item_on = if self.mn.item_on + 1 > n - 1 { 0 } else { self.mn.item_on + 1 };
                    self.ms(sfx_pstop);
                    if self.mn.menu(cur).items[self.mn.item_on].status != -1 { break; }
                }
                true
            }
            crate::am::KEY_UPARROW => {
                loop {
                    self.mn.item_on = if self.mn.item_on == 0 { n - 1 } else { self.mn.item_on - 1 };
                    self.ms(sfx_pstop);
                    if self.mn.menu(cur).items[self.mn.item_on].status != -1 { break; }
                }
                true
            }
            crate::am::KEY_LEFTARROW | crate::am::KEY_RIGHTARROW => {
                let item = self.mn.menu(cur).items[self.mn.item_on].clone();
                if item.action != MAction::None && item.status == 2 {
                    self.ms(sfx_stnmov);
                    self.m_item(item.action, if ch == crate::am::KEY_LEFTARROW { 0 } else { 1 });
                }
                true
            }
            KEY_ENTER => {
                let io = self.mn.item_on;
                let item = self.mn.menu(cur).items[io].clone();
                if item.action != MAction::None && item.status != 0 {
                    self.mn.menu_mut(cur).last_on = io;
                    if item.status == 2 { self.m_item(item.action, 1); self.ms(sfx_stnmov); }
                    else { self.m_item(item.action, io as i32); self.ms(sfx_pistol); }
                }
                true
            }
            KEY_ESCAPE => {
                let io = self.mn.item_on;
                self.mn.menu_mut(cur).last_on = io;
                self.menuactive = false;
                self.ms(sfx_swtchx);
                true
            }
            KEY_BACKSPACE => {
                let io = self.mn.item_on;
                self.mn.menu_mut(cur).last_on = io;
                if let Some(p) = self.mn.menu(cur).prev {
                    self.mn.current = p;
                    self.mn.item_on = self.mn.menu(p).last_on;
                    self.ms(sfx_swtchn);
                }
                true
            }
            _ => {
                let items = &self.mn.menu(cur).items;
                let order: Vec<usize> = (self.mn.item_on + 1..n).chain(0..=self.mn.item_on).collect();
                for i in order {
                    if items[i].key as i32 == ch && ch != 0 {
                        self.mn.item_on = i;
                        self.ms(sfx_pstop);
                        return true;
                    }
                }
                false
            }
        }
    }
}

impl Default for MenuState { fn default() -> Self { MenuState::new(GameMode::Indetermined, 9, 0) } }
