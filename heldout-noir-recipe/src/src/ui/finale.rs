// Finale: story text, end pictures, the cast of Doom II (chapter 10 §6).
use crate::defs::*;
use crate::game::{Game, SoundOrigin};
use crate::input::*;
use crate::tables::{mt, mus, sfx};

const TEXTSPEED: i32 = 3;
const TEXTWAIT: i32 = 250;

const CAST: [(usize, &str); 17] = [
    (mt::MT_ZOMBIEMAN, "cast zombieman"),
    (mt::MT_SHOTGUN_GUY, "cast shotgun guy"),
    (mt::MT_CHAINGUNNER, "cast chaingunner"),
    (mt::MT_IMP, "cast imp"),
    (mt::MT_DEMON, "cast demon"),
    (mt::MT_LOST_SOUL, "cast lost soul"),
    (mt::MT_CACODEMON, "cast cacodemon"),
    (mt::MT_HELL_KNIGHT, "cast hell knight"),
    (mt::MT_BARON, "cast baron"),
    (mt::MT_ARACHNOTRON, "cast arachnotron"),
    (mt::MT_PAIN_ELEMENTAL, "cast pain elemental"),
    (mt::MT_REVENANT, "cast revenant"),
    (mt::MT_MANCUBUS, "cast mancubus"),
    (mt::MT_ARCH_VILE, "cast arch-vile"),
    (mt::MT_SPIDER_MASTERMIND, "cast spider mastermind"),
    (mt::MT_CYBERDEMON, "cast cyberdemon"),
    (mt::MT_PLAYER, "cast player"),
];

const S_PLAY_ATK1: i32 = 154;

fn cast_sound(st: i32) -> i32 {
    match st {
        154 => sfx::DSHTGN,
        185 => sfx::PISTOL,
        218 => sfx::SHOTGN,
        256 => sfx::VILATK,
        336 => sfx::SKESWG,
        338 => sfx::SKEPCH,
        340 => sfx::SKEATK,
        377 | 380 | 383 => sfx::FIRSHT,
        417 | 418 | 419 => sfx::SHOTGN,
        454 => sfx::CLAW,
        486 => sfx::SGTATK,
        505 | 538 | 567 => sfx::FIRSHT,
        590 => sfx::SKLATK,
        616 | 617 => sfx::SHOTGN,
        648 => sfx::PLASMA,
        685 | 687 | 689 => sfx::RLAUNC,
        710 => sfx::SKLATK,
        _ => 0,
    }
}

#[derive(Default)]
pub struct FinaleState {
    /// 0 text, 1 end picture, 2 cast
    stage: i32,
    count: i32,
    text: Vec<u8>,
    flat: String,
    laststage: i32,
    castnum: usize,
    caststate: i32,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: bool,
    castattacking: bool,
}

impl Game {
    pub fn f_start_finale(&mut self) {
        self.st_level_end();
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let flat_of = |g: &Game, key: &str, def: &str| g.bgflats.get(key).cloned().unwrap_or_else(|| def.to_string());
        let (text, flat);
        if self.is_commercial() {
            self.s_change_music(mus::READ_M as usize, true);
            let prefix = match self.mission {
                GameMission::Plutonia => "finale Plutonia ",
                GameMission::Tnt => "finale TNT ",
                _ => "finale ",
            };
            let (k, fk, fd) = match self.gamemap {
                6 => ("MAP06", "BGFLAT06", "SLIME16"),
                11 => ("MAP11", "BGFLAT11", "RROCK14"),
                20 => ("MAP20", "BGFLAT20", "RROCK07"),
                30 => ("MAP30", "BGFLAT30", "RROCK17"),
                15 => ("MAP15", "BGFLAT15", "RROCK13"),
                31 => ("MAP31", "BGFLAT31", "RROCK19"),
                _ => ("", "", "F_SKY1"),
            };
            text = if k.is_empty() { String::new() } else { self.texts.get(format!("{}{}", prefix, k).as_str()).cloned().unwrap_or_default() };
            flat = if fk.is_empty() { fd.to_string() } else { flat_of(self, fk, fd) };
        } else {
            self.s_change_music(mus::VICTOR as usize, true);
            let (k, fk, fd) = match self.gameepisode {
                1 => ("finale E1", "BGFLATE1", "FLOOR4_8"),
                2 => ("finale E2", "BGFLATE2", "SFLR6_1"),
                3 => ("finale E3", "BGFLATE3", "MFLR8_4"),
                4 => ("finale E4", "BGFLATE4", "MFLR8_3"),
                _ => ("", "", "FLOOR4_8"),
            };
            text = if k.is_empty() { String::new() } else { self.text(k) };
            flat = if fk.is_empty() { fd.to_string() } else { flat_of(self, fk, fd) };
        }
        let f = &mut self.ui.fi;
        f.text = text.into_bytes();
        f.flat = flat;
        f.stage = 0;
        f.count = 0;
    }

