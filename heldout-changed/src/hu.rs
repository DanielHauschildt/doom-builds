//! Messages and chat (chapter 10 §2)
use crate::game::*;

pub struct Hud {
    pub on: bool,
    count: i32,
    protected: bool,
    /// the waiting message has priority
    pub priority: bool,
    pub line: String,
    title: String,
    pub chat_on: bool,
    chat: Vec<u8>,
    inp: [Vec<u8>; 4],
    dest: [u8; 4],
    pub queue: std::collections::VecDeque<u8>,
    myself: i32,
    pub shift: bool,
    alt: bool,
    pub showmessages: bool,
    pub macros: [String; 10],
}
impl Hud {
    pub fn new() -> Hud {
        let m = [
            "No",
            "I'm ready to kick butt!",
            "I'm OK.",
            "I'm not looking too good!",
            "Help!",
            "You suck!",
            "Next time, scumbag...",
            "Come here!",
            "I'll take care of it.",
            "Yes",
        ];
        Hud {
            on: false,
            count: 0,
            protected: false,
            priority: false,
            line: String::new(),
            title: String::new(),
            chat_on: false,
            chat: vec![],
            inp: Default::default(),
            dest: [0; 4],
            queue: Default::default(),
            myself: 0,
            shift: false,
            alt: false,
            showmessages: true,
            macros: m.map(|s| s.to_string()),
        }
    }
}
fn shifted(c: u8) -> u8 {
    let t = b"'\",<-_.>/?\\!1!2@3#4$5%6^7&8*9(0);:=+`'";
    if c.is_ascii_lowercase() {
        return c.to_ascii_uppercase();
    }
    t.chunks(2).find(|p| p[0] == c).map_or(c, |p| p[1])
}
impl Game {
    pub fn level_title(&self) -> String {
        let k = if self.doom2() {
            match self.mission {
                Mission::Tnt => format!("title TNT MAP{:02}", self.map),
                Mission::Plut => format!("title Plutonia MAP{:02}", self.map),
                _ => format!("title MAP{:02}", self.map),
            }
        } else if self.episode == 5 {
            "title episode 5".into()
        } else {
            format!("title E{}M{}", self.episode, self.map)
        };
        self.d.texts.get(&k).map(|t| t.0.clone()).unwrap_or_default()
    }
    pub fn hu_start(&mut self) {
        let t = self.level_title();
        let h = &mut self.hu;
        h.on = false;
        h.protected = false;
        h.priority = false;
        h.line.clear();
        h.chat_on = false;
        h.chat.clear();
        h.inp.iter_mut().for_each(|i| i.clear());
        h.title = t;
    }
    pub fn hu_ticker(&mut self) {
        let c = self.consoleplayer;
        let h = &mut self.hu;
        if h.count != 0 {
            h.count -= 1;
            if h.count == 0 {
                h.on = false;
                h.protected = false;
            }
        }
        if h.showmessages || h.priority {
            if self.players[c].message.is_some() && (!h.protected || h.priority) {
                h.line = self.players[c].message.take().unwrap();
                h.on = true;
                h.count = 140;
                h.protected = h.priority;
                h.priority = false;
            }
        }
        if self.netgame {
            for i in 0..4 {
                if i == c || !self.playeringame[i] {
                    continue;
                }
                let ch = std::mem::take(&mut self.players[i].cmd.chat);
                match ch {
                    0 => {}
                    1..=5 => self.hu.dest[i] = ch,
                    13 => {
                        let l = std::mem::take(&mut self.hu.inp[i]);
                        if !l.is_empty() && (self.hu.dest[i] == 5 || self.hu.dest[i] == c as u8 + 1) {
                            let t = self.d.text(&format!("chat player {i}")) + &String::from_utf8_lossy(&l);
                            let h = &mut self.hu;
                            h.line = t;
                            h.protected = true;
                            h.on = true;
                            h.count = 140;
                            let s = if self.doom2() { "radio" } else { "tink" };
                            self.sound(Org::Nowhere, s);
                        }
                    }
                    _ => chat_key(&mut self.hu.inp[i], ch),
                }
            }
        }
    }
    fn hu_queue(&mut self, c: u8) {
        if self.hu.queue.len() >= 127 {
            let t = self.d.text("chat unsent");
            let p = self.consoleplayer;
            self.players[p].message = Some(t);
        } else {
            self.hu.queue.push_back(c);
        }
    }
    /// true: the key is used up
    pub fn hu_key(&mut self, key: u8, down: bool) -> bool {
        use crate::input::*;
        if key == K_SHIFT {
            self.hu.shift = down;
            return false;
        }
        if key == K_ALT {
            self.hu.alt = down;
            return false;
        }
        if !down {
            return false;
        }
        let c = self.consoleplayer;
        if !self.hu.chat_on {
            if key == K_ENTER {
                self.hu.on = true;
                self.hu.count = 140;
                return true;
            }
            if !self.netgame {
                return false;
            }
            if key == b't' {
                self.hu.chat_on = true;
                self.hu.chat.clear();
                self.hu_queue(5);
                return true;
            }
            if self.playeringame.iter().filter(|&&p| p).count() > 2 {
                if let Some(i) = [b'g', b'i', b'b', b'r'].iter().position(|&k| k == key) {
                    if self.playeringame[i] && i != c {
                        self.hu.chat_on = true;
                        self.hu.chat.clear();
                        self.hu_queue(5);
                        return true;
                    }
                    if i == c {
                        self.hu.myself += 1;
                        let k = match self.hu.myself {
                            0..=2 => 1,
                            3..=5 => 2,
                            6..=8 => 3,
                            9..=31 => 4,
                            _ => 5,
                        };
                        self.players[c].message = Some(self.d.text(&format!("chat to yourself {k}")));
                    }
                }
            }
            return false;
        }
        if self.hu.alt {
            if !key.is_ascii_digit() {
                return false;
            }
            let m = self.hu.macros[(key - b'0') as usize].clone();
            self.hu_queue(13);
            for b in m.bytes() {
                self.hu_queue(b);
            }
            self.hu_queue(13);
            self.hu.chat_on = false;
            self.players[c].message = Some(m);
            return true;
        }
        if key == K_ENTER {
            self.hu_queue(13);
            self.hu.chat_on = false;
            if !self.hu.chat.is_empty() {
                self.players[c].message = Some(String::from_utf8_lossy(&self.hu.chat).to_string());
            }
            return true;
        }
        let k = if self.hu.shift { shifted(key) } else { key }.to_ascii_uppercase();
        if key == K_BACKSPACE || (32..=95).contains(&k) {
            let k = if key == K_BACKSPACE { key } else { k };
            chat_key(&mut self.hu.chat, k);
            self.hu_queue(k);
            return true;
        }
        false
    }

