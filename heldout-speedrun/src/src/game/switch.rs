//! Switches (chapter 08 §10).
use super::defs::*;
use super::sound::{sfx, Origin};
use super::tables::*;
use super::Game;

pub const BUTTONTIME: i32 = 35;

impl Game {
    /// The switch textures of this edition, in pairs "off", "on".
    pub fn init_switch_list(&mut self) {
        let episode = match self.mode {
            GameMode::Registered | GameMode::Retail => 2,
            GameMode::Commercial => 3,
            GameMode::Shareware => 1,
        };
        self.switchlist.clear();
        for &(off, on, game) in SWITCHES.iter() {
            if game <= episode {
                let a = self.tex.texture_num(off);
                let b = self.tex.texture_num(on);
                self.switchlist.push(a);
                self.switchlist.push(b);
            }
        }
    }

    /// P_ChangeSwitchTexture
    pub fn change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.lvl.lines[line].special = 0;
        }
        let sn = self.lvl.lines[line].sidenum[0];
        if sn < 0 {
            return;
        }
        let sn = sn as usize;
        let (top, mid, bot) = {
            let s = &self.lvl.sides[sn];
            (s.toptexture, s.midtexture, s.bottomtexture)
        };
        // The exit sound swtchx is never heard: the special is already 0 here.
        let sound = if self.lvl.lines[line].special == 11 { sfx("swtchx") } else { sfx("swtchn") };
        for i in 0..self.switchlist.len() {
            let t = self.switchlist[i];
            let w = if t == top {
                0
            } else if t == mid {
                1
            } else if t == bot {
                2
            } else {
                continue;
            };
            let origin = if self.buttonlist[0].used { Origin::Sector(self.buttonlist[0].soundorg) } else { Origin::Nowhere };
            self.start_sound_at(origin, sound);
            let other = self.switchlist[i ^ 1];
            {
                let s = &mut self.lvl.sides[sn];
                match w {
                    0 => s.toptexture = other,
                    1 => s.midtexture = other,
                    _ => s.bottomtexture = other,
                }
            }
            if use_again {
                self.start_button(line, w, t, BUTTONTIME);
            }
            return;
        }
    }

    /// P_StartButton
    fn start_button(&mut self, line: usize, w: i32, texture: i32, time: i32) {
        for b in self.buttonlist.iter() {
            if b.btimer != 0 && b.line == line {
                return;
            }
        }
        let front = self.lvl.lines[line].frontsector;
        for b in self.buttonlist.iter_mut() {
            if b.btimer == 0 {
                *b = SwitchButton { line, where_: w, btexture: texture, btimer: time, soundorg: front, used: true };
                return;
            }
        }
        crate::fatal("P_StartButton: no button slots left!");
    }

    /// Switches that return, at the end of the tic.
    pub fn update_buttons(&mut self) {
        for i in 0..self.buttonlist.len() {
            if self.buttonlist[i].btimer == 0 {
                continue;
            }
            self.buttonlist[i].btimer -= 1;
            if self.buttonlist[i].btimer == 0 {
                let b = self.buttonlist[i];
                let sn = self.lvl.lines[b.line].sidenum[0];
                if sn >= 0 {
                    let s = &mut self.lvl.sides[sn as usize];
                    match b.where_ {
                        0 => s.toptexture = b.btexture,
                        1 => s.midtexture = b.btexture,
                        _ => s.bottomtexture = b.btexture,
                    }
                }
                self.start_sound_at(Origin::Button(i), sfx("swtchn"));
                self.buttonlist[i] = SwitchButton::default();
            }
        }
    }
}