    fn f_start_cast(&mut self) {
        self.wipe_pending = true;
        let info = self.mobjinfo[CAST[0].0];
        let f = &mut self.ui.fi;
        f.castnum = 0;
        f.caststate = info.seestate;
        f.casttics = self.states[info.seestate as usize].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.s_change_music(mus::EVIL as usize, true);
    }

    fn f_cast_ticker(&mut self) {
        self.ui.fi.casttics -= 1;
        if self.ui.fi.casttics > 0 {
            return;
        }
        let cur = self.states[self.ui.fi.caststate as usize];
        let mut stop_attack = false;
        if cur.tics == -1 || cur.next == 0 {
            // next character
            let f = &mut self.ui.fi;
            f.castnum += 1;
            f.castdeath = false;
            if f.castnum >= CAST.len() {
                f.castnum = 0;
            }
            let info = self.mobjinfo[CAST[self.ui.fi.castnum].0];
            if info.seesound != 0 {
                self.start_sound(SoundOrigin::None, info.seesound);
            }
            self.ui.fi.caststate = info.seestate;
            self.ui.fi.castframes = 0;
        } else if self.ui.fi.caststate == S_PLAY_ATK1 {
            stop_attack = true;
        } else {
            let st = cur.next;
            self.ui.fi.caststate = st;
            self.ui.fi.castframes += 1;
            let s = cast_sound(st);
            if s != 0 {
                self.start_sound(SoundOrigin::None, s);
            }
        }
        let info = self.mobjinfo[CAST[self.ui.fi.castnum].0];
        if !stop_attack {
            if self.ui.fi.castframes == 12 {
                let f = &mut self.ui.fi;
                f.castattacking = true;
                f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                f.castonmelee = !f.castonmelee;
                if f.caststate == 0 {
                    f.caststate = if f.castonmelee { info.meleestate } else { info.missilestate };
                }
            }
            if self.ui.fi.castattacking && (self.ui.fi.castframes == 24 || self.ui.fi.caststate == info.seestate) {
                stop_attack = true;
            }
        }
        if stop_attack {
            let f = &mut self.ui.fi;
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        let t = self.states[self.ui.fi.caststate as usize].tics;
        self.ui.fi.casttics = if t == -1 { 15 } else { t };
    }

    pub fn f_ticker(&mut self) {
        if self.is_commercial() && self.ui.fi.count > 50 {
            if self.players.iter().any(|p| p.cmd.buttons != 0) {
                if self.gamemap == 30 {
                    self.f_start_cast();
                } else {
                    self.gameaction = GameAction::WorldDone;
                }
            }
        }
        self.ui.fi.count += 1;
        if self.ui.fi.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if self.is_commercial() {
            return;
        }
        if self.ui.fi.stage == 0 && self.ui.fi.count > self.ui.fi.text.len() as i32 * TEXTSPEED + TEXTWAIT {
            self.ui.fi.count = 0;
            self.ui.fi.stage = 1;
            self.wipe_pending = true;
            if self.gameepisode == 3 {
                self.s_change_music(mus::BUNNY as usize, false);
            }
        }
    }

    pub fn f_responder(&mut self, ev: &Event) -> bool {
        if self.ui.fi.stage != 2 {
            return false;
        }
        if ev.kind != EvType::KeyDown {
            return false;
        }
        if self.ui.fi.castdeath {
            return true;
        }
        let info = self.mobjinfo[CAST[self.ui.fi.castnum].0];
        let f = &mut self.ui.fi;
        f.castdeath = true;
        f.caststate = info.deathstate;
        f.casttics = self.states[info.deathstate as usize].tics;
        f.castframes = 0;
        f.castattacking = false;
        if info.deathsound != 0 {
            self.start_sound(SoundOrigin::None, info.deathsound);
        }
        true
    }

    // ---------------- drawing ----------------

    fn f_text_write(&mut self) {
        let flat = self.ui.fi.flat.clone();
        let l = self.lump_num(&flat);
        {
            let src = self.wad.data(l);
            if src.len() >= 4096 {
                for y in 0..200usize {
                    for x in 0..320usize {
                        self.screen[y * 320 + x] = src[((y & 63) << 6) + (x & 63)];
                    }
                }
            }
        }
        let count = ((self.ui.fi.count - 10) / TEXTSPEED).max(0) as usize;
        let text = self.ui.fi.text.clone();
        self.write_text(10, 10, &text, 11, count);
    }

    fn f_bunny_scroll(&mut self) {
        let p1 = self.lump_num("PFUB2");
        let p2 = self.lump_num("PFUB1");
        let scrolled = (320 - (self.ui.fi.count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            if x + scrolled < 320 {
                self.draw_patch_col(x, p1, x + scrolled);
            } else {
                self.draw_patch_col(x, p2, x + scrolled - 320);
            }
        }
        let c = self.ui.fi.count;
        if c < 1130 {
            return;
        }
        if c < 1180 {
            self.draw_patch_name(108, 68, "END0");
            self.ui.fi.laststage = 0;
            return;
        }
        let stage = ((c - 1180) / 5).min(6);
        if stage > self.ui.fi.laststage {
            self.start_sound(SoundOrigin::None, sfx::PISTOL);
            self.ui.fi.laststage = stage;
        }
        self.draw_patch_name(108, 68, &format!("END{}", stage));
    }

    fn f_cast_drawer(&mut self) {
        let back = self.bgflats.get("BGCASTCALL").cloned().unwrap_or_else(|| "BOSSBACK".to_string());
        self.draw_patch_name(0, 0, &back);
        let name = self.text(CAST[self.ui.fi.castnum].1);
        let w = self.string_width(name.as_bytes());
        self.write_text(160 - w / 2, 180, name.as_bytes(), 0, usize::MAX);
        let st = self.states[self.ui.fi.caststate as usize];
        let sprite = st.sprite as usize;
        let frame = (st.frame & 0x7fff) as usize;
        let fr = match self.gfx.sprites.get(sprite).and_then(|s| s.frames.get(frame)) {
            Some(f) => *f,
            None => return,
        };
        if fr.lump[0] < 0 {
            return;
        }
        let lump = self.gfx.firstspritelump + fr.lump[0] as usize;
        if fr.flip[0] {
            self.draw_patch_flipped(160, 170, lump);
        } else {
            self.draw_patch(160, 170, lump);
        }
    }

    pub(crate) fn f_drawer(&mut self) {
        match self.ui.fi.stage {
            2 => self.f_cast_drawer(),
            0 => self.f_text_write(),
            _ => match self.gameepisode {
                1 => {
                    let n = if self.version >= GameVersion::Ultimate { "CREDIT" } else { "HELP2" };
                    self.draw_patch_name(0, 0, n);
                }
                2 => self.draw_patch_name(0, 0, "VICTORY2"),
                3 => self.f_bunny_scroll(),
                4 => self.draw_patch_name(0, 0, "ENDPIC"),
                _ => {}
            },
        }
    }
}
