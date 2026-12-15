//! Story texts, end pictures and the cast (spec chapter 10 section 6).
use crate::display::{blit, tile};
use crate::game::*;
use crate::tables::*;

#[derive(Clone, Copy, PartialEq, Default)]
enum Stage { #[default] Text, Picture, Cast }

#[derive(Default)]
pub struct Finale {
    stage: Stage,
    clock: i32,
    text: String,
    flat: String,
    laststage: i32,
    castnum: usize,
    caststate: usize,
    casttics: i32,
    castframes: i32,
    castdeath: bool,
    castmelee: bool,
    castattack: bool,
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

impl Game {
    pub fn start_finale(&mut self) {
        self.pending = Pending::Nothing;
        self.phase = Phase::Finale;
        self.viewactive = false;
        if self.am.active {
            self.am_stop();
        }
        let com = self.commercial();
        self.start_music(if com { MUS_READ_M } else { MUS_VICTOR }, true);
        let (key, flat, bg) = if com {
            let (f, b) = match self.map {
                6 => ("SLIME16", "BGFLAT06"),
                11 => ("RROCK14", "BGFLAT11"),
                20 => ("RROCK07", "BGFLAT20"),
                30 => ("RROCK17", "BGFLAT30"),
                15 => ("RROCK13", "BGFLAT15"),
                _ => ("RROCK19", "BGFLAT31"),
            };
            let m = match self.mission {
                Mission::Tnt => "TNT ",
                Mission::Plutonia => "Plutonia ",
                _ => "",
            };
            (format!("finale {}MAP{:02}", m, self.map), f, b.to_string())
        } else {
            let f = ["FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"][(self.episode - 1).clamp(0, 3) as usize];
            (format!("finale E{}", self.episode), f, format!("BGFLATE{}", self.episode))
        };
        self.fin.text = if self.texts.contains_key(key.as_str()) { self.txt(&key) } else { String::new() };
        self.fin.flat = self.deh_extra.get(&bg).cloned().unwrap_or(flat.to_string());
        self.fin.stage = Stage::Text;
        self.fin.clock = 0;
    }

    pub fn f_ticker(&mut self) {
        if self.commercial() && self.fin.clock > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.map == 30 {
                self.start_cast();
            } else {
                self.pending = Pending::WorldDone;
            }
        }
        self.fin.clock += 1;
        if self.fin.stage == Stage::Cast {
            self.cast_ticker();
            return;
        }
        if self.commercial() {
            return;
        }
        if self.fin.stage == Stage::Text && self.fin.clock > self.fin.text.chars().count() as i32 * 3 + 250 {
            self.fin.clock = 0;
            self.fin.stage = Stage::Picture;
            self.wipe_force = true;
            if self.episode == 3 {
                self.start_music(MUS_BUNNY, false);
            }
        }
    }

    fn start_cast(&mut self) {
        self.wipe_force = true;
        let f = &mut self.fin;
        f.castnum = 0;
        f.caststate = self.infos[CAST[0].1].seestate;
        f.casttics = self.states[f.caststate].tics;
        f.castdeath = false;
        f.stage = Stage::Cast;
        f.castframes = 0;
        f.castmelee = false;
        f.castattack = false;
        self.start_music(MUS_EVIL, true);
    }

