// Heads-up messages (hu_stuff.c / hu_lib.c), spec ch10 §10.2
use crate::game::*;
use crate::v_video::*;

#[derive(Clone, Debug, Default)]
pub struct TextLine {
    pub x: i32,
    pub y: i32,
    pub text: Vec<u8>,
    pub needsupdate: i32,
}

#[derive(Clone, Default, Debug)]
pub struct HuState {
    pub started: bool,
    pub message_on: bool,
    pub message_counter: i32,
    pub message_nottobefuckedwith: bool,
    pub message_dontfuckwithme: bool,
    pub chat_on: bool,
    pub msg: TextLine,
    pub msg_laston: bool,
    pub title: TextLine,
    pub chat: TextLine,
    pub chat_laston: bool,
    pub show_messages: bool,
}

pub struct HuFont {
    pub glyphs: Vec<Vec<u8>>, // '!'..'_'
}
impl HuFont {
    pub fn load(g: &Game) -> HuFont {
        let glyphs = (33..=95).map(|c| {
            let n = g.wad.check_num(&format!("STCFN{:03}", c));
            if n < 0 { vec![] } else { g.wad.lump(n as usize).to_vec() }
        }).collect();
        HuFont { glyphs }
    }
    pub fn height(&self) -> i32 { patch_h(&self.glyphs[0]) }
}

impl Game {
    pub fn hu_start(&mut self) {
        let fonth = 7; // height(STCFN033) of the IWAD font, recomputed by the drawer
        let h = &mut self.hu;
        h.started = true;
        h.message_on = false;
        h.message_dontfuckwithme = false;
        h.message_nottobefuckedwith = false;
        h.chat_on = false;
        h.msg = TextLine { x: 0, y: 0, text: vec![], needsupdate: 1 };
        h.msg_laston = true;
        h.chat = TextLine { x: 0, y: fonth + 1, text: vec![], needsupdate: 1 };
        h.chat_laston = true;
        let key = if self.gamemode == crate::defs::GameMode::Commercial {
            format!("HUSTR_{}", self.gamemap)
        } else {
            let idx = (self.gameepisode - 1) * 9 + self.gamemap - 1;
            if idx < 36 { format!("HUSTR_E{}M{}", self.gameepisode, self.gamemap) } else { "NEWLEVEL".to_string() }
        };
        let t = if key == "NEWLEVEL" { key.clone() } else { self.text(&key) };
        let mut title = TextLine { x: 0, y: 167 - fonth, text: vec![], needsupdate: 1 };
        for b in t.bytes() {
            if b == b'\n' { break; }
            title.text.push(b);
            title.needsupdate = 4;
        }
        self.hu.title = title;
    }

    pub fn hu_ticker(&mut self) {
        if self.hu.message_counter != 0 {
            self.hu.message_counter -= 1;
            if self.hu.message_counter == 0 {
                self.hu.message_on = false;
                self.hu.message_nottobefuckedwith = false;
            }
        }
        if self.hu.show_messages || self.hu.message_dontfuckwithme {
            let pn = self.consoleplayer;
            if self.players[pn].message.is_some() && (!self.hu.message_nottobefuckedwith || self.hu.message_dontfuckwithme) {
                let m = self.players[pn].message.take().unwrap();
                // HUlib_addMessageToSText: new line, all lines need update
                let mut line = TextLine { x: 0, y: 0, text: vec![], needsupdate: 4 };
                for b in m.bytes() {
                    if b == b'\n' { break; }
                    line.text.push(b);
                }
                self.hu.msg = line;
                self.hu.message_on = true;
                self.hu.message_counter = 140;
                self.hu.message_nottobefuckedwith = self.hu.message_dontfuckwithme;
                self.hu.message_dontfuckwithme = false;
            }
        }
    }
}

pub fn draw_text_line(scr: &mut [u8], font: &HuFont, l: &TextLine, drawcursor: bool) {
    let mut x = l.x;
    for &ch in &l.text {
        let c = ch.to_ascii_uppercase();
        if c != b' ' && (b'!'..=b'_').contains(&c) {
            let gl = &font.glyphs[(c - b'!') as usize];
            let w = patch_w(gl);
            if x + w > 320 { break; }
            draw_patch(scr, x, l.y, gl);
            x += w;
        } else {
            x += 4;
            if x >= 320 { break; }
        }
    }
    if drawcursor {
        let gl = &font.glyphs[(b'_' - b'!') as usize];
        if x + patch_w(gl) <= 320 { draw_patch(scr, x, l.y, gl); }
    }
}
