//! Heads-up messages and the map title (chapter 10 §2). Chat is not implemented (single player
//! focus): no chat line is ever open and received chat letters are ignored.
use super::{font, GameId, Mission};
use crate::info::Version;
use crate::input::{Event, KEY_ENTER};
use crate::play::world::{Player, World};
use crate::wad::Wad;

/// Countdown of a shown message, in tics.
pub const MSGTIMEOUT: i32 = 140;

pub struct Hud {
    /// the message line (at most 80 characters)
    line: String,
    message_on: bool,
    counter: i32,
    /// the shown message is protected
    protected: bool,
    /// the waiting message has priority
    priority: bool,
    title: String,
}

impl Default for Hud {
    fn default() -> Self {
        Hud::new()
    }
}

/// The map title text of chapter 10 §2.1 (and §16.6 for MAP33 and later).
pub fn map_title(world: &World, game: &GameId) -> String {
    let info = &world.info;
    let ep = world.gameepisode;
    let map = world.gamemap;
    if !game.commercial() {
        if ep == 5 {
            return info.text("title episode 5").to_string();
        }
        if (1..=4).contains(&ep) && (1..=9).contains(&map) {
            return info.text(&format!("title E{}M{}", ep, map)).to_string();
        }
        return String::new();
    }
    let prefix = match game.mission {
        Mission::Plutonia => "title Plutonia ",
        Mission::Tnt => "title TNT ",
        _ => "title ",
    };
    if (1..=32).contains(&map) {
        return info.text(&format!("{}MAP{:02}", prefix, map)).to_string();
    }
    if map >= 33 && game.version > Version::V19 {
        // the list goes on with the names of the following games
        let i = map - 33;
        let next = match game.mission {
            Mission::Plutonia => Some(("title TNT ", i)),
            Mission::Tnt => None,
            _ => {
                if i < 32 {
                    Some(("title Plutonia ", i))
                } else {
                    Some(("title TNT ", i - 32))
                }
            }
        };
        if let Some((p, j)) = next {
            if j < 32 {
                return info.text(&format!("{}MAP{:02}", p, j + 1)).to_string();
            }
        }
    }
    String::new()
}

impl Hud {
    pub fn new() -> Hud {
        Hud { line: String::new(), message_on: false, counter: 0, protected: false, priority: false, title: String::new() }
    }

    /// The local player's body was created (level start or rebirth): the message goes off, its
    /// line is emptied, a waiting message is lost, nothing is protected, the map title is set.
    /// The countdown goes on.
    pub fn on_body_created(&mut self, world: &mut World, game: &GameId) {
        self.message_on = false;
        self.line.clear();
        self.protected = false;
        self.priority = false;
        let cp = world.consoleplayer;
        world.players[cp].message = None;
        self.title = map_title(world, game);
    }

    /// The menu's message toggle (§4.3, F8): a message with priority for the local player.
    pub fn post_priority(&mut self, player: &mut Player, text: String) {
        player.message = Some(text);
        self.priority = true;
    }

    /// Once per tic of a level, after status bar and automap, also while paused (§2.2).
    /// `player` is the local player; its waiting message is taken and cleared when shown.
    pub fn ticker(&mut self, player: &mut Player, show_messages: bool) {
        if self.counter != 0 {
            self.counter -= 1;
            if self.counter == 0 {
                self.message_on = false;
                self.protected = false;
            }
        }
        if show_messages || self.priority {
            if player.message.is_some() && (!self.protected || self.priority) {
                let m = player.message.take().unwrap();
                self.line = m.chars().take(80).collect();
                self.message_on = true;
                self.counter = MSGTIMEOUT;
                self.protected = self.priority;
                self.priority = false;
            }
        }
    }

    /// In a level, after the menu (§2.3): Enter shows the last message again for 140 tics.
    /// Returns true if the event was used up.
    pub fn responder(&mut self, ev: &Event) -> bool {
        if let Event::KeyDown(KEY_ENTER) = ev {
            self.message_on = true;
            self.counter = MSGTIMEOUT;
            return true;
        }
        false
    }

    /// Whether a message is shown now.
    pub fn message_on(&self) -> bool {
        self.message_on
    }
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Draws message and map title (§2.1), in a level after the 3D view / automap.
    pub fn drawer(&self, screen: &mut [u8], wad: &Wad, automap_open: bool) {
        if self.message_on {
            font::draw_hud_line(screen, wad, 0, 0, &self.line);
        }
        if automap_open {
            font::draw_hud_line(screen, wad, 0, 167 - font::height(wad), &self.title);
        }
    }
}

/// Rows of the message line and of the chat line that get the view border back before each
/// picture (§0.5): (first row, number of rows), each font height + 1 rows.
pub fn border_rows(wad: &Wad) -> [(i32, i32); 2] {
    let h = font::height(wad);
    [(0, h + 1), (h + 1, h + 1)]
}

pub fn uitest(t: &mut super::uitest::Ctx) {
    let mut w = super::automap::test_world(t);
    let g = if t.game.commercial() { "d2" } else { "d1" };
    let mut hud = Hud::new();
    hud.on_body_created(&mut w, &t.game);
    let mut am = super::automap::Automap::new();
    am.responder(&Event::KeyDown(crate::input::KEY_TAB), &mut w);
    am.ticker(&w);
    w.players[0].message = Some(w.info.text("pickup shotgun").to_string());
    hud.ticker(&mut w.players[0], true);
    t.clear(0);
    am.drawer(&mut t.video.screens[0], &w, &t.wad);
    hud.drawer(&mut t.video.screens[0], &t.wad, true);
    t.save(&format!("{}_hud_automap", g), 0);
    // a long message is cut at the right edge
    w.players[0].message = Some("a very long message that goes on and on and on beyond the right edge of the picture".to_string());
    hud.ticker(&mut w.players[0], true);
    t.clear(0);
    hud.drawer(&mut t.video.screens[0], &t.wad, false);
    t.save(&format!("{}_hud_long", g), 0);
    // messages off: waits; priority shows
    w.players[0].message = Some("waiting".to_string());
    hud.ticker(&mut w.players[0], false);
    assert!(w.players[0].message.is_some());
    hud.post_priority(&mut w.players[0], w.info.text("messages off").to_string());
    hud.ticker(&mut w.players[0], false);
    assert_eq!(hud.line, w.info.text("messages off"));
}
