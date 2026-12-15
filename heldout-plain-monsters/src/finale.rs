//! Finale screens (spec/10 §10.6).
use crate::game::*;
use crate::sound::Origin;
use crate::tables::*;
use crate::wad::i16at;

#[derive(Default)]
pub struct Finale {
    pub stage: i32,
    count: i32,
    flat: &'static str,
    text: String,
    laststage: i32,
    castnum: usize,
    caststate: i32,
    casttics: i32,
    castframes: i32,
    castdeath: bool,
    castonmelee: bool,
    castattacking: bool,
}
const CAST: [(&str, i32); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED),
    ("CC_SHOTGUN", MT_SHOTGUY),
    ("CC_HEAVY", MT_CHAINGUY),
    ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT),
    ("CC_LOST", MT_SKULL),
    ("CC_CACO", MT_HEAD),
    ("CC_HELL", MT_KNIGHT),
    ("CC_BARON", MT_BRUISER),
    ("CC_ARACH", MT_BABY),
    ("CC_PAIN", MT_PAIN),
    ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO),
    ("CC_ARCH", MT_VILE),
    ("CC_SPIDER", MT_SPIDER),
    ("CC_CYBER", MT_CYBORG),
    ("CC_HERO", MT_PLAYER),
];
fn cast_sound(state: i32) -> i32 {
    match state {
        S_PLAY_ATK1 => SFX_DSHTGN,
        S_POSS_ATK2 => SFX_PISTOL,
        S_SPOS_ATK2 | S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 | S_SPID_ATK2 | S_SPID_ATK3 => SFX_SHOTGN,
        S_VILE_ATK2 => SFX_VILATK,
        S_SKEL_FIST2 => SFX_SKESWG,
        S_SKEL_FIST4 => SFX_SKEPCH,
        S_SKEL_MISS2 => SFX_SKEATK,
        S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 | S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => SFX_FIRSHT,
        S_TROO_ATK3 => SFX_CLAW,
        S_SARG_ATK2 => SFX_SGTATK,
        S_SKULL_ATK2 | S_PAIN_ATK3 => SFX_SKLATK,
        S_BSPI_ATK2 => SFX_PLASMA,
        S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => SFX_RLAUNC,
        _ => SFX_NONE,
    }
}
impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let com = self.commercial();
        self.s_change_music(if com { MUS_READ_M } else { MUS_VICTOR }, true);
        let (flat, text) = if com {
            match self.gamemap {
                6 => ("SLIME16", "C1TEXT"),
                11 => ("RROCK14", "C2TEXT"),
                20 => ("RROCK07", "C3TEXT"),
                30 => ("RROCK17", "C4TEXT"),
                15 => ("RROCK13", "C5TEXT"),
                31 => ("RROCK19", "C6TEXT"),
                _ => ("F_SKY1", "C1TEXT"),
            }
        } else {
            match self.gameepisode {
                1 => ("FLOOR4_8", "E1TEXT"),
                2 => ("SFLR6_1", "E2TEXT"),
                3 => ("MFLR8_4", "E3TEXT"),
                _ => ("MFLR8_3", "E4TEXT"),
            }
        };
        self.fin = Finale { flat, text: self.string(text), laststage: self.fin.laststage, ..Default::default() };
    }
    pub fn f_ticker(&mut self) {
        let com = self.commercial();
        if com && self.fin.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.gamemap == 30 {
                self.f_start_cast();
            } else {
                self.gameaction = GameAction::WorldDone;
            }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 {
            self.f_cast_ticker();
        } else if !com && self.fin.stage == 0 && self.fin.count > self.fin.text.len() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipe_pending = true;
            if self.gameepisode == 3 {
                self.s_change_music(MUS_BUNNY, false);
            }
        }
    }
    fn f_start_cast(&mut self) {
        self.wipe_pending = true;
        let f = &mut self.fin;
        f.castnum = 0;
        f.caststate = self.info[CAST[0].1 as usize].seestate;
        f.casttics = self.states[f.caststate as usize].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.s_change_music(MUS_EVIL, true);
    }
    fn f_cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let cur = &self.states[self.fin.caststate as usize];
        let mut stop = false;
        if cur.tics == -1 || cur.next == S_NULL {
            self.fin.castnum = (self.fin.castnum + 1) % CAST.len();
            self.fin.castdeath = false;
            let info = &self.info[CAST[self.fin.castnum].1 as usize];
            let sound = info.seesound;
            self.fin.caststate = info.seestate;
            self.fin.castframes = 0;
            if sound != 0 {
                self.s_start_sound(Origin::None, sound);
            }
        } else if self.fin.caststate == S_PLAY_ATK1 {
            stop = true;
        } else {
            let st = cur.next;
            self.fin.caststate = st;
            self.fin.castframes += 1;
            if cast_sound(st) != SFX_NONE {
                self.s_start_sound(Origin::None, cast_sound(st));
            }
        }
        let info = &self.info[CAST[self.fin.castnum].1 as usize];
        let f = &mut self.fin;
        if !stop && f.castframes == 12 {
            f.castattacking = true;
            let pick = |m: bool| if m { info.meleestate } else { info.missilestate };
            f.caststate = pick(f.castonmelee);
            f.castonmelee = !f.castonmelee;
            if f.caststate == S_NULL {
                f.caststate = pick(f.castonmelee);
            }
        }
        if stop || (f.castattacking && (f.castframes == 24 || f.caststate == info.seestate)) {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = info.seestate;
        }
        f.casttics = self.states[f.caststate as usize].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }
    /// Key pressed during the finale; true if eaten.
    pub fn f_responder(&mut self) -> bool {
        if self.fin.stage != 2 {
            return false;
        }
        if !self.fin.castdeath {
            let info = &self.info[CAST[self.fin.castnum].1 as usize];
            let f = &mut self.fin;
            f.castdeath = true;
            f.caststate = info.deathstate;
            f.casttics = self.states[f.caststate as usize].tics;
            f.castframes = 0;
            f.castattacking = false;
            let s = info.deathsound;
            if s != 0 {
                self.s_start_sound(Origin::None, s);
            }
        }
        true
    }

    // ------------------------------------------------------------ drawing
    pub fn f_drawer(&mut self) {
        match self.fin.stage {
            2 => {
                self.draw(0, 0, "BOSSBACK");
                let name = self.string(CAST[self.fin.castnum].0);
                let w = self.string_width(&name);
                self.draw_text(160 - w / 2, 180, &name);
                let st = &self.states[self.fin.caststate as usize];
                let fr = self.res.sprites[st.sprite as usize][(st.frame & 0x7fff) as usize];
                let lump = fr.lump[0] as usize + self.res.firstsprite;
                self.r.draw_patch(160, 170, 0, self.wad.data(lump), fr.flip[0]);
            }
            0 => self.f_text_write(),
            _ => match self.gameepisode {
                1 => self.draw(0, 0, if self.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" }),
                2 => self.draw(0, 0, "VICTORY2"),
                3 => self.f_bunny(),
                _ => self.draw(0, 0, "ENDPIC"),
            },
        }
    }
    fn f_text_write(&mut self) {
        let flat = self.wad.lump(self.fin.flat);
        for (i, p) in self.r.screens[0].iter_mut().enumerate() {
            let (x, y) = (i % 320, i / 320);
            *p = flat[(y & 63) * 64 + (x & 63)];
        }
        let (mut cx, mut cy) = (10, 10);
        let n = ((self.fin.count - 10) / 3).max(0) as usize;
        for c in self.fin.text.clone().chars().take(n) {
            if c == '\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            match self.glyph(c) {
                None => cx += 4,
                Some((name, w)) => {
                    if cx + w > 320 {
                        break;
                    }
                    self.draw(cx, cy, &name);
                    cx += w;
                }
            }
        }
    }
    fn f_bunny(&mut self) {
        let count = self.fin.count;
        let scrolled = (320 - (count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let s = x + scrolled;
            let (name, col) = if s < 320 { ("PFUB2", s) } else { ("PFUB1", s - 320) };
            let d = self.wad.lump(name);
            if col < i16at(d, 0) as i32 {
                let scr = &mut self.r.screens[0];
                crate::resource::posts(d, crate::resource::column_ofs(d, col), |top, px| {
                    for (k, &v) in px.iter().enumerate().take(200usize.saturating_sub(top)) {
                        scr[(top + k) * 320 + x as usize] = v;
                    }
                });
            }
        }
        if count < 1130 {
            return;
        }
        if count < 1180 {
            self.draw(108, 68, "END0");
            self.fin.laststage = 0;
            return;
        }
        let stage = ((count - 1180) / 5).min(6);
        if stage > self.fin.laststage {
            self.s_start_sound(Origin::None, SFX_PISTOL);
            self.fin.laststage = stage;
        }
        self.draw(108, 68, &format!("END{stage}"));
    }
}
