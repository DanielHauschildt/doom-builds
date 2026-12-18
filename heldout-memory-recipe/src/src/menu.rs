// m_menu.c: main menu, episode/skill selection, options, quit confirmation
use crate::defs::*;
use crate::game::Game;
use crate::info::*;
use crate::input::*;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum MenuId { #[default] Main, Episode, Skill, Options, Sound, ReadThis }

#[derive(Clone, Copy, PartialEq)]
enum Msg { None, Quit, Nightmare, EndGame, Info }

pub struct Menu {
    pub skull_anim_counter: i32,
    pub which_skull: i32,
    pub current: MenuId,
    pub item_on: [usize; 6],
    pub epi: i32,
    msg: Msg,
    msg_text: String,
    pub screenblocks_pending: Option<i32>,
}

impl Default for Menu {
    fn default() -> Self {
        Menu { skull_anim_counter: 10, which_skull: 0, current: MenuId::Main, item_on: [0; 6], epi: 0, msg: Msg::None, msg_text: String::new(), screenblocks_pending: None }
    }
}

struct Item { patch: &'static str, kind: u8 } // kind: 1 = selectable, 2 = slider row (skip), 0 = disabled

fn items(g: &Game, id: MenuId) -> (Vec<Item>, i32, i32) {
    let it = |patch, kind| Item { patch, kind };
    match id {
        MenuId::Main => (vec![it("M_NGAME", 1), it("M_OPTION", 1), it("M_LOADG", 1), it("M_SAVEG", 1), it("M_RDTHIS", 1), it("M_QUITG", 1)], 97, 64),
        MenuId::Episode => {
            let n = if g.gamemode == GameMode::Retail { 4 } else if g.gamemode == GameMode::Shareware { 1 } else { 3 };
            let v = ["M_EPI1", "M_EPI2", "M_EPI3", "M_EPI4"].iter().take(n).map(|p| it(*p, 1)).collect();
            (v, 48, 63)
        }
        MenuId::Skill => (vec![it("M_JKILL", 1), it("M_ROUGH", 1), it("M_HURT", 1), it("M_ULTRA", 1), it("M_NMARE", 1)], 48, 63),
        MenuId::Options => (vec![it("M_ENDGAM", 1), it("M_MESSG", 1), it("M_SCRNSZ", 1), it("", 2), it("M_SVOL", 1)], 60, 37),
        MenuId::Sound => (vec![it("M_SFXVOL", 1), it("", 2), it("M_MUSVOL", 1), it("", 2)], 80, 64),
        MenuId::ReadThis => (vec![it("", 1)], 0, 0),
    }
}

impl Game {
    pub fn m_ticker(&mut self) {
        self.m.skull_anim_counter -= 1;
        if self.m.skull_anim_counter <= 0 {
            self.m.which_skull ^= 1;
            self.m.skull_anim_counter = 8;
        }
    }

    pub fn m_start_control_panel(&mut self) {
        if self.menuactive { return; }
        self.menuactive = true;
        self.m.current = MenuId::Main;
    }

    fn m_clear_menus(&mut self) {
        self.menuactive = false;
    }

    fn m_start_message(&mut self, text: String, kind: Msg) {
        self.m.msg = kind;
        self.m.msg_text = text;
        self.menuactive = true;
    }

    fn menu_sound(&mut self, sfx: usize) {
        self.s_start_sound(None, sfx);
    }

    pub fn m_responder(&mut self, ev: Event) -> bool {
        let Event::KeyDown(key) = ev else { return false };
        if self.m.msg != Msg::None {
            let yes = key == b'y' as i32;
            let any_ok = matches!(self.m.msg, Msg::Info);
            if !any_ok && !(yes || key == b'n' as i32 || key == KEY_ESCAPE) { return true; }
            let kind = self.m.msg;
            self.m.msg = Msg::None;
            match kind {
                Msg::Quit if yes => {
                    if self.demorecording { self.input.quit_recording = true; } else { crate::quit(0); }
                }
                Msg::Nightmare if yes => {
                    let e = self.m.epi + 1;
                    self.g_defered_init_new(4, e, 1);
                    self.m_clear_menus();
                }
                Msg::EndGame if yes => {
                    self.m_clear_menus();
                    self.d_start_title();
                }
                _ => {}
            }
            self.menu_sound(SFX_SWTCHX);
            return true;
        }
        if !self.menuactive {
            if key == KEY_ESCAPE {
                self.m_start_control_panel();
                self.menu_sound(SFX_SWTCHN);
                return true;
            }
            if key == KEY_F1 {
                self.m_start_control_panel();
                self.m.current = MenuId::ReadThis;
                return true;
            }
            if key == KEY_F1 + 9 {
                self.menu_sound(SFX_SWTCHN);
                self.m_start_message(format!("{}\n\n(press y to quit)", self.s("QUITMSG")), Msg::Quit);
                return true;
            }
            if key == KEY_EQUALS || key == KEY_MINUS {
                if self.automapactive { return false; }
                let d = if key == KEY_EQUALS { 1 } else { -1 };
                self.m_change_size(d);
                return true;
            }
            return false;
        }
        let cur = self.m.current;
        let ci = cur as usize;
        if cur == MenuId::ReadThis {
            self.m.current = MenuId::Main;
            self.m_clear_menus();
            return true;
        }
        let (its, _, _) = items(self, cur);
        let n = its.len();
        match key {
            KEY_DOWNARROW => {
                loop {
                    self.m.item_on[ci] = (self.m.item_on[ci] + 1) % n;
                    if its[self.m.item_on[ci]].kind != 2 { break; }
                }
                self.menu_sound(SFX_PSTOP);
            }
            KEY_UPARROW => {
                loop {
                    self.m.item_on[ci] = (self.m.item_on[ci] + n - 1) % n;
                    if its[self.m.item_on[ci]].kind != 2 { break; }
                }
                self.menu_sound(SFX_PSTOP);
            }
            KEY_LEFTARROW | KEY_RIGHTARROW => {
                let d = if key == KEY_RIGHTARROW { 1 } else { -1 };
                let on = self.m.item_on[ci];
                match (cur, on) {
                    (MenuId::Options, 2) => { self.m_change_size(d); self.menu_sound(SFX_STNMOV); }
                    (MenuId::Sound, 0) => { self.snd.sfx_volume = (self.snd.sfx_volume + d).clamp(0, 15); self.menu_sound(SFX_STNMOV); }
                    (MenuId::Sound, 2) => { self.snd.music_volume = (self.snd.music_volume + d).clamp(0, 15); self.menu_sound(SFX_STNMOV); }
                    _ => {}
                }
            }
            KEY_ENTER => {
                let on = self.m.item_on[ci];
                self.menu_sound(SFX_PISTOL);
                self.m_select(cur, on);
            }
            KEY_ESCAPE => {
                self.m_clear_menus();
                self.menu_sound(SFX_SWTCHX);
            }
            KEY_BACKSPACE => {
                self.m.current = match cur {
                    MenuId::Episode | MenuId::Options | MenuId::ReadThis => MenuId::Main,
                    MenuId::Skill => if self.commercial() { MenuId::Main } else { MenuId::Episode },
                    MenuId::Sound => MenuId::Options,
                    MenuId::Main => { self.m_clear_menus(); MenuId::Main }
                };
                self.menu_sound(SFX_SWTCHN);
            }
            _ => {}
        }
        true
    }

    fn m_change_size(&mut self, d: i32) {
        let nb = (self.r.screenblocks + d).clamp(3, 11);
        self.r.screenblocks = nb;
        self.r.setblocks = nb;
        self.r_execute_set_view_size();
    }

    fn m_select(&mut self, cur: MenuId, on: usize) {
        match cur {
            MenuId::Main => match on {
                0 => {
                    if self.netgame && !self.demoplayback {
                        self.m_start_message(self.s("NEWGAME"), Msg::Info);
                    } else {
                        self.m.current = if self.commercial() { MenuId::Skill } else { MenuId::Episode };
                    }
                }
                1 => self.m.current = MenuId::Options,
                2 | 3 => self.m_start_message("saving and loading games\nis not supported.\n\npress a key.".into(), Msg::Info),
                4 => self.m.current = MenuId::ReadThis,
                _ => self.m_start_message(format!("{}\n\n(press y to quit)", self.s("QUITMSG")), Msg::Quit),
            },
            MenuId::Episode => {
                self.m.epi = on as i32;
                self.m.current = MenuId::Skill;
                self.m.item_on[MenuId::Skill as usize] = 2;
            }
            MenuId::Skill => {
                if on == 4 {
                    self.m_start_message(self.s("NIGHTMARE"), Msg::Nightmare);
                    return;
                }
                let e = if self.commercial() { 1 } else { self.m.epi + 1 };
                self.g_defered_init_new(on as i32, e, 1);
                self.m_clear_menus();
            }
            MenuId::Options => match on {
                0 => {
                    if !self.usergame { return; }
                    self.m_start_message(self.s("ENDGAME"), Msg::EndGame);
                }
                1 => {
                    self.hu.show_messages = !self.hu.show_messages;
                    let k = if self.hu.show_messages { "MSGON" } else { "MSGOFF" };
                    self.players[self.consoleplayer].message = Some(self.s(k));
                    if self.hu.show_messages { self.hu.message = self.s(k); self.hu.message_on = true; self.hu.message_counter = 4 * TICRATE; }
                }
                4 => self.m.current = MenuId::Sound,
                _ => {}
            },
            _ => {}
        }
    }

    fn m_draw_thermo(&mut self, x: i32, y: i32, width: i32, dot: i32) {
        let mut xx = x;
        self.v_draw_patch(xx, y, "M_THERML");
        xx += 8;
        for _ in 0..width {
            self.v_draw_patch(xx, y, "M_THERMM");
            xx += 8;
        }
        self.v_draw_patch(xx, y, "M_THERMR");
        self.v_draw_patch(x + 8 + dot * 8, y, "M_THERMO");
    }

    pub fn m_drawer(&mut self) {
        if self.m.msg != Msg::None {
            let text = self.m.msg_text.clone();
            let lines: Vec<&str> = text.split('\n').collect();
            let lh = self.patch_size("STCFN065").1.max(7);
            let mut y = 100 - (lines.len() as i32 * lh) / 2;
            for l in lines {
                let w = self.string_width(l);
                self.write_text(160 - w / 2, y, l);
                y += lh;
            }
            return;
        }
        if !self.menuactive { return; }
        let cur = self.m.current;
        match cur {
            MenuId::ReadThis => {
                let p = if self.commercial() { "HELP" } else { "HELP1" };
                if self.wad.check_num(p).is_some() { self.v_draw_patch(0, 0, p); } else { self.v_draw_patch(0, 0, "CREDIT"); }
                return;
            }
            MenuId::Main => self.v_draw_patch(94, 2, "M_DOOM"),
            MenuId::Episode => self.v_draw_patch(54, 38, "M_EPISOD"),
            MenuId::Skill => {
                self.v_draw_patch(96, 14, "M_NEWG");
                self.v_draw_patch(54, 38, "M_SKILL");
            }
            MenuId::Options => {
                self.v_draw_patch(108, 15, "M_OPTTTL");
                let mp = if self.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" };
                self.v_draw_patch(60 + 120, 37 + 16, mp);
                let sb = self.r.screenblocks;
                self.m_draw_thermo(60, 37 + 16 * 3, 9, sb - 3);
            }
            MenuId::Sound => {
                self.v_draw_patch(60, 38, "M_SVOL");
                let (sv, mv) = (self.snd.sfx_volume, self.snd.music_volume);
                self.m_draw_thermo(80, 64 + 16, 16, sv);
                self.m_draw_thermo(80, 64 + 16 * 3, 16, mv);
            }
        }
        let (its, x, y) = items(self, cur);
        for (i, it) in its.iter().enumerate() {
            if !it.patch.is_empty() {
                self.v_draw_patch(x, y + 16 * i as i32, it.patch);
            }
        }
        let on = self.m.item_on[cur as usize] as i32;
        let skull = if self.m.which_skull == 0 { "M_SKULL1" } else { "M_SKULL2" };
        self.v_draw_patch(x - 32, y - 5 + on * 16, skull);
    }
}
