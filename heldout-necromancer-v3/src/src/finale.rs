//! Finale: text screens, art screens, bunny scroll and cast call (spec 10 §10.6).
use crate::game::*;
use crate::tables::*;
use crate::wad::*;

const CAST: [(&str, i32); 17] = [
    ("CC_ZOMBIE", MT_POSSESSED), ("CC_SHOTGUN", MT_SHOTGUY), ("CC_HEAVY", MT_CHAINGUY), ("CC_IMP", MT_TROOP), ("CC_DEMON", MT_SERGEANT),
    ("CC_LOST", MT_SKULL), ("CC_CACO", MT_HEAD), ("CC_HELL", MT_KNIGHT), ("CC_BARON", MT_BRUISER), ("CC_ARACH", MT_BABY),
    ("CC_PAIN", MT_PAIN), ("CC_REVEN", MT_UNDEAD), ("CC_MANCU", MT_FATSO), ("CC_ARCH", MT_VILE), ("CC_SPIDER", MT_SPIDER),
    ("CC_CYBER", MT_CYBORG), ("CC_HERO", MT_PLAYER),
];

pub struct Finale {
    pub stage: i32, pub count: i32, text: String, flat: &'static str, laststage: i32,
    num: usize, state: i32, tics: i32, death: bool, frames: i32, onmelee: bool, attacking: bool,
}
impl Finale {
    pub fn new() -> Finale {
        Finale { stage: 0, count: 0, text: String::new(), flat: "", laststage: 0, num: 0, state: 0, tics: 0, death: false, frames: 0, onmelee: false, attacking: false }
    }
}

