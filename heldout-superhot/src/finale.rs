//! Chapter 10.6: finale text, end pictures, bunny scroll and cast call.
use crate::data::*;
use crate::game::*;
use crate::sound::Origin;
use crate::ui::glyph;
use crate::video::*;
use crate::wad::i32at;

#[derive(Default)]
pub struct Finale {
    stage: i32, count: i32, text: String, flat: &'static str, laststage: i32,
    cast: usize, state: usize, tics: i32, frames: i32, death: bool, melee: bool, attacking: bool,
}
const CAST: [(&str, usize); 17] = [("CC_ZOMBIE", MT_POSSESSED), ("CC_SHOTGUN", MT_SHOTGUY), ("CC_HEAVY", MT_CHAINGUY), ("CC_IMP", MT_TROOP), ("CC_DEMON", MT_SERGEANT),
    ("CC_LOST", MT_SKULL), ("CC_CACO", MT_HEAD), ("CC_HELL", MT_KNIGHT), ("CC_BARON", MT_BRUISER), ("CC_ARACH", MT_BABY), ("CC_PAIN", MT_PAIN), ("CC_REVEN", MT_UNDEAD),
    ("CC_MANCU", MT_FATSO), ("CC_ARCH", MT_VILE), ("CC_SPIDER", MT_SPIDER), ("CC_CYBER", MT_CYBORG), ("CC_HERO", MT_PLAYER)];
