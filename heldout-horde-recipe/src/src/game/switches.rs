//! Switches (chapter 08 §10).
use super::level::*;
use super::*;

impl Game {
    pub fn change_switch_texture(&mut self, li: usize, use_again: bool) {
        if !use_again {
            self.lvl.lines[li].special = 0;
        }
        let sd = self.lvl.lines[li].sidenum[0] as usize;
        let (top, mid, bot) = (self.lvl.sides[sd].toptexture, self.lvl.sides[sd].midtexture, self.lvl.sides[sd].bottomtexture);
        let origin = if self.lvl.buttons[0].btimer != 0 || self.lvl.buttons[0].used {
            match self.lvl.buttons[0].sector {
                Some(s) => SndOrigin::Sector(s),
                None => SndOrigin::None,
            }
        } else {
            SndOrigin::None
        };
        let sound = self.info.sfx_num("swtchn") as i32;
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
            self.s_start_sound(origin, sound);
            let other = self.switchlist[i ^ 1];
            match w {
                0 => self.lvl.sides[sd].toptexture = other,
                1 => self.lvl.sides[sd].midtexture = other,
                _ => self.lvl.sides[sd].bottomtexture = other,
            }
            if use_again {
                self.start_button(li, w, t, 35);
            }
            return;
        }
    }

    fn start_button(&mut self, li: usize, w: i32, texture: i32, time: i32) {
        for b in self.lvl.buttons.iter() {
            if b.btimer != 0 && b.line == li {
                return;
            }
        }
        let fs = self.lvl.lines[li].frontsector;
        for b in self.lvl.buttons.iter_mut() {
            if b.btimer == 0 {
                *b = SwitchButton { line: li, where_: w, btexture: texture, btimer: time, sector: Some(fs), used: true };
                return;
            }
        }
        self.fatal("P_StartButton: no button slots left!");
    }
}
