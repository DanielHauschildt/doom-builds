//! Switch textures (chapter 08 §10, §11.1 setup).
use super::*;
use crate::data::tables::*;

impl Game {
    pub fn init_switch_list(&mut self) {
        let episode = match self.gamemode { GameMode::Shareware => 1, GameMode::Registered | GameMode::Retail => 2, GameMode::Commercial => 3 };
        self.switchlist.clear();
        for (off, on, game) in SWITCHES.iter() {
            if *game > episode { continue; }
            let a = self.tex.check_texture(&crate::wad::name8(off)).unwrap_or_else(|| crate::fatal(&format!("R_TextureNumForName: {} not found", off)));
            let b = self.tex.check_texture(&crate::wad::name8(on)).unwrap_or_else(|| crate::fatal(&format!("R_TextureNumForName: {} not found", on)));
            self.switchlist.push(a as i32);
            self.switchlist.push(b as i32);
        }
    }

    pub fn init_pic_anims(&mut self) {
        self.anims.clear();
        for (istex, first, last, speed) in ANIMATIONS.iter() {
            let (picnum, basepic);
            if *istex {
                let Some(b) = self.tex.check_texture(&crate::wad::name8(first)) else { continue };
                let Some(l) = self.tex.check_texture(&crate::wad::name8(last)) else { crate::fatal(&format!("R_TextureNumForName: {} not found", last)) };
                picnum = l as i32; basepic = b as i32;
            } else {
                if self.wad.check(first).is_none() { continue; }
                picnum = self.tex.flat_num(&self.wad, &crate::wad::name8(last));
                basepic = self.tex.flat_num(&self.wad, &crate::wad::name8(first));
            }
            let numpics = picnum - basepic + 1;
            if numpics < 2 { crate::fatal(&format!("P_InitPicAnims: bad cycle from {} to {}", first, last)); }
            self.anims.push(Anim { istexture: *istex, picnum, basepic, numpics, speed: *speed });
        }
    }

    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again { self.level.m.lines[li].special = 0; }
        let sn = self.level.m.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = { let s = &self.level.m.sides[sn]; (s.toptexture, s.midtexture, s.bottomtexture) };
        for i in 0..self.switchlist.len() {
            let w = if self.switchlist[i] == top { 0 } else if self.switchlist[i] == mid { 1 } else if self.switchlist[i] == bot { 2 } else { continue };
            let origin = match self.level.buttons[0].soundorg { Some(s) if self.level.buttons[0].btimer != 0 || self.level.buttons[0].used => crate::sound::Origin::Sector(s), _ => crate::sound::Origin::None };
            crate::sound::start_sound_at(self, origin, SFX_SWTCHN);
            let newtex = self.switchlist[i ^ 1];
            match w { 0 => self.level.m.sides[sn].toptexture = newtex, 1 => self.level.m.sides[sn].midtexture = newtex, _ => self.level.m.sides[sn].bottomtexture = newtex }
            if use_again { self.start_button(li, w, self.switchlist[i], 35); }
            return;
        }
    }

    fn start_button(&mut self, li: usize, w: i32, texture: i32, time: i32) {
        for i in 0..16 {
            if self.level.buttons[i].btimer != 0 && self.level.buttons[i].line == li { return; }
        }
        for i in 0..16 {
            if self.level.buttons[i].btimer == 0 {
                let fs = self.level.m.lines[li].frontsector;
                self.level.buttons[i] = Button { line: li, where_: w, btexture: texture, btimer: time, soundorg: Some(fs), used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }
}