    fn hu_line(&mut self, x0: i32, y: i32, s: &[u8], cursor: bool) {
        let mut x = x0;
        for &c in s.iter().take(80) {
            match self.font(c) {
                Some(n) => {
                    let w = self.pic_dim(&n).0;
                    if x + w > 320 {
                        break;
                    }
                    self.draw(&n, x, y);
                    x += w;
                }
                None => {
                    x += 4;
                    if x >= 320 {
                        break;
                    }
                }
            }
        }
        if cursor && x + self.pic_dim("STCFN095").0 <= 320 {
            self.draw("STCFN095", x, y);
        }
    }
    pub fn hu_draw(&mut self) {
        let h = self.font_height();
        if self.hu.on {
            let l = self.hu.line.clone();
            self.hu_line(0, 0, l.as_bytes(), false);
        }
        if self.hu.chat_on {
            let l = self.hu.chat.clone();
            self.hu_line(0, h + 1, &l, true);
        }
        if self.am.active {
            let l = self.hu.title.clone();
            self.hu_line(0, 167 - h, l.as_bytes(), false);
        }
    }
}
fn chat_key(l: &mut Vec<u8>, c: u8) {
    if c == crate::input::K_BACKSPACE {
        l.pop();
    } else {
        let c = c.to_ascii_uppercase();
        if (32..=95).contains(&c) && l.len() < 80 {
            l.push(c);
        }
    }
}
