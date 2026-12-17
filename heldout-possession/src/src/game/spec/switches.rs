//! Switches (ch08 §10).
use super::*;

/// Change the texture of a switch (§10). `use_again`: the switch returns.
pub fn change_switch_texture(w: &mut World, line: usize, use_again: bool) {
    if !use_again {
        w.level.lines[line].special = 0;
    }
    let side = w.level.lines[line].sidenum[0] as usize;
    let (top, mid, bot) = {
        let s = &w.level.sides[side];
        (s.toptexture, s.midtexture, s.bottomtexture)
    };
    // the exit switch sound (swtchx) is never chosen: the special is already 0
    let sound = SFX_SWTCHN;
    for i in 0..w.specs.switchlist.len() {
        let t = w.specs.switchlist[i];
        let where_ = if t == top {
            0
        } else if t == mid {
            1
        } else if t == bot {
            2
        } else {
            continue;
        };
        // the sound comes from the sector of the first place (§10)
        match w.specs.buttonlist[0].soundorg {
            Some(sec) => w.start_sound_sector(sec, sound),
            None => w.start_sound(None, sound),
        }
        let other = w.specs.switchlist[i ^ 1];
        let s = &mut w.level.sides[side];
        match where_ {
            0 => s.toptexture = other,
            1 => s.midtexture = other,
            _ => s.bottomtexture = other,
        }
        if use_again {
            start_button(w, line, where_, t, BUTTONTIME);
        }
        return;
    }
}

fn start_button(w: &mut World, line: usize, where_: i32, texture: i32, time: i32) {
    for b in w.specs.buttonlist.iter() {
        if b.btimer != 0 && b.line == line {
            return;
        }
    }
    let front = w.level.lines[line].frontsector;
    for b in w.specs.buttonlist.iter_mut() {
        if b.btimer == 0 {
            *b = Button { line, where_, btexture: texture, btimer: time, soundorg: Some(front) };
            return;
        }
    }
    fatal("P_StartButton: no button slots left!");
}

/// Switches that return (§10), at the end of each tic.
pub fn update_buttons(w: &mut World) {
    for i in 0..MAXBUTTONS {
        if w.specs.buttonlist[i].btimer == 0 {
            continue;
        }
        w.specs.buttonlist[i].btimer -= 1;
        if w.specs.buttonlist[i].btimer == 0 {
            let b = w.specs.buttonlist[i];
            let side = w.level.lines[b.line].sidenum[0] as usize;
            let s = &mut w.level.sides[side];
            match b.where_ {
                0 => s.toptexture = b.btexture,
                1 => s.midtexture = b.btexture,
                _ => s.bottomtexture = b.btexture,
            }
            // decision #29: the sound comes from about (0, 0): x is the remaining time of the next place
            let x = if i + 1 < MAXBUTTONS { w.specs.buttonlist[i + 1].btimer } else { 0 };
            w.start_sound_point(x, 0, SFX_SWTCHN);
            w.specs.buttonlist[i] = Button::default();
        }
    }
}
