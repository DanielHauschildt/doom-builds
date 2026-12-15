//! Menus (spec 10 §10.4). Load and save are not implemented: their entries show a message.
use crate::automap::{KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP};
use crate::game::*;
use crate::hud::font;
use crate::render::Render;
use crate::tables::*;
use crate::video::*;
use crate::wad::i16le;

pub const KEY_ESC: i32 = 27;
pub const KEY_ENTER: i32 = 13;
pub const KEY_BACK: i32 = 127;
pub const KEY_F1: i32 = 0x80 + 0x3B;
pub const KEY_F11: i32 = 0x80 + 0x57;
pub const KEY_F12: i32 = 0x80 + 0x58;

#[derive(Clone, Copy, PartialEq)]
enum Id {
    Main,
    Episode,
    Skill,
    Options,
    Sound,
    Read1,
    Read2,
}
#[derive(Clone, Copy, PartialEq)]
enum Resp {
    None,
    Nightmare,
    EndGame,
    Quit,
}

type Item = (i32, &'static str, char); // status, patch, hotkey
struct Def {
    x: i32,
    y: i32,
    items: &'static [Item],
    prev: Option<Id>,
}

const MAIN: [Item; 6] = [
    (1, "M_NGAME", 'n'), (1, "M_OPTION", 'o'), (1, "M_LOADG", 'l'), (1, "M_SAVEG", 's'), (1, "M_RDTHIS", 'r'),
    (1, "M_QUITG", 'q'),
];
const MAIN2: [Item; 5] =
    [(1, "M_NGAME", 'n'), (1, "M_OPTION", 'o'), (1, "M_LOADG", 'l'), (1, "M_SAVEG", 's'), (1, "M_QUITG", 'q')];
const EPI: [Item; 4] = [(1, "M_EPI1", 'k'), (1, "M_EPI2", 't'), (1, "M_EPI3", 'i'), (1, "M_EPI4", 't')];
const SKILL: [Item; 5] =
    [(1, "M_JKILL", 'i'), (1, "M_ROUGH", 'h'), (1, "M_HURT", 'h'), (1, "M_ULTRA", 'u'), (1, "M_NMARE", 'n')];
const OPTIONS: [Item; 8] = [
    (1, "M_ENDGAM", 'e'), (1, "M_MESSG", 'm'), (1, "M_DETAIL", 'g'), (2, "M_SCRNSZ", 's'), (-1, "", '\0'),
    (2, "M_MSENS", 'm'), (-1, "", '\0'), (1, "M_SVOL", 's'),
];
const SOUND: [Item; 4] = [(2, "M_SFXVOL", 's'), (-1, "", '\0'), (2, "M_MUSVOL", 'm'), (-1, "", '\0')];
const READ: [Item; 1] = [(1, "", '\0')];
const ENDMSG: [&str; 4] = [
    "please don't leave, there's more\ndemons to toast!", "let's beat it -- this is turning\ninto a bloodbath!",
    "i wouldn't leave if i were you.\ndos is much worse.", "don't leave yet -- there's a\ndemon around that corner!",
];

pub struct Menu {
    cur: Id,
    item: usize,
    laston: [usize; 7],
    epi: i32,
    skull: usize,
    skullcount: i32,
    message: Option<(String, Resp)>,
    msg_was_active: bool,
    pub blocks: i32,
    pub detail: i32,
    sens: i32,
}

impl Menu {
    pub fn new(blocks: i32, detail: i32) -> Menu {
        let mut laston = [0; 7];
        laston[Id::Skill as usize] = 2;
        Menu {
            cur: Id::Main, item: 0, laston, epi: 0, skull: 0, skullcount: 10, message: None, msg_was_active: false, blocks,
            detail, sens: 5,
        }
    }

    fn def(&self, g: &Game) -> Def {
        let com = g.commercial();
        let d = |x, y, items, prev| Def { x, y, items, prev };
        match self.cur {
            Id::Main if com => d(97, 72, &MAIN2, None),
            Id::Main => d(97, 64, &MAIN, None),
            Id::Episode => d(48, 63, if g.gamemode == GameMode::Retail { &EPI[..] } else { &EPI[..3] }, Some(Id::Main)),
            Id::Skill => d(48, 63, &SKILL, Some(if com { Id::Main } else { Id::Episode })),
            Id::Options => d(60, 37, &OPTIONS, Some(Id::Main)),
            Id::Sound => d(80, 64, &SOUND, Some(Id::Options)),
            Id::Read1 if com => d(330, 165, &READ, Some(Id::Main)),
            Id::Read1 => d(280, 185, &READ, Some(Id::Main)),
            Id::Read2 => d(330, 175, &READ, Some(Id::Read1)),
        }
    }

    pub fn ticker(&mut self) {
        self.skullcount -= 1;
        if self.skullcount <= 0 {
            self.skull ^= 1;
            self.skullcount = 8;
        }
    }

    /// The whole screen is a help page: the status bar must be redrawn afterwards.
    pub fn in_help(&self, g: &Game) -> bool {
        g.menuactive && self.message.is_none() && matches!(self.cur, Id::Read1 | Id::Read2)
    }

    pub fn open(&mut self, g: &mut Game) {
        if !g.menuactive {
            g.menuactive = true;
            self.go(Id::Main);
        }
    }
    fn go(&mut self, m: Id) {
        self.cur = m;
        self.item = self.laston[m as usize];
    }
    fn say(&mut self, g: &mut Game, s: String, r: Resp) {
        self.msg_was_active = g.menuactive;
        self.message = Some((s, r));
        g.menuactive = true;
    }

    fn size(&mut self, r: &mut Render, up: bool) {
        self.blocks = (self.blocks + if up { 1 } else { -1 }).clamp(3, 11);
        self.resize(r);
    }
    fn resize(&self, r: &mut Render) {
        r.setblocks = self.blocks;
        r.setdetail = self.detail;
        r.setsizeneeded = true;
    }
    fn end_game(&mut self, g: &mut Game) {
        if !g.usergame {
            g.sound(Org::None, sfx_oof);
        } else {
            self.say(g, g.text("ENDGAME"), Resp::EndGame);
        }
    }
    fn messages(&mut self, g: &mut Game) {
        g.hu.show_messages = !g.hu.show_messages;
        g.players[g.consoleplayer].message = Some(g.text(if g.hu.show_messages { "MSGON" } else { "MSGOFF" }));
        g.hu.force = true;
    }
    fn toggle_detail(&mut self, g: &mut Game, r: &mut Render) {
        self.detail ^= 1;
        self.resize(r);
        g.players[g.consoleplayer].message = Some(g.text(if self.detail == 0 { "DETAILHI" } else { "DETAILLO" }));
    }
    fn quit(&mut self, g: &mut Game) {
        let s = format!("{}\n\n{}", ENDMSG[g.gametic as usize % ENDMSG.len()], g.text("DOSY"));
        self.say(g, s, Resp::Quit);
    }
    fn no_saves(&mut self, g: &mut Game) {
        self.say(g, format!("saved games are not available.\n\n{}", g.text("PRESSKEY")), Resp::None);
    }

    /// Runs the routine of item `i`; for sliders `up` is the direction.
    fn action(&mut self, g: &mut Game, r: &mut Render, i: usize, up: bool) {
        let name = self.def(g).items[i].1;
        match self.cur {
            Id::Main => match name {
                "M_NGAME" => self.go(if g.commercial() { Id::Skill } else { Id::Episode }),
                "M_OPTION" => self.go(Id::Options),
                "M_RDTHIS" => self.go(Id::Read1),
                "M_QUITG" => self.quit(g),
                _ => self.no_saves(g),
            },
            Id::Episode => {
                if g.gamemode == GameMode::Shareware && i != 0 {
                    self.say(g, g.text("SWSTRING"), Resp::None);
                } else {
                    self.epi = i as i32;
                    self.go(Id::Skill);
                }
            }
            Id::Skill if i == 4 => self.say(g, g.text("NIGHTMARE"), Resp::Nightmare),
            Id::Skill => {
                g.g_deferred_init_new(i as i32, self.epi + 1, 1);
                g.menuactive = false;
            }
            Id::Options => match i {
                0 => self.end_game(g),
                1 => self.messages(g),
                2 => self.toggle_detail(g, r),
                3 => self.size(r, up),
                5 => self.sens = (self.sens + if up { 1 } else { -1 }).clamp(0, 9),
                _ => self.go(Id::Sound),
            },
            Id::Sound => {
                let v = if i == 0 { &mut g.snd.sfx_volume } else { &mut g.snd.music_volume };
                *v = (*v / 8 + if up { 1 } else { -1 }).clamp(0, 15) * 8;
            }
            Id::Read1 => self.go(if g.commercial() { Id::Main } else { Id::Read2 }),
            Id::Read2 => self.go(Id::Main),
        }
    }

    /// M_Responder for a key press; true when eaten.
    pub fn key(&mut self, g: &mut Game, d: &mut crate::display::Display, k: i32) -> bool {
        let r = &mut d.r;
        if let Some((_, resp)) = self.message.clone() {
            if resp != Resp::None && ![' ' as i32, 'n' as i32, 'y' as i32, KEY_ESC].contains(&k) {
                return false;
            }
            self.message = None;
            g.menuactive = self.msg_was_active;
            if k == 'y' as i32 {
                match resp {
                    Resp::Nightmare => g.g_deferred_init_new(4, self.epi + 1, 1),
                    Resp::EndGame => g.d_start_title(),
                    Resp::Quit => g.quit = true,
                    Resp::None => {}
                }
            }
            g.menuactive = false;
            g.sound(Org::None, sfx_swtchx);
            return true;
        }
        if !g.menuactive {
            match k {
                0x2D | 0x3D if !g.automapactive => {
                    self.size(r, k == 0x3D);
                    g.sound(Org::None, sfx_stnmov);
                }
                KEY_ESC => {
                    self.open(g);
                    g.sound(Org::None, sfx_swtchn);
                }
                KEY_F11 => {
                    d.v.usegamma = (d.v.usegamma + 1) % 5;
                    g.players[g.consoleplayer].message = Some(g.text(&format!("GAMMALVL{}", d.v.usegamma)));
                }
                k if (KEY_F1..KEY_F1 + 10).contains(&k) => {
                    g.sound(Org::None, sfx_swtchn);
                    match k - KEY_F1 + 1 {
                        1 => {
                            self.open(g);
                            self.cur = if g.gamemode == GameMode::Retail { Id::Read2 } else { Id::Read1 };
                            self.item = 0;
                        }
                        4 => {
                            self.open(g);
                            self.cur = Id::Sound;
                            self.item = 0;
                        }
                        5 => self.toggle_detail(g, r),
                        7 => self.end_game(g),
                        8 => self.messages(g),
                        10 => self.quit(g),
                        _ => self.no_saves(g),
                    }
                }
                _ => return false,
            }
            return true;
        }
        let def = self.def(g);
        let n = def.items.len();
        match k {
            KEY_DOWN | KEY_UP => loop {
                self.item = (self.item + if k == KEY_DOWN { 1 } else { n - 1 }) % n;
                g.sound(Org::None, sfx_pstop);
                if def.items[self.item].0 != -1 {
                    break;
                }
            },
            KEY_LEFT | KEY_RIGHT => {
                if def.items[self.item].0 == 2 {
                    g.sound(Org::None, sfx_stnmov);
                    self.action(g, r, self.item, k == KEY_RIGHT);
                }
            }
            KEY_ENTER => {
                self.laston[self.cur as usize] = self.item;
                let slider = def.items[self.item].0 == 2;
                self.action(g, r, self.item, true);
                g.sound(Org::None, if slider { sfx_stnmov } else { sfx_pistol });
            }
            KEY_ESC => {
                self.laston[self.cur as usize] = self.item;
                g.menuactive = false;
                g.sound(Org::None, sfx_swtchx);
            }
            KEY_BACK => {
                self.laston[self.cur as usize] = self.item;
                if let Some(p) = def.prev {
                    self.go(p);
                    g.sound(Org::None, sfx_swtchn);
                }
            }
            _ => {
                let hit = (1..=n).map(|o| (self.item + o) % n).find(|&i| def.items[i].2 as i32 == k && k != 0);
                let Some(i) = hit else { return false };
                self.item = i;
                g.sound(Org::None, sfx_pstop);
            }
        }
        true
    }

    pub fn drawer(&self, g: &Game, v: &mut Video) {
        if !g.menuactive {
            return;
        }
        if let Some((s, _)) = &self.message {
            let h = font(g, '!').map_or(7, |f| i16le(f, 2));
            let gw = |c: char| font(g, c.to_ascii_uppercase()).map_or(4, |f| i16le(f, 0));
            let mut y = 100 - h * s.split('\n').count() as i32 / 2;
            for l in s.split('\n') {
                let mut x = 160 - l.chars().map(gw).sum::<i32>() / 2;
                for c in l.chars() {
                    if let Some(f) = font(g, c.to_ascii_uppercase()) {
                        v.patch(x, y, 0, f);
                    }
                    x += gw(c);
                }
                y += h;
            }
            return;
        }
        let thermo = |v: &mut Video, x: i32, y: i32, w: i32, dot: i32| {
            v.named(g, x, y, 0, "M_THERML");
            for k in 0..w {
                v.named(g, x + 8 + 8 * k, y, 0, "M_THERMM");
            }
            v.named(g, x + 8 + 8 * w, y, 0, "M_THERMR");
            v.named(g, x + 8 + 8 * dot, y, 0, "M_THERMO");
        };
        match self.cur {
            Id::Main => v.named(g, 94, 2, 0, "M_DOOM"),
            Id::Episode => v.named(g, 54, 38, 0, "M_EPISOD"),
            Id::Skill => {
                v.named(g, 96, 14, 0, "M_NEWG");
                v.named(g, 54, 38, 0, "M_SKILL");
            }
            Id::Options => {
                v.named(g, 108, 15, 0, "M_OPTTTL");
                v.named(g, 235, 69, 0, if self.detail == 0 { "M_GDHIGH" } else { "M_GDLOW" });
                v.named(g, 180, 53, 0, if g.hu.show_messages { "M_MSGON" } else { "M_MSGOFF" });
                thermo(v, 60, 133, 10, self.sens);
                thermo(v, 60, 101, 9, self.blocks - 3);
            }
            Id::Sound => {
                v.named(g, 60, 38, 0, "M_SVOL");
                thermo(v, 80, 80, 16, g.snd.sfx_volume / 8);
                thermo(v, 80, 112, 16, g.snd.music_volume / 8);
            }
            Id::Read1 => v.named(g, 0, 0, 0, if g.commercial() { "HELP" } else { "HELP1" }),
            Id::Read2 => {
                v.named(g, 0, 0, 0, if g.gamemode == GameMode::Retail || g.commercial() { "CREDIT" } else { "HELP2" })
            }
        }
        let d = self.def(g);
        for (i, it) in d.items.iter().enumerate() {
            if !it.1.is_empty() {
                v.named(g, d.x, d.y + 16 * i as i32, 0, it.1);
            }
        }
        let s = ["M_SKULL1", "M_SKULL2"][self.skull];
        v.named(g, d.x - 32, d.y - 5 + 16 * self.item as i32, 0, s);
    }
}
