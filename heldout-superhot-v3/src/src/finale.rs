//! Finale: text screens, pictures and the cast call (spec/10 10.6).
use crate::game::Game;
use crate::gfx::posts;
use crate::tables::*;
use crate::types::*;
use crate::video::{draw_patch, W};

#[derive(Default)]
pub struct Fin {
    pub stage: i32,
    pub count: i32,
    text: String,
    flat: &'static str,
    laststage: i32,
    castnum: usize,
    caststate: usize,
    casttics: i32,
    castdeath: bool,
    castframes: i32,
    castonmelee: bool,
    castattacking: bool,
}

const CAST: [(&str, usize); 17] = [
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

fn cast_sound(st: usize) -> usize {
    match st {
        S_PLAY_ATK1 => sfx_dshtgn,
        S_POSS_ATK2 => sfx_pistol,
        S_SPOS_ATK2 | S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 | S_SPID_ATK2 | S_SPID_ATK3 => sfx_shotgn,
        S_VILE_ATK2 => sfx_vilatk,
        S_SKEL_FIST2 => sfx_skeswg,
        S_SKEL_FIST4 => sfx_skepch,
        S_SKEL_MISS2 => sfx_skeatk,
        S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 | S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => sfx_firsht,
        S_TROO_ATK3 => sfx_claw,
        S_SARG_ATK2 => sfx_sgtatk,
        S_SKULL_ATK2 | S_PAIN_ATK3 => sfx_sklatk,
        S_BSPI_ATK2 => sfx_plasma,
        S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => sfx_rlaunc,
        _ => 0,
    }
}

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GAction::Nothing;
        self.gamestate = GState::Finale;
        self.am.active = false;
        let (flat, key);
        if self.mode == GameMode::Commercial {
            self.s_change_music(mus_read_m);
            (flat, key) = match self.gamemap {
                6 => ("SLIME16", "C1TEXT"),
                11 => ("RROCK14", "C2TEXT"),
                20 => ("RROCK07", "C3TEXT"),
                30 => ("RROCK17", "C4TEXT"),
                15 => ("RROCK13", "C5TEXT"),
                31 => ("RROCK19", "C6TEXT"),
                _ => ("F_SKY1", "C1TEXT"),
            };
        } else {
            self.s_change_music(mus_victor);
            (flat, key) = match self.gameepisode {
                1 => ("FLOOR4_8", "E1TEXT"),
                2 => ("SFLR6_1", "E2TEXT"),
                3 => ("MFLR8_4", "E3TEXT"),
                4 => ("MFLR8_3", "E4TEXT"),
                _ => ("F_SKY1", "C1TEXT"),
            };
        }
        self.fin.flat = flat;
        self.fin.text = self.strings.get(key).cloned().unwrap_or_default();
        self.fin.stage = 0;
        self.fin.count = 0;
    }

    pub fn f_ticker(&mut self) {
        let com = self.mode == GameMode::Commercial;
        if com && self.fin.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.gamemap == 30 {
                self.f_start_cast();
            } else {
                self.gameaction = GAction::WorldDone;
            }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 {
            self.f_cast_ticker();
            return;
        }
        if !com && self.fin.stage == 0 && self.fin.count > self.fin.text.chars().count() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipegamestate = None;
            if self.gameepisode == 3 {
                self.s_change_music(mus_bunny);
            }
        }
    }

    fn f_start_cast(&mut self) {
        self.wipegamestate = None;
        let st = self.mobjinfo[CAST[0].1].seestate;
        let f = &mut self.fin;
        f.castnum = 0;
        f.caststate = st;
        f.casttics = self.states[st].tics;
        f.castdeath = false;
        f.stage = 2;
        f.castframes = 0;
        f.castonmelee = false;
        f.castattacking = false;
        self.s_change_music(mus_evil);
    }

    fn f_cast_ticker(&mut self) {
        self.fin.casttics -= 1;
        if self.fin.casttics > 0 {
            return;
        }
        let cur = self.states[self.fin.caststate];
        let mut stop = false;
        if cur.tics == -1 || cur.next == 0 {
            self.fin.castnum = (self.fin.castnum + 1) % CAST.len();
            self.fin.castdeath = false;
            let i = self.mobjinfo[CAST[self.fin.castnum].1];
            self.s_start(Origin::None, i.seesound);
            self.fin.caststate = i.seestate;
            self.fin.castframes = 0;
        } else if self.fin.caststate == S_PLAY_ATK1 {
            stop = true;
        } else {
            self.fin.caststate = cur.next;
            self.fin.castframes += 1;
            self.s_start(Origin::None, cast_sound(cur.next));
        }
        let i = self.mobjinfo[CAST[self.fin.castnum].1];
        let f = &mut self.fin;
        if !stop {
            if f.castframes == 12 {
                f.castattacking = true;
                f.caststate = if f.castonmelee { i.meleestate } else { i.missilestate };
                f.castonmelee = !f.castonmelee;
                if f.caststate == 0 {
                    f.caststate = if f.castonmelee { i.meleestate } else { i.missilestate };
                }
            }
            stop = f.castattacking && (f.castframes == 24 || f.caststate == i.seestate);
        }
        if stop {
            f.castattacking = false;
            f.castframes = 0;
            f.caststate = i.seestate;
        }
        f.casttics = self.states[f.caststate].tics;
        if f.casttics == -1 {
            f.casttics = 15;
        }
    }

    /// F_Responder for a key press; true when eaten
    pub fn f_key(&mut self) -> bool {
        if self.fin.stage != 2 {
            return false;
        }
        if self.fin.castdeath {
            return true;
        }
        let i = self.mobjinfo[CAST[self.fin.castnum].1];
        let f = &mut self.fin;
        f.castdeath = true;
        f.caststate = i.deathstate;
        f.casttics = self.states[f.caststate].tics;
        f.castframes = 0;
        f.castattacking = false;
        self.s_start(Origin::None, i.deathsound);
        true
    }

    pub fn f_drawer(&mut self) {
        match self.fin.stage {
            0 => self.f_text_write(),
            1 => match self.gameepisode {
                1 => {
                    let n = if self.ver >= Ver::Ultimate { "CREDIT" } else { "HELP2" };
                    self.patch(0, 0, n)
                }
                2 => self.patch(0, 0, "VICTORY2"),
                3 => self.f_bunny(),
                _ => self.patch(0, 0, "ENDPIC"),
            },
            _ => self.f_cast_drawer(),
        }
    }

    fn f_text_write(&mut self) {
        let flat = self.wad.get(self.fin.flat);
        for (i, d) in self.v.screen.iter_mut().enumerate() {
            let (x, y) = (i % 320, i / 320);
            *d = flat[(y & 63) * 64 + (x & 63)];
        }
        let count = ((self.fin.count - 10) / 3).max(0) as usize;
        let text = self.fin.text.clone();
        let (mut cx, mut cy) = (10, 10);
        for c in text.chars().take(count) {
            if c == '\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            let c = if (c as u32) < 256 { c as u32 as u8 } else { b' ' };
            match self.font_width(c) {
                None => cx += 4,
                Some(w) => {
                    if cx + w > W {
                        break;
                    }
                    self.patch(cx, cy, &format!("STCFN{:03}", c.to_ascii_uppercase()));
                    cx += w;
                }
            }
        }
    }

    fn f_bunny(&mut self) {
        let n = self.fin.count;
        let scrolled = (320 - (n - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (p, c) = if x + scrolled < 320 { ("PFUB2", x + scrolled) } else { ("PFUB1", x + scrolled - 320) };
            for (top, px) in posts(self.wad.get(p), c as usize) {
                for (k, &v) in px.iter().enumerate() {
                    if let Some(d) = self.v.screen.get_mut(((top + k as i32) * 320 + x) as usize) {
                        *d = v;
                    }
                }
            }
        }
        if n < 1130 {
            return;
        }
        if n < 1180 {
            self.patch(108, 68, "END0");
            self.fin.laststage = 0;
            return;
        }
        let stage = ((n - 1180) / 5).min(6);
        if stage > self.fin.laststage {
            self.s_start(Origin::None, sfx_pistol);
            self.fin.laststage = stage;
        }
        self.patch(108, 68, &format!("END{stage}"));
    }

    fn f_cast_drawer(&mut self) {
        self.patch(0, 0, "BOSSBACK");
        let name = self.strings.get(CAST[self.fin.castnum].0).cloned().unwrap_or_default();
        let w: i32 = name.bytes().map(|c| self.font_width(c).unwrap_or(4)).sum();
        self.draw_text_line(160 - w / 2, 180, &name, false);
        let st = self.states[self.fin.caststate];
        if let Some(f) = self.gfx.sprites[st.sprite as usize].get((st.frame & 0x7FFF) as usize) {
            let l = self.gfx.firstsprite + f.lump[0] as usize;
            draw_patch(&mut self.v.screen, self.wad.data(l), 160, 170, f.flip[0]);
        }
    }
}
