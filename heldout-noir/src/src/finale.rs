//! Finale: text, art screens, bunny scroll, cast call (spec 10 §10.6).
use crate::game::*;
use crate::hud::font;
use crate::tables::*;
use crate::video::*;
use crate::wad::*;

#[derive(Default)]
pub struct Finale {
    pub stage: i32,
    count: i32,
    text: String,
    flat: &'static str,
    laststage: i32,
    castnum: usize,
    state: usize,
    tics: i32,
    death: bool,
    frames: i32,
    onmelee: bool,
    attacking: bool,
}

const CAST: [(&str, usize); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED), ("CC_SHOTGUN", MT_SHOTGUY), ("CC_HEAVY", MT_CHAINGUY), ("CC_IMP", MT_TROOP),
    ("CC_DEMON", MT_SERGEANT), ("CC_LOST", MT_SKULL), ("CC_CACO", MT_HEAD), ("CC_HELL", MT_KNIGHT), ("CC_BARON", MT_BRUISER),
    ("CC_ARACH", MT_BABY), ("CC_PAIN", MT_PAIN), ("CC_REVEN", MT_UNDEAD), ("CC_MANCU", MT_FATSO), ("CC_ARCH", MT_VILE),
    ("CC_SPIDER", MT_SPIDER), ("CC_CYBER", MT_CYBORG), ("CC_HERO", MT_PLAYER),
];

