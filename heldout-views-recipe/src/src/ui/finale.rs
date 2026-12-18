//! Finale: text screens, end pictures, cast (chapter 10 §6).
use super::*;
use crate::sound::*;

#[derive(Default)]
pub struct FinaleState {
    pub stage: i32,
    pub count: i32,
    pub text: String,
    pub flat: String,
    pub laststage: i32,
    pub castnum: usize,
    pub caststate: i32,
    pub casttics: i32,
    pub castdeath: bool,
    pub castframes: i32,
    pub castonmelee: bool,
    pub castattacking: bool,
}

const CAST: [(usize, &str); 17] = [
    (1, "cast zombieman"),
    (2, "cast shotgun guy"),
    (10, "cast chaingunner"),
    (11, "cast imp"),
    (12, "cast demon"),
    (18, "cast lost soul"),
    (14, "cast cacodemon"),
    (17, "cast hell knight"),
    (15, "cast baron"),
    (20, "cast arachnotron"),
    (22, "cast pain elemental"),
    (5, "cast revenant"),
    (8, "cast mancubus"),
    (3, "cast arch-vile"),
    (19, "cast spider mastermind"),
    (21, "cast cyberdemon"),
    (0, "cast player"),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.ui.viewactive = false;
        self.ui.automapactive = false;
        let (key, flat, bg) = if self.mode == Mode::Commercial {
            self.s_start_music("read_m", true);
            let (f, bg) = match self.map {
                6 => ("slime16", "BGFLAT06"),
                11 => ("rrock14", "BGFLAT11"),
                20 => ("rrock07", "BGFLAT20"),
                30 => ("rrock17", "BGFLAT30"),
                15 => ("rrock13", "BGFLAT15"),
                31 => ("rrock19", "BGFLAT31"),
                _ => ("slime16", "BGFLAT06"),
            };
            let pre = match self.mission {
                Mission::Plutonia => "Plutonia ",
                Mission::Tnt => "TNT ",
                _ => "",
            };
            (format!("finale {}MAP{:02}", pre, self.map), f, bg)
        } else {
            self.s_start_music("victor", true);
            let (f, bg) = match self.episode {
                1 => ("floor4_8", "BGFLATE1"),
                2 => ("sflr6_1", "BGFLATE2"),
                3 => ("mflr8_4", "BGFLATE3"),
                _ => ("mflr8_3", "BGFLATE4"),
            };
            (format!("finale E{}", self.episode.clamp(1, 4)), f, bg)
        };
        self.ui.fi.text = self.text(&key);
        self.ui.fi.flat = self.d.bgflats.get(bg).cloned().unwrap_or_else(|| flat.to_string());
        self.ui.fi.stage = 0;
        self.ui.fi.count = 0;
    }

    fn f_start_cast(&mut self) {
        self.ui.force_wipe = true;
        let f = &mut self.ui.fi;
        f.castnum = 0;
        f.caststate = self.d.mobjinfo[CAST[0].0].seestate;
        f.casttics = self.d.states[f.caststate as usize].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.s_start_music("evil", true);
    }

    pub fn f_ticker(&mut self) {
        if self.mode == Mode::Commercial && self.ui.fi.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.map == 30 {
                self.f_start_cast();
            } else {
                self.gameaction = GameAction::WorldDone;
            }
        }
        self.ui.fi.count += 1;
        if self.ui.fi.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.mode == Mode::Commercial {
            return;
        }
        if self.ui.fi.stage == 0 && self.ui.fi.count > self.ui.fi.text.len() as i32 * 3 + 250 {
            self.ui.fi.count = 0;
            self.ui.fi.stage = 1;
            self.ui.force_wipe = true;
            if self.episode == 3 {
                self.s_start_music("bunny", true);
            }
        }
    }

    fn f_cast_ticker(&mut self) {
        self.ui.fi.casttics -= 1;
        if self.ui.fi.casttics > 0 {
            return;
        }
        let mut stop_attack = false;
        let cs = self.d.states[self.ui.fi.caststate as usize];
        if cs.tics == -1 || cs.next == 0 {
            let f = &mut self.ui.fi;
            f.castnum = (f.castnum + 1) % CAST.len();
            f.castdeath = false;
            let info = self.d.mobjinfo[CAST[f.castnum].0].clone();
            if info.seesound != 0 {
                self.start_sound_none(info.seesound);
            }
            self.ui.fi.caststate = info.seestate;
            self.ui.fi.castframes = 0;
        } else {
            if self.ui.fi.caststate == 154 {
                stop_attack = true;
            } else {
                let st = cs.next;
                self.ui.fi.caststate = st;
                self.ui.fi.castframes += 1;
                let sfx = match st {
                    154 => SFX_DSHTGN,
                    185 => SFX_PISTOL,
                    218 => SFX_SHOTGN,
                    256 => SFX_VILATK,
                    336 => SFX_SKESWG,
                    338 => SFX_SKEPCH,
                    340 => SFX_SKEATK,
                    377 | 380 | 383 => SFX_FIRSHT,
                    417..=419 => SFX_SHOTGN,
                    454 => SFX_CLAW,
                    486 => SFX_SGTATK,
                    505 | 538 | 567 => SFX_FIRSHT,
                    590 => SFX_SKLATK,
                    616 | 617 => SFX_SHOTGN,
                    648 => SFX_PLASMA,
                    685 | 687 | 689 => SFX_RLAUNC,
                    710 => SFX_SKLATK,
                    _ => 0,
                };
                if sfx != 0 {
                    self.start_sound_none(sfx);
                }
            }
        }
        let info = self.d.mobjinfo[CAST[self.ui.fi.castnum].0].clone();
        if !stop_attack && self.ui.fi.castframes == 12 {
            let f = &mut self.ui.fi;
            f.castattacking = true;
            f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
            f.castonmelee = !f.castonmelee;
            if f.caststate == 0 {
                f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
            }
        }
        let f = &mut self.ui.fi;
        if stop_attack || (f.castattacking && (f.castframes == 24 || f.caststate == info.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.d.states[f.caststate as usize].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// F_Responder
    pub fn f_responder(&mut self, ev: crate::game::flow::Event) -> bool {
        if self.ui.fi.stage != 2 {
            return false;
        }
        if !matches!(ev, crate::game::flow::Event::KeyDown(_)) {
            return false;
        }
        if self.ui.fi.castdeath {
            return true;
        }
        let info = self.d.mobjinfo[CAST[self.ui.fi.castnum].0].clone();
        let f = &mut self.ui.fi;
        f.castdeath = true;
        f.caststate = info.deathstate;
        f.casttics = self.d.states[f.caststate as usize].tics;
        f.castframes = 0;
        f.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound_none(info.deathsound);
        }
        true
    }

    fn f_text(&mut self, scr: &mut Scr, x0: i32, y0: i32, s: &str, n: usize, dy: i32) {
        let (mut x, mut y) = (x0, y0);
        for b in s.bytes().take(n) {
            if b == b'\n' {
                x = x0;
                y += dy;
                continue;
            }
            match self.font_char(b) {
                Some(p) => {
                    let w = p.width();
                    if x + w > 320 {
                        break;
                    }
                    scr.draw_patch(x, y, &p, false);
                    x += w;
                }
                None => x += 4,
            }
        }
    }

    pub fn f_drawer(&mut self, scr: &mut Scr) {
        match self.ui.fi.stage {
            2 => {
                let bg = self.d.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "bossback".into());
                let b = self.patch(&bg);
                scr.draw_patch(0, 0, &b, false);
                let name = self.text(CAST[self.ui.fi.castnum].1);
                let w = self.text_width(&name);
                self.f_text(scr, 160 - w / 2, 180, &name, usize::MAX, 0);
                let st = self.d.states[self.ui.fi.caststate as usize];
                let fr = &self.res.sprites[st.sprite as usize].frames[(st.frame & 0x7fff) as usize];
                let (lump, flip) = (fr.lump[0], fr.flip[0]);
                let p = self.res.sprite_patch(lump);
                scr.draw_patch(160, 170, &p, flip);
            }
            0 => {
                let fl = self.ui.fi.flat.clone();
                let n = self.res.flat_num(&fl);
                let data = self.res.flat_data(self.flattranslation.get(n as usize).copied().unwrap_or(n)).to_vec();
                let _ = &data;
                let data = self.res.flat_data(n).to_vec();
                scr.fill_flat(&data, 0, 0, 320, 200);
                let count = ((self.ui.fi.count - 10) / 3).max(0) as usize;
                let t = self.ui.fi.text.clone();
                self.f_text(scr, 10, 10, &t, count, 11);
            }
            _ => match self.episode {
                1 => {
                    let n = if self.mode == Mode::Retail { "credit" } else { "help2" };
                    let p = self.patch(n);
                    scr.draw_patch(0, 0, &p, false);
                }
                2 => {
                    let p = self.patch("victory2");
                    scr.draw_patch(0, 0, &p, false);
                }
                3 => self.f_bunny(scr),
                4 => {
                    let p = self.patch("endpic");
                    scr.draw_patch(0, 0, &p, false);
                }
                _ => {}
            },
        }
    }

    fn f_bunny(&mut self, scr: &mut Scr) {
        let p1 = self.patch("pfub2");
        let p2 = self.patch("pfub1");
        let scrolled = (320 - (self.ui.fi.count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (p, col) = if x + scrolled < 320 { (&p1, x + scrolled) } else { (&p2, x + scrolled - 320) };
            let d = &p.data;
            let mut pos = p.colofs(col);
            while pos < d.len() && d[pos] != 0xff {
                let top = d[pos] as usize;
                let len = *d.get(pos + 1).unwrap_or(&0) as usize;
                for i in 0..len {
                    if top + i < 200 {
                        scr.put(x as usize, top + i, *d.get(pos + 3 + i).unwrap_or(&0));
                    }
                }
                pos += len + 4;
            }
        }
        let c = self.ui.fi.count;
        if c < 1130 {
            return;
        }
        if c < 1180 {
            let p = self.patch("end0");
            scr.draw_patch(108, 68, &p, false);
            self.ui.fi.laststage = 0;
            return;
        }
        let stage = ((c - 1180) / 5).min(6);
        if stage > self.ui.fi.laststage {
            self.start_sound_none(SFX_PISTOL);
            self.ui.fi.laststage = stage;
        }
        let p = self.patch(&format!("end{}", stage));
        scr.draw_patch(108, 68, &p, false);
    }
}
