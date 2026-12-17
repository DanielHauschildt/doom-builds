//! §6 Finale: text screens, Doom 1 end pictures with the bunny scroll, Doom II cast.
use super::MenuAction;
use crate::event::Event;
use crate::defs::*;
use crate::game::*;
use crate::info::FF_FRAMEMASK;
use crate::ui::gfx::*;
use crate::video::Video;
use crate::wad::Wad;

/// Where the finale starts (ch01 §6.2 step 3 / §6.4). Episode and map count from 1.
#[derive(Clone, Copy, Debug)]
pub struct FinaleStart {
    pub episode: i32,
    pub map: i32,
}

const CAST: [(&str, usize); 17] = [
    ("cast zombieman", MT_ZOMBIEMAN),
    ("cast shotgun guy", MT_SHOTGUN_GUY),
    ("cast chaingunner", MT_CHAINGUNNER),
    ("cast imp", MT_IMP),
    ("cast demon", MT_DEMON),
    ("cast lost soul", MT_LOST_SOUL),
    ("cast cacodemon", MT_CACODEMON),
    ("cast hell knight", MT_HELL_KNIGHT),
    ("cast baron", MT_BARON),
    ("cast arachnotron", MT_ARACHNOTRON),
    ("cast pain elemental", MT_PAIN_ELEMENTAL),
    ("cast revenant", MT_REVENANT),
    ("cast mancubus", MT_MANCUBUS),
    ("cast arch-vile", MT_ARCH_VILE),
    ("cast spider mastermind", MT_SPIDER_MASTERMIND),
    ("cast cyberdemon", MT_CYBERDEMON),
    ("cast player", MT_PLAYER),
];

pub struct Finale {
    pub stage: i32,
    pub count: i32,
    text: Vec<u8>,
    flat: String,
    episode: i32,
    map: i32,
    commercial: bool,
    laststage: i32,
    castnum: usize,
    caststate: usize,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: i32,
    castattacking: bool,
    /// a melt is asked for (end picture, cast)
    pub force_wipe: bool,
}

impl Finale {
    pub fn new() -> Self {
        Finale {
            stage: 0,
            count: 0,
            text: vec![],
            flat: String::new(),
            episode: 1,
            map: 1,
            commercial: false,
            laststage: 0,
            castnum: 0,
            caststate: 0,
            casttics: 0,
            castdeath: false,
            castframes: 0,
            castonmelee: 0,
            castattacking: false,
            force_wipe: false,
        }
    }

    /// F_StartFinale.
    pub fn start(&mut self, w: &mut World, s: FinaleStart, out: &mut Vec<MenuAction>) {
        self.commercial = w.opts.mode == GameMode::Commercial;
        self.episode = s.episode;
        self.map = s.map;
        let (key, flat);
        if !self.commercial {
            out.push(MenuAction::ChangeMusic { name: "victor".into(), looping: true });
            let e = s.episode.clamp(1, 4);
            key = format!("finale E{e}");
            flat = ["FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"][e as usize - 1];
        } else {
            out.push(MenuAction::ChangeMusic { name: "read_m".into(), looping: true });
            let pre = match w.opts.mission {
                GameMission::Plutonia => "Plutonia ",
                GameMission::Tnt => "TNT ",
                _ => "",
            };
            let (m, f) = match s.map {
                6 => (6, "SLIME16"),
                11 => (11, "RROCK14"),
                20 => (20, "RROCK07"),
                30 => (30, "RROCK17"),
                15 => (15, "RROCK13"),
                _ => (31, "RROCK19"),
            };
            key = format!("finale {pre}MAP{m:02}");
            flat = f;
        }
        self.text = w.text(&key).into_bytes();
        self.flat = flat.to_string();
        self.stage = 0;
        self.count = 0;
    }

    fn start_cast(&mut self, w: &World, out: &mut Vec<MenuAction>) {
        self.force_wipe = true;
        self.castnum = 0;
        let t = CAST[0].1;
        self.caststate = w.info.mobjinfo[t].seestate;
        self.casttics = w.info.states[self.caststate].tics;
        self.castdeath = false;
        self.stage = 2;
        self.castframes = 0;
        self.castonmelee = 0;
        self.castattacking = false;
        out.push(MenuAction::ChangeMusic { name: "evil".into(), looping: true });
    }