impl Game {
    pub fn f_start_finale(&mut self) {
        self.gameaction = GameAction::Nothing;
        self.gamestate = GameState::Finale;
        self.viewactive = false;
        self.automapactive = false;
        let (flat, text) = if self.commercial() {
            match self.gamemap {
                11 => ("RROCK14", "C2TEXT"),
                20 => ("RROCK07", "C3TEXT"),
                30 => ("RROCK17", "C4TEXT"),
                15 => ("RROCK13", "C5TEXT"),
                31 => ("RROCK19", "C6TEXT"),
                _ => ("SLIME16", "C1TEXT"),
            }
        } else {
            match self.gameepisode {
                2 => ("SFLR6_1", "E2TEXT"),
                3 => ("MFLR8_4", "E3TEXT"),
                4 => ("MFLR8_3", "E4TEXT"),
                _ => ("FLOOR4_8", "E1TEXT"),
            }
        };
        self.change_music(if self.commercial() { mus_read_m } else { mus_victor }, true);
        self.fin.flat = flat;
        self.fin.text = self.text(text);
        self.fin.stage = 0;
        self.fin.count = 0;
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
            return;
        }
        if !com && self.fin.stage == 0 && self.fin.count > self.fin.text.chars().count() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.wipegamestate = None;
            if self.gameepisode == 3 {
                self.change_music(mus_bunny, false);
            }
        }
    }

    fn cast_info(&self) -> &MobjInfo {
        &self.mobjinfo[CAST[self.fin.castnum].1]
    }

    fn f_start_cast(&mut self) {
        self.wipegamestate = None;
        self.fin.castnum = 0;
        self.fin.state = self.cast_info().seestate;
        self.fin.tics = self.states[self.fin.state].tics;
        self.fin.death = false;
        self.fin.stage = 2;
        self.fin.frames = 0;
        self.fin.onmelee = false;
        self.fin.attacking = false;
        self.change_music(mus_evil, true);
    }

    fn f_cast_ticker(&mut self) {
        self.fin.tics -= 1;
        if self.fin.tics > 0 {
            return;
        }
        let st = self.states[self.fin.state].clone();
        let mut stop = false;
        if st.tics == -1 || st.next == 0 {
            self.fin.castnum = (self.fin.castnum + 1) % CAST.len();
            self.fin.death = false;
            let (see, seestate) = (self.cast_info().seesound, self.cast_info().seestate);
            if see != 0 {
                self.sound(Org::None, see);
            }
            self.fin.state = seestate;
            self.fin.frames = 0;
        } else if self.fin.state == S_PLAY_ATK1 {
            stop = true;
        } else {
            self.fin.state = st.next;
            self.fin.frames += 1;
            let sfx = match st.next {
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
            };
            if sfx != 0 {
                self.sound(Org::None, sfx);
            }
        }
        let (see, melee, missile) = (self.cast_info().seestate, self.cast_info().meleestate, self.cast_info().missilestate);
        if !stop {
            if self.fin.frames == 12 {
                self.fin.attacking = true;
                self.fin.state = if self.fin.onmelee { melee } else { missile };
                self.fin.onmelee = !self.fin.onmelee;
                if self.fin.state == 0 {
                    self.fin.state = if self.fin.onmelee { melee } else { missile };
                }
            }
            stop = self.fin.attacking && (self.fin.frames == 24 || self.fin.state == see);
        }
        if stop {
            self.fin.attacking = false;
            self.fin.frames = 0;
            self.fin.state = see;
        }
        self.fin.tics = self.states[self.fin.state].tics;
        if self.fin.tics == -1 {
            self.fin.tics = 15;
        }
    }

    /// F_CastResponder, for a key press.
    pub fn f_key(&mut self) -> bool {
        if self.fin.stage != 2 {
            return false;
        }
        if !self.fin.death {
            self.fin.death = true;
            let (ds, snd) = (self.cast_info().deathstate, self.cast_info().deathsound);
            self.fin.state = ds;
            self.fin.tics = self.states[ds].tics;
            self.fin.frames = 0;
            self.fin.attacking = false;
            if snd != 0 {
                self.sound(Org::None, snd);
            }
        }
        true
    }

    pub fn f_drawer(&mut self, v: &mut Video, r: &crate::render::Render) {
        match self.fin.stage {
            0 => self.f_text(v),
            2 => self.f_cast_drawer(v, r),
            _ => {
                let n = match self.gameepisode {
                    1 => if self.gamemode == GameMode::Retail { "CREDIT" } else { "HELP2" },
                    2 => "VICTORY2",
                    3 => return self.f_bunny(v),
                    _ => "ENDPIC",
                };
                v.named(self, 0, 0, 0, n);
            }
        }
    }

    fn f_text(&self, v: &mut Video) {
        v.tile_flat(0, self.res.wad.lump(self.fin.flat), SH);
        let (mut cx, mut cy) = (10, 10);
        let count = ((self.fin.count - 10) / 3).max(0) as usize;
        for c in self.fin.text.chars().take(count) {
            if c == '\n' {
                cx = 10;
                cy += 11;
                continue;
            }
            match font(self, c.to_ascii_uppercase()) {
                None => cx += 4,
                Some(f) => {
                    let w = i16le(f, 0);
                    if cx + w > 320 {
                        break;
                    }
                    v.patch(cx, cy, 0, f);
                    cx += w;
                }
            }
        }
    }

    fn f_bunny(&mut self, v: &mut Video) {
        let res = self.res.clone();
        let (p1, p2) = (res.wad.lump("PFUB2"), res.wad.lump("PFUB1"));
        let c = self.fin.count;
        let scrolled = (320 - (c - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (p, col) = if x + scrolled < 320 { (p1, x + scrolled) } else { (p2, x + scrolled - 320) };
            let mut o = i32le(p, 8 + col as usize * 4) as usize;
            while p[o] != 0xFF {
                let (top, len) = (p[o] as usize, p[o + 1] as usize);
                for k in 0..len {
                    v.screens[0][(top + k) * SW + x as usize] = p[o + 3 + k];
                }
                o += len + 4;
            }
        }
        if c < 1130 {
            return;
        }
        let mut stage = 0;
        if c < 1180 {
            self.fin.laststage = 0;
        } else {
            stage = ((c - 1180) / 5).min(6);
            if stage > self.fin.laststage {
                self.sound(Org::None, sfx_pistol);
                self.fin.laststage = stage;
            }
        }
        v.named(self, 108, 68, 0, &format!("END{}", stage));
    }

    fn f_cast_drawer(&self, v: &mut Video, r: &crate::render::Render) {
        v.named(self, 0, 0, 0, "BOSSBACK");
        let name = self.text(CAST[self.fin.castnum].0);
        let glyphs: Vec<_> = name.chars().map(|c| font(self, c.to_ascii_uppercase())).collect();
        let w = |g: &Option<&[u8]>| g.map_or(4, |f| i16le(f, 0));
        let mut cx = 160 - glyphs.iter().map(w).sum::<i32>() / 2;
        for g in &glyphs {
            if let Some(f) = g {
                v.patch(cx, 180, 0, f);
            }
            cx += w(g);
        }
        let s = &self.states[self.fin.state];
        let (lump, flip) = r.sprite_lump0(s.sprite, s.frame);
        let p = self.res.wad.data(lump);
        if flip {
            v.patch_flipped(160, 170, 0, p);
        } else {
            v.patch(160, 170, 0, p);
        }
    }
}