fn cast_sound(s: usize) -> usize {
    match s {
        S_PLAY_ATK1 => sfx_dshtgn, S_POSS_ATK2 => sfx_pistol, S_SPOS_ATK2 => sfx_shotgn, S_VILE_ATK2 => sfx_vilatk, S_SKEL_FIST2 => sfx_skeswg,
        S_SKEL_FIST4 => sfx_skepch, S_SKEL_MISS2 => sfx_skeatk, S_FATT_ATK8 | S_FATT_ATK5 | S_FATT_ATK2 => sfx_firsht,
        S_CPOS_ATK2 | S_CPOS_ATK3 | S_CPOS_ATK4 => sfx_shotgn, S_TROO_ATK3 => sfx_claw, S_SARG_ATK2 => sfx_sgtatk,
        S_BOSS_ATK2 | S_BOS2_ATK2 | S_HEAD_ATK2 => sfx_firsht, S_SKULL_ATK2 => sfx_sklatk, S_SPID_ATK2 | S_SPID_ATK3 => sfx_shotgn,
        S_BSPI_ATK2 => sfx_plasma, S_CYBER_ATK2 | S_CYBER_ATK4 | S_CYBER_ATK6 => sfx_rlaunc, S_PAIN_ATK3 => sfx_sklatk, _ => 0,
    }
}
impl Game {
    pub fn start_finale(&mut self) {
        self.gameaction = GameAction::Nothing; self.gamestate = GameState::Finale;
        self.viewactive = false; self.automapactive = false;
        let (flat, text) = if self.commercial() {
            let p = match self.mission { Mission::Tnt => "T", Mission::Plut => "P", _ => "C" };
            let (f, n) = match self.gamemap { 6 => ("SLIME16", 1), 11 => ("RROCK14", 2), 20 => ("RROCK07", 3), 30 => ("RROCK17", 4), 15 => ("RROCK13", 5), _ => ("RROCK19", 6) };
            (f, format!("{p}{n}TEXT"))
        } else {
            let e = self.gameepisode.clamp(1, 4);
            (["FLOOR4_8", "SFLR6_1", "MFLR8_4", "MFLR8_3"][e as usize - 1], format!("E{e}TEXT"))
        };
        self.change_music(if self.commercial() { mus_read_m } else { mus_victor }, true);
        let text = self.strings.get(&text);
        let f = &mut self.ui.fin;
        f.flat = flat; f.text = text; f.stage = 0; f.count = 0;
    }
    pub fn f_ticker(&mut self) {
        if self.commercial() && self.ui.fin.count > 50 && self.players.iter().any(|p| p.cmd.buttons != 0) {
            if self.gamemap == 30 { self.start_cast(); } else { self.gameaction = GameAction::WorldDone; }
        }
        let f = &mut self.ui.fin;
        f.count += 1;
        if f.stage == 2 { self.cast_ticker(); return; }
        if self.mode == GameMode::Commercial { return; }
        if f.stage == 0 && f.count > f.text.len() as i32 * 3 + 250 {
            f.count = 0; f.stage = 1;
            self.ui.disp.wipestate = None;
            if self.gameepisode == 3 { self.change_music(mus_bunny, false); }
        }
    }
    fn start_cast(&mut self) {
        self.ui.disp.wipestate = None;
        let st = self.mobjinfo[CAST[0].1].seestate;
        let f = &mut self.ui.fin;
        f.cast = 0; f.state = st; f.tics = self.states[st].tics; f.death = false; f.stage = 2; f.frames = 0; f.melee = false; f.attacking = false;
        self.change_music(mus_evil, true);
    }
    fn cast_ticker(&mut self) {
        self.ui.fin.tics -= 1;
        if self.ui.fin.tics > 0 { return; }
        let cur = self.ui.fin.state;
        let mut stop = false;
        if self.states[cur].tics == -1 || self.states[cur].next == 0 {
            let f = &mut self.ui.fin;
            f.cast = (f.cast + 1) % CAST.len(); f.death = false;
            let i = self.mobjinfo[CAST[f.cast].1];
            f.state = i.seestate; f.frames = 0;
            if i.seesound != 0 { self.start_sound(Origin::None, i.seesound); }
        } else if cur == S_PLAY_ATK1 { stop = true; }
        else {
            let n = self.states[cur].next;
            self.ui.fin.state = n; self.ui.fin.frames += 1;
            let s = cast_sound(n);
            if s != 0 { self.start_sound(Origin::None, s); }
        }
        let f = &mut self.ui.fin;
        let i = self.mobjinfo[CAST[f.cast].1];
        if !stop && f.frames == 12 {
            f.attacking = true;
            f.state = if f.melee { i.meleestate } else { i.missilestate };
            f.melee = !f.melee;
            if f.state == 0 { f.state = if f.melee { i.meleestate } else { i.missilestate }; }
        }
        if stop || (f.attacking && (f.frames == 24 || f.state == i.seestate)) { f.attacking = false; f.frames = 0; f.state = i.seestate; }
        f.tics = self.states[f.state].tics;
        if f.tics == -1 { f.tics = 15; }
    }
    /// F_CastResponder for a key press.
    pub fn cast_responder(&mut self) -> bool {
        if self.ui.fin.stage != 2 { return false; }
        if self.ui.fin.death { return true; }
        let i = self.mobjinfo[CAST[self.ui.fin.cast].1];
        let f = &mut self.ui.fin;
        f.death = true; f.state = i.deathstate; f.tics = self.states[i.deathstate].tics; f.frames = 0; f.attacking = false;
        if i.deathsound != 0 { self.start_sound(Origin::None, i.deathsound); }
        true
    }
    pub fn f_drawer(&mut self) {
        match self.ui.fin.stage {
            0 => self.text_write(),
            2 => self.cast_drawer(),
            _ => match self.gameepisode {
                1 => { let p = if self.version >= Version::Ultimate { "CREDIT" } else { "HELP2" }; self.patch(0, 0, p) }
                2 => self.patch(0, 0, "VICTORY2"),
                3 => self.bunny(),
                _ => self.patch(0, 0, "ENDPIC"),
            },
        }
    }
    fn text_write(&mut self) {
        let flat = self.wad.named(self.ui.fin.flat);
        for y in 0..200 { for x in 0..320 { self.rend.fb[y * 320 + x] = flat[(y & 63) * 64 + (x & 63)]; } }
        let (mut cx, mut cy) = (10, 10);
        let n = ((self.ui.fin.count - 10) / 3).max(0) as usize;
        for c in self.ui.fin.text.chars().take(n) {
            if c == '\n' { cx = 10; cy += 11; continue; }
            let Some(p) = glyph(&self.wad, c) else { cx += 4; continue };
            if cx + patch_w(p) > 320 { break; }
            draw_patch(&mut self.rend.fb, cx, cy, p, false);
            cx += patch_w(p);
        }
    }
    fn bunny(&mut self) {
        let c = self.ui.fin.count;
        let scrolled = (320 - (c - 230) / 2).clamp(0, 320);
        for x in 0..320 {
            let s = x + scrolled;
            let (p, col) = if s < 320 { (self.wad.named("PFUB2"), s) } else { (self.wad.named("PFUB1"), s - 320) };
            if i32at(p, 8 + col as usize * 4) < 0 { continue; }
            posts(p, col, |top, px| for (i, &b) in px.iter().enumerate() { if top + i < 200 { self.rend.fb[(top + i) * 320 + x as usize] = b; } });
        }
        if c < 1130 { return; }
        if c < 1180 { self.patch(108, 68, "END0"); self.ui.fin.laststage = 0; return; }
        let s = ((c - 1180) / 5).min(6);
        if s > self.ui.fin.laststage { self.start_sound(Origin::None, sfx_pistol); self.ui.fin.laststage = s; }
        self.patch(108, 68, &format!("END{s}"));
    }
    fn cast_drawer(&mut self) {
        self.patch(0, 0, "BOSSBACK");
        let n = self.strings.get(CAST[self.ui.fin.cast].0);
        let x = 160 - self.text_width(&n) / 2;
        self.write_text(x, 180, &n);
        let st = self.states[self.ui.fin.state];
        if let Some(f) = self.r.sprites[st.sprite as usize].get((st.frame & 0x7fff) as usize) {
            let p = self.wad.data(self.r.firstsprite + f.lump[0] as usize);
            draw_patch(&mut self.rend.fb, 160, 170, p, f.flip[0]);
        }
    }
}