    /// F_Ticker.
    pub fn ticker(&mut self, w: &mut World, out: &mut Vec<MenuAction>) {
        if self.commercial && self.count > 50 && w.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.map == 30 {
                self.start_cast(w, out);
            } else {
                out.push(MenuAction::FinaleDone);
            }
        }
        self.count += 1;
        if self.stage == 2 {
            self.cast_ticker(w);
            return;
        }
        if self.commercial {
            return;
        }
        if self.stage == 0 && self.count > self.text.len() as i32 * 3 + 250 {
            self.count = 0;
            self.stage = 1;
            self.force_wipe = true;
            if self.episode == 3 {
                out.push(MenuAction::ChangeMusic { name: "bunny".into(), looping: false });
            }
        }
    }

    fn cast_type(&self, _w: &World) -> usize {
        CAST[self.castnum].1
    }

    fn cast_ticker(&mut self, w: &mut World) {
        self.casttics -= 1;
        if self.casttics > 0 {
            return;
        }
        let st = &w.info.states[self.caststate];
        let mut stop = false;
        if st.tics == -1 || st.next == 0 {
            self.castnum = (self.castnum + 1) % CAST.len();
            self.castdeath = false;
            let mi = &w.info.mobjinfo[self.cast_type(w)];
            let (ss, see) = (mi.seesound, mi.seestate);
            if ss != 0 {
                w.start_sound(None, ss);
            }
            self.caststate = see;
            self.castframes = 0;
        } else if self.caststate == 154 {
            stop = true;
        } else {
            let next = st.next;
            self.caststate = next;
            self.castframes += 1;
            let snd = match next {
                154 => "dshtgn",
                185 => "pistol",
                218 => "shotgn",
                256 => "vilatk",
                336 => "skeswg",
                338 => "skepch",
                340 => "skeatk",
                377 | 380 | 383 => "firsht",
                417..=419 => "shotgn",
                454 => "claw",
                486 => "sgtatk",
                505 | 538 | 567 => "firsht",
                590 => "sklatk",
                616 | 617 => "shotgn",
                648 => "plasma",
                685 | 687 | 689 => "rlaunc",
                710 => "sklatk",
                _ => "",
            };
            if !snd.is_empty() {
                let n = w.info.sfx_num(snd);
                w.start_sound(None, n);
            }
        }
        let mi = w.info.mobjinfo[self.cast_type(w)].clone();
        if !stop && self.castframes == 12 {
            self.castattacking = true;
            self.caststate = if self.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
            self.castonmelee ^= 1;
            if self.caststate == 0 {
                self.caststate = if self.castonmelee != 0 { mi.meleestate } else { mi.missilestate };
            }
        }
        if stop || (self.castattacking && (self.castframes == 24 || self.caststate == mi.seestate)) {
            self.castattacking = false;
            self.castframes = 0;
            self.caststate = mi.seestate;
        }
        self.casttics = w.info.states[self.caststate].tics;
        if self.casttics == -1 {
            self.casttics = 15;
        }
    }

    /// F_Responder (only the cast takes keys).
    pub fn responder(&mut self, w: &mut World, ev: &Event) -> bool {
        if self.stage != 2 {
            return false;
        }
        if !matches!(ev, Event::KeyDown(_)) {
            return false;
        }
        if self.castdeath {
            return true;
        }
        self.castdeath = true;
        let mi = &w.info.mobjinfo[self.cast_type(w)];
        let ds = mi.deathsound;
        self.caststate = mi.deathstate;
        self.casttics = w.info.states[self.caststate].tics;
        self.castframes = 0;
        self.castattacking = false;
        if ds != 0 {
            w.start_sound(None, ds);
        }
        true
    }

    /// The sprite lump of a state (rotation 0 or the first rotation) and whether it is mirrored.
    fn sprite_lump(wad: &Wad, w: &World, state: usize) -> Option<(usize, bool)> {
        let st = &w.info.states[state];
        let name = w.info.sprnames.get(st.sprite as usize)?.to_ascii_uppercase();
        let frame = b'A' + (st.frame & FF_FRAMEMASK) as u8;
        let start = wad.check_num("S_START").or(wad.check_num("SS_START")).unwrap_or(0);
        let end = wad.check_num("S_END").or(wad.check_num("SS_END")).unwrap_or(wad.lumps.len());
        let nb = name.as_bytes();
        let mut found = None;
        for i in start..end {
            let n = &wad.lumps[i].name;
            if n[..4] != nb[..4] {
                continue;
            }
            if n[4] == frame && (n[5] == b'0' || n[5] == b'1') {
                found = Some((i, false));
            } else if n[6] == frame && (n[7] == b'0' || n[7] == b'1') {
                found = Some((i, true));
            }
        }
        found
    }

    /// F_Drawer. The bunny scroll may play a sound.
    pub fn drawer(&mut self, w: &mut World, wad: &Wad, v: &mut Video) {
        if self.stage == 2 {
            let bg = if wad.has("BGCASTCALL") { "BGCASTCALL" } else { "BOSSBACK" };
            draw_name(v, wad, 0, 0, bg);
            let name = w.text(CAST[self.castnum].0);
            let x = 160 - text_width(wad, name.as_bytes()) / 2;
            write_text(v, wad, x, 180, name.as_bytes());
            if let Some((l, flip)) = Self::sprite_lump(wad, w, self.caststate) {
                let p = wad.lump(l);
                if flip {
                    v.draw_patch_flipped(0, 160, 170, p);
                } else {
                    v.draw_patch(0, 160, 170, p);
                }
            }
            return;
        }
        if self.stage == 0 {
            let flat = wad.lump_by_name(&self.flat);
            tile_flat(v, flat);
            let count = ((self.count - 10) / 3).max(0) as usize;
            write_text_ex(v, wad, 10, 10, &self.text, 11, count);
            return;
        }
        match self.episode {
            1 => draw_name(v, wad, 0, 0, if w.opts.version >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" }),
            2 => draw_name(v, wad, 0, 0, "VICTORY2"),
            3 => {
                let p1 = pic(wad, "PFUB2");
                let p2 = pic(wad, "PFUB1");
                let scrolled = (320 - (self.count - 230) / 2).clamp(0, 320);
                for x in 0..320 {
                    if x + scrolled < 320 {
                        draw_patch_col(v, x, p1, x + scrolled);
                    } else {
                        draw_patch_col(v, x, p2, x + scrolled - 320);
                    }
                }
                if self.count < 1130 {
                    return;
                }
                if self.count < 1180 {
                    draw_name(v, wad, 108, 68, "END0");
                    self.laststage = 0;
                    return;
                }
                let stage = ((self.count - 1180) / 5).min(6);
                if stage > self.laststage {
                    let n = w.info.sfx_num("pistol");
                    w.start_sound(None, n);
                    self.laststage = stage;
                }
                draw_name(v, wad, 108, 68, &format!("END{stage}"));
            }
            4 => draw_name(v, wad, 0, 0, "ENDPIC"),
            _ => {}
        }
    }
}