    fn cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let s = self.states[self.fin.caststate];
        let mut stop = false;
        if s.tics == -1 || s.next == 0 {
            let f = &mut self.fin;
            f.castnum = (f.castnum + 1) % CAST.len();
            f.castdeath = false;
            let i = self.infos[CAST[f.castnum].1];
            f.caststate = i.seestate;
            f.castframes = 0;
            if i.seesound != 0 {
                self.sound_none(i.seesound);
            }
        } else if self.fin.caststate == S_PLAYER_ATTACK_1 {
            stop = true;
        } else {
            let st = s.next;
            self.fin.caststate = st;
            self.fin.castframes += 1;
            let snd = match st {
                154 => SFX_DSHTGN,
                185 => SFX_PISTOL,
                218 | 417..=419 | 616 | 617 => SFX_SHOTGN,
                256 => SFX_VILATK,
                336 => SFX_SKESWG,
                338 => SFX_SKEPCH,
                340 => SFX_SKEATK,
                377 | 380 | 383 | 505 | 538 | 567 => SFX_FIRSHT,
                454 => SFX_CLAW,
                486 => SFX_SGTATK,
                590 | 710 => SFX_SKLATK,
                648 => SFX_PLASMA,
                685 | 687 | 689 => SFX_RLAUNC,
                _ => 0,
            };
            if snd != 0 {
                self.sound_none(snd);
            }
        }
        let f = &mut self.fin;
        let i = self.infos[CAST[f.castnum].1];
        if !stop && f.castframes == 12 {
            f.castattack = true;
            let (a, b) = if f.castmelee { (i.meleestate, i.missilestate) } else { (i.missilestate, i.meleestate) };
            f.caststate = if a != 0 { a } else { b };
            f.castmelee = !f.castmelee;
        }
        if stop || (f.castattack && (f.castframes == 24 || f.caststate == i.seestate)) {
            f.castattack = false;
            f.castframes = 0;
            f.caststate = i.seestate;
        }
        f.casttics = self.states[f.caststate].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// Returns true if the key was used.
    pub fn f_responder(&mut self, down: bool) -> bool {
        if self.fin.stage != Stage::Cast || !down {
            return false;
        }
        if !self.fin.castdeath {
            let i = self.infos[CAST[self.fin.castnum].1];
            let f = &mut self.fin;
            f.castdeath = true;
            f.caststate = i.deathstate;
            f.casttics = self.states[f.caststate].tics;
            f.castframes = 0;
            f.castattack = false;
            if i.deathsound != 0 {
                self.sound_none(i.deathsound);
            }
        }
        true
    }

    // ---- drawing ----
    pub fn f_drawer(&mut self) {
        match self.fin.stage {
            Stage::Text => self.f_text(),
            Stage::Cast => self.f_cast(),
            Stage::Picture => match self.episode {
                1 => self.draw_name(0, 0, if self.version >= VULT { "CREDIT" } else { "HELP2" }),
                2 => self.draw_name(0, 0, "VICTORY2"),
                3 => self.f_bunny(),
                4 => self.draw_name(0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }
    fn f_text(&mut self) {
        let flat = self.fin.flat.clone();
        tile(&mut self.screen, self.wad.lump(&flat));
        let n = ((self.fin.clock - 10) / 3).max(0) as usize;
        let t: Vec<char> = self.fin.text.chars().take(n).collect();
        let (mut x, mut y) = (10, 10);
        for c in t {
            if c == '\n' {
                x = 10;
                y += 11;
                continue;
            }
            match self.font(c) {
                None => x += 4,
                Some(p) => {
                    if x + p.width > 320 {
                        break;
                    }
                    self.draw_pic(x, y, &p);
                    x += p.width;
                }
            }
        }
    }
    fn f_bunny(&mut self) {
        let (p1, p2) = (self.pic("PFUB2"), self.pic("PFUB1"));
        let c = self.fin.clock;
        let scrolled = (320 - (c - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let s = x + scrolled;
            let (p, col) = if s < 320 { (&p1, s) } else { (&p2, s - 320) };
            let mut o = p.col(col);
            while p.data[o] != 255 {
                let (top, n) = (p.data[o] as usize, p.data[o + 1] as usize);
                for k in 0..n {
                    if top + k < 200 {
                        self.screen[(top + k) * 320 + x as usize] = p.data[o + 3 + k];
                    }
                }
                o += n + 4;
            }
        }
        if c < 1130 {
            return;
        }
        if c < 1180 {
            self.draw_name(108, 68, "END0");
            self.fin.laststage = 0;
            return;
        }
        let n = ((c - 1180) / 5).min(6);
        if n > self.fin.laststage {
            self.sound_none(SFX_PISTOL);
            self.fin.laststage = n;
        }
        self.draw_name(108, 68, &format!("END{}", n));
    }
    fn f_cast(&mut self) {
        let bg = self.deh_extra.get("BGCASTCALL").cloned().unwrap_or("BOSSBACK".into());
        self.draw_name(0, 0, &bg);
        let t = self.txt(CAST[self.fin.castnum].0);
        let mut x = 160 - self.text_width(&t) / 2;
        for c in t.chars() {
            match self.font(c) {
                None => x += 4,
                Some(p) => {
                    self.draw_pic(x, 180, &p);
                    x += p.width;
                }
            }
        }
        let s = self.states[self.fin.caststate];
        let f = self.tex.sprites[s.sprite as usize][(s.frame & 0x7fff) as usize];
        blit(&mut self.screen, 160, 170, &self.tex.pics[f.lump[0] as usize], f.flip[0]);
    }
}
