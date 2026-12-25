//! The lines that view 0 would draw now (chapter 09 §5.1 and the limit of 256 stretches of §15),
//! calculated exactly as there, for a view of 320 × 168 from the viewed player's eye.
use super::clip_range;
use crate::fixed::*;
use crate::game::defs::*;
use crate::game::Game;

const W: i32 = 320;
const MAXSTRETCHES: usize = 256;

struct Seen<'a> {
    game: &'a Game,
    viewx: Fixed,
    viewy: Fixed,
    viewangle: Angle,
    clipangle: Angle,
    angletox: Vec<i32>,
    solid: Vec<(i32, i32)>,
    stretches: usize,
    seen: Vec<bool>,
    out: Vec<usize>,
    ranges: Vec<(i32, i32)>,
}

/// Chapter 09 §3.1: X(i) and A(0).
fn tables() -> (Vec<i32>, Angle) {
    let c = W / 2;
    let focal = fixed_div(c << 16, finetangent(3072));
    let mut angletox = vec![0i32; 4096];
    for (i, v) in angletox.iter_mut().enumerate() {
        let t = finetangent(i as i32);
        *v = if t > FRACUNIT * 2 {
            0
        } else if t < -FRACUNIT * 2 {
            W
        } else {
            let t = fixed_mul(t, focal);
            let t = ((c << 16).wrapping_sub(t).wrapping_add(FRACUNIT - 1)) >> 16;
            t.clamp(0, W)
        };
    }
    // A(0): smallest i with X(i) <= 0
    let mut i = 0;
    while angletox[i] > 0 {
        i += 1;
    }
    let clipangle = ((i as u32) << 19).wrapping_sub(ANG90);
    (angletox, clipangle)
}

pub fn seen_lines(game: &Game) -> Vec<usize> {
    let p = game.displayplayer.min(3);
    let body = game.players[p].mo;
    if body == NONE || body as usize >= game.mobjs.len() || game.subsectors.is_empty() {
        return Vec::new();
    }
    let m = &game.mobjs[body as usize];
    let (angletox, clipangle) = tables();
    let mut s = Seen {
        game,
        viewx: m.x,
        viewy: m.y,
        viewangle: m.angle,
        clipangle,
        angletox,
        solid: vec![(i32::MIN + 1, -1), (W, i32::MAX - 1)],
        stretches: 0,
        seen: vec![false; game.lines.len()],
        out: Vec::new(),
        ranges: Vec::new(),
    };
    if game.nodes.is_empty() {
        s.subsector(0);
    } else {
        s.node(game.nodes.len() - 1);
    }
    s.out
}

impl<'a> Seen<'a> {
    fn node(&mut self, num: usize) {
        let node = &self.game.nodes[num];
        let side = crate::game::map::point_on_side_node(self.viewx, self.viewy, node);
        let c = node.children[side];
        if c & 0x8000 != 0 {
            self.subsector((c & 0x7fff) as usize);
        } else {
            self.node(c as usize);
        }
        if self.check_bbox(&node.bbox[side ^ 1]) {
            let c = node.children[side ^ 1];
            if c & 0x8000 != 0 {
                self.subsector((c & 0x7fff) as usize);
            } else {
                self.node(c as usize);
            }
        }
    }

    fn to_x(&self, a: Angle) -> i32 {
        self.angletox[(a.wrapping_add(ANG90) >> 19) as usize & 4095]
    }

    fn check_bbox(&self, bbox: &[Fixed; 4]) -> bool {
        const CHECK: [[usize; 4]; 11] = [
            [3, 0, 2, 1],
            [3, 0, 2, 0],
            [3, 1, 2, 0],
            [0, 0, 0, 0],
            [2, 0, 2, 1],
            [0, 0, 0, 0],
            [3, 1, 3, 0],
            [0, 0, 0, 0],
            [2, 0, 3, 1],
            [2, 1, 3, 1],
            [2, 1, 3, 0],
        ];
        let boxx = if self.viewx <= bbox[BOXLEFT] {
            0
        } else if self.viewx < bbox[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bbox[BOXTOP] {
            0
        } else if self.viewy > bbox[BOXBOTTOM] {
            1
        } else {
            2
        };
        let pos = boxy * 4 + boxx;
        if pos == 5 {
            return true;
        }
        let c = CHECK[pos];
        let (x1, y1, x2, y2) = (bbox[c[0]], bbox[c[1]], bbox[c[2]], bbox[c[3]]);
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            angle2 = clip.wrapping_neg();
        }
        let sx1 = self.to_x(angle1);
        let mut sx2 = self.to_x(angle2);
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        super::range_open(&self.solid, sx1, sx2)
    }

    fn subsector(&mut self, num: usize) {
        let game = self.game;
        if num >= game.subsectors.len() {
            return;
        }
        let ss = &game.subsectors[num];
        for i in ss.firstline..(ss.firstline + ss.numlines).min(game.segs.len()) {
            self.add_line(i);
        }
    }

    fn add_line(&mut self, i: usize) {
        let game = self.game;
        let seg = &game.segs[i];
        let mut angle1 = point_to_angle2(self.viewx, self.viewy, seg.v1.0, seg.v1.1);
        let mut angle2 = point_to_angle2(self.viewx, self.viewy, seg.v2.0, seg.v2.1);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clip = self.clipangle;
        let mut tspan = angle1.wrapping_add(clip);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle1 = clip;
        }
        tspan = clip.wrapping_sub(angle2);
        if tspan > clip.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clip.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            angle2 = clip.wrapping_neg();
        }
        let x1 = self.to_x(angle1);
        let x2 = self.to_x(angle2);
        if x1 >= x2 {
            return;
        }
        let front = &game.sectors[seg.frontsector];
        let solid = match seg.backsector {
            None => true,
            Some(b) => {
                let back = &game.sectors[b];
                if back.ceilingheight <= front.floorheight || back.floorheight >= front.ceilingheight {
                    true
                } else if back.ceilingheight != front.ceilingheight || back.floorheight != front.floorheight {
                    false
                } else if back.ceilingpic == front.ceilingpic
                    && back.floorpic == front.floorpic
                    && back.lightlevel == front.lightlevel
                    && game.sides[seg.sidedef].midtexture == 0
                {
                    return;
                } else {
                    false
                }
            }
        };
        let mut ranges = std::mem::take(&mut self.ranges);
        clip_range(&mut self.solid, x1, x2 - 1, solid, &mut ranges);
        for _ in ranges.iter() {
            if self.stretches >= MAXSTRETCHES {
                break;
            }
            self.stretches += 1;
            let l = seg.linedef;
            if l < self.seen.len() && !self.seen[l] {
                self.seen[l] = true;
                self.out.push(l);
            }
        }
        self.ranges = ranges;
    }
}
