// Messages (chapter 10 §2).
use crate::game::G;

pub struct HuState {
    pub message_on: bool,
    pub counter: i32,
    pub protected: bool,
    pub priority: bool,
    pub text: String,
    pub title: String,
    pub lastmessage: String,
}

impl HuState {
    pub fn new() -> Self {
        HuState {
            message_on: false,
            counter: 0,
            protected: false,
            priority: false,
            text: String::new(),
            title: String::new(),
            lastmessage: String::new(),
        }
    }
}

pub fn start(g: &mut G) {
    let title = if g.commercial {
        if g.gamemap >= 33 { String::new() } else { g.text(&format!("title MAP{:02}", g.gamemap)) }
    } else if g.gameepisode == 5 {
        g.text("title episode 5")
    } else {
        g.text(&format!("title E{}M{}", g.gameepisode, g.gamemap))
    };
    let h = &mut g.ui.hu;
    h.message_on = false;
    h.protected = false;
    h.priority = false;
    h.text.clear();
    h.title = title;
    let cp = g.consoleplayer;
    g.players[cp].message = None;
}

pub fn ticker(g: &mut G) {
    let cp = g.consoleplayer;
    let h = &mut g.ui.hu;
    if h.counter != 0 {
        h.counter -= 1;
        if h.counter == 0 {
            h.message_on = false;
            h.protected = false;
        }
    }
    if g.showmessages || h.priority {
        if g.players[cp].message.is_some() && (!h.protected || h.priority) {
            let m = g.players[cp].message.take().unwrap();
            h.text = m.chars().take(80).collect();
            h.lastmessage = h.text.clone();
            h.message_on = true;
            h.counter = 140;
            h.protected = h.priority;
            h.priority = false;
        }
    }
}