impl Game {
    pub fn f_start(&mut self) {
        self.gameaction = GA::Nothing;
        self.gamestate = GS_FINALE;
        self.viewactive = false;
        self.automapactive = false;
        let (flat, text) = if self.gamemode == COMMERCIAL {
            self.change_music(mus_read_m);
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
            self.change_music(mus_victor);
            match self.gameepisode {
                1 => ("FLOOR4_8", "E1TEXT"),
                2 => ("SFLR6_1", "E2TEXT"),
                3 => ("MFLR8_4", "E3TEXT"),
                _ => ("MFLR8_3", "E4TEXT"),
            }
        };
        self.fin.flat = flat;
        self.fin.text = self.s(text);
        self.fin.stage = 0;
        self.fin.count = 0;
    }
    pub fn f_ticker(&mut self) {
        let com = self.gamemode == COMMERCIAL;
        if com && self.fin.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.gamemap == 30 { self.start_cast(); } else { self.gameaction = GA::WorldDone; }
        }
        self.fin.count += 1;
        if self.fin.stage == 2 { self.cast_ticker(); return; }
        if com { return; }
        if self.fin.stage == 0 && self.fin.count > self.fin.text.chars().count() as i32 * 3 + 250 {
            self.fin.count = 0;
            self.fin.stage = 1;
            self.disp.forcewipe = true;
            if self.gameepisode == 3 { self.change_music(mus_bunny); }
        }
    }
    fn start_cast(&mut self) {
        self.disp.forcewipe = true;
        self.fin.stage = 2;
        self.fin.num = 0;
        self.fin.state = self.info[CAST[0].1 as usize].seestate;
        self.fin.tics = self.states[self.fin.state as usize].tics;
        self.fin.death = false;
        self.fin.frames = 0;
        self.fin.onmelee = false;
        self.fin.attacking = false;
        self.change_music(mus_evil);
    }
    fn cast_ticker(&mut self) {
        self.fin.tics -= 1;
        if self.fin.tics > 0 { return; }
        let st = self.states[self.fin.state as usize];
        let mut stop = false;
        if st.tics == -1 || st.next == 0 {
            self.fin.num = (self.fin.num + 1) % CAST.len();
            self.fin.death = false;
            let i = self.info[CAST[self.fin.num].1 as usize];
            if i.seesound != 0 { self.start_sound(Origin::None, i.seesound); }
            self.fin.state = i.seestate;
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
            if sfx != 0 { self.start_sound(Origin::None, sfx); }
        }
        let i = self.info[CAST[self.fin.num].1 as usize];
        let f = &mut self.fin;
        if !stop {
            if f.frames == 12 {
                f.attacking = true;
                f.state = if f.onmelee { i.meleestate } else { i.missilestate };
                f.onmelee = !f.onmelee;
                if f.state == 0 { f.state = if f.onmelee { i.meleestate } else { i.missilestate }; }
            }
            stop = f.attacking && (f.frames == 24 || f.state == i.seestate);
        }
        if stop { f.attacking = false; f.frames = 0; f.state = i.seestate; }
        f.tics = self.states[f.state as usize].tics;
        if f.tics == -1 { f.tics = 15; }
    }
    pub fn f_responder(&mut self) -> bool {
        if self.fin.stage != 2 { return false; }
        if self.fin.death { return true; }
        let i = self.info[CAST[self.fin.num].1 as usize];
        self.fin.death = true;
        self.fin.state = i.deathstate;
        self.fin.tics = self.states[i.deathstate as usize].tics;
        self.fin.frames = 0;
        self.fin.attacking = false;
        if i.deathsound != 0 { self.start_sound(Origin::None, i.deathsound); }
        true
    }
    pub fn f_drawer(&mut self) {
        match self.fin.stage {
            0 => {
                let n = self.wad.get_num(self.fin.flat);
                let flat = self.wad.data(n);
                for y in 0..200 { for x in 0..320 { self.gfx.screens[0][y * 320 + x] = flat[(y & 63) * 64 + (x & 63)]; } }
                let (mut cx, mut cy) = (10, 10);
                let count = ((self.fin.count - 10) / 3).max(0) as usize;
                let text = self.fin.text.clone();
                for c in text.chars().take(count) {
                    if c == '\n' { cx = 10; cy += 11; continue; }
                    let Some(i) = Game::font_index(c as u32 as u8) else { cx += 4; continue };
                    let w = self.gfx.fontw[i];
                    if cx + w > 320 { break; }
                    self.draw_char(cx, cy, i);
                    cx += w;
                }
            }
            1 => match self.gameepisode {
                1 => { let n = if self.gameversion >= EXE_ULTIMATE { "CREDIT" } else { "HELP2" }; self.patch(0, 0, 0, n) }
                2 => self.patch(0, 0, 0, "VICTORY2"),
                3 => self.bunny_scroll(),
                _ => self.patch(0, 0, 0, "ENDPIC"),
            },
            _ => {
                self.patch(0, 0, 0, "BOSSBACK");
                let name = self.s(CAST[self.fin.num].0);
                let mut x = 160 - self.string_width(&name) / 2;
                for c in name.bytes() {
                    match Game::font_index(c) { Some(i) => { self.draw_char(x, 180, i); x += self.gfx.fontw[i]; } None => x += 4 }
                }
                let st = self.states[self.fin.state as usize];
                let f = self.gfx.sprites[st.sprite as usize][(st.frame & 0x7fff) as usize];
                let l = self.gfx.firstsprite + f.lump[0] as usize;
                self.gfx.draw_patch_lump(self.wad.data(l), 160, 170, 0, f.flip[0]);
            }
        }
    }
    fn bunny_scroll(&mut self) {
        let scrolled = (320 - (self.fin.count - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let (name, c) = if x + scrolled < 320 { ("PFUB2", x + scrolled) } else { ("PFUB1", x + scrolled - 320) };
            let d = self.wad.lump(name);
            let mut p = rd_i32(d, 8 + 4 * c as usize) as usize;
            while d[p] != 0xff {
                let len = d[p + 1] as usize;
                for k in 0..len { self.gfx.screens[0][(d[p] as usize + k) * 320 + x as usize] = d[p + 3 + k]; }
                p += len + 4;
            }
        }
        if self.fin.count < 1130 { return; }
        if self.fin.count < 1180 { self.patch(108, 68, 0, "END0"); self.fin.laststage = 0; return; }
        let stage = ((self.fin.count - 1180) / 5).min(6);
        if stage > self.fin.laststage { self.start_sound(Origin::None, sfx_pistol); self.fin.laststage = stage; }
        self.patch(108, 68, 0, &format!("END{}", stage));
    }
}
